#!/usr/bin/env bash
#
# Live renderer for `make precommit`. Runs every check of KIT_CHECKS concurrently
# and draws one row per check. ALL=1 also runs the checks whose paths did not change.
#
# The block is painted once, then each frame writes only the cells that changed
# (spinner, wave, elapsed) by addressing them directly. A finished row is drawn
# once on completion and never touched again.
#
# Rows are padded to a width measured from the terminal: a wrapped row would
# shift every line below it and put the cursor arithmetic out by one.

set -uo pipefail

source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/../lib/config.sh"
OUT="$(git rev-parse --git-dir)/kit-precommit"

# ── palette ──────────────────────────────────────────────────────────────────
R=$'\033[0m'; B=$'\033[1m'; D=$'\033[2m'; INV=$'\033[7m'
GRN=$'\033[38;5;77m'; RED=$'\033[38;5;203m'; YEL=$'\033[38;5;221m'
CYN=$'\033[38;5;80m'; GRY=$'\033[38;5;244m'; WHT=$'\033[38;5;252m'
if [ -n "${NO_COLOR:-}" ]; then R=; B=; D=; INV=; GRN=; RED=; YEL=; CYN=; GRY=; WHT=; fi

TTY=0; [ -t 1 ] && TTY=1

# ── the checks, in one order used by both the live block and the verdict ─────
changed=$(git diff --cached --name-only)
[ -n "$changed" ] || changed=$( { git diff --name-only HEAD 2>/dev/null; git ls-files --others --exclude-standard; } | sort -u)

# Every entry is "Label::command::changed-path regex::optional", the last two may be left out.
ALL_CHECKS=("Merge conflicts::! git grep -nE '^(<{7}|>{7}) ' -- . ':(exclude)kit'"
    ${KIT_CHECKS[@]+"${KIT_CHECKS[@]}"})
IDS=(); CMD=(); LBL=(); HINT=(); OPT=(); skipped=()
for entry in "${ALL_CHECKS[@]}"; do
  label=${entry%%::*}; rest=${entry#*::}
  cmd=${rest%%::*}; rest=${rest#"$cmd"}; rest=${rest#::}
  paths=${rest%%::*}; rest=${rest#"$paths"}; rest=${rest#::}
  if [ "${ALL:-}" != 1 ] && [ -n "$paths" ] && ! grep -qE -- "$paths" <<< "$changed"; then
    skipped+=("$label"); continue
  fi
  IDS+=("check${#IDS[@]}"); LBL+=("$label"); CMD+=("$cmd"); HINT+=("$cmd")
  if [ "$rest" = optional ]; then OPT+=(1); else OPT+=(0); fi
done
N=${#IDS[@]}

# ── layout, measured from the real terminal ──────────────────────────────────
NW=15                           # "Merge conflicts" is the longest built-in label
for label in "${LBL[@]}"; do [ ${#label} -gt "$NW" ] && NW=${#label}; done
TIMEW=5                         # "12.3s"

COLS=$(stty size 2>/dev/null | awk '{print $2}')
[ -z "$COLS" ] && COLS=$(tput cols 2>/dev/null)
[ -z "$COLS" ] && COLS=80

TIMECOL=$((COLS - TIMEW))
ICONCOL=3
WAVECOL=$((NW + 8))
budget=$((TIMECOL - 2 - (5 + NW + 2 + 2)))
[ "$budget" -lt 10 ] && budget=10
TW=$((budget - 8)); [ "$TW" -gt 24 ] && TW=24    # status text gets first call
[ "$TW" -lt 6 ] && TW=6
WAVE_W=$((budget - TW)); [ "$WAVE_W" -gt 16 ] && WAVE_W=16; [ "$WAVE_W" -lt 4 ] && WAVE_W=4
TRACK=$((TIMECOL - 12)); [ "$TRACK" -gt 28 ] && TRACK=28; [ "$TRACK" -lt 8 ] && TRACK=8
RULE=$((COLS - 5))              # excerpt lines sit behind a "  │ " gutter

[ "$COLS" -lt 44 ] && TTY=0     # too narrow for the block, fall back to lines

# ── indeterminate activity wave ──────────────────────────────────────────────
# A plane crossing the row left to right, then the next one right behind it -
# there is no denominator for PSALM or a test run, so this has to read as "in
# motion", not a percentage.
WAVE=()
PLANE="➤"
TRAIL=3                          # fading contrail dots behind the nose
FRAMES=$WAVE_W
for ((o = 0; o < FRAMES; o++)); do
  f=""
  for ((i = 0; i < WAVE_W; i++)); do
    d=$((o - i))                 # 0 = the nose, >0 = trailing behind it
    if   [ "$d" -eq 0 ]; then f+="${B}${CYN}${PLANE}"
    elif [ "$d" -eq 1 ]; then f+="${CYN}·"
    elif [ "$d" -ge 2 ] && [ "$d" -le "$TRAIL" ]; then f+="${D}${GRY}·"
    else f+=" "
    fi
  done
  WAVE+=("${f}${R}")
done
BLANK=$(printf '%*s' "$WAVE_W" '')
SPIN=(⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏)

state=(); endd=(); note=()
for ((i = 0; i < N; i++)); do state[i]=run; endd[i]=0; note[i]=""; done

cleanup() {
  [ "$TTY" = 1 ] && printf '\033[?25h'
  return 0
}
abort() { cleanup; kill 0 2>/dev/null; exit 130; }
trap abort INT TERM
trap cleanup EXIT

secs() { printf '%d.%ds' $(($1 / 10)) $(($1 % 10)); }

fit() { # full text, else the short form, else truncate
  if   [ ${#1} -le "$TW" ]; then printf '%s' "$1"
  elif [ ${#2} -le "$TW" ]; then printf '%s' "$2"
  else printf '%s…' "${1:0:$((TW - 1))}"; fi
}

# What went wrong, in a few words, pulled from the check's own output.
summarise() {
  local log="$OUT/${IDS[$1]}.log" n
  n=$(grep -oE '[0-9]+ (failed|failures|errors|problems)' "$log" 2>/dev/null | tail -1)
  printf '%s' "${n:-failed}"
}

# The failing check's own output, filtered to the part worth reading.
excerpt() {
  local log="$OUT/$1.log" lines
  [ -f "$log" ] || return
  lines=$(grep -E 'error|Error|FAIL|failed|✘|✖' "$log" | head -12)
  if [ -n "$lines" ]; then printf '%s\n' "$lines"; else tail -12 "$log"; fi
}

# ── cursor ───────────────────────────────────────────────────────────────────
# Parked on the line below the block between updates. Row i sits (N + 2 - i)
# lines above it, the meter 1 line above.
up_of() { printf '%d' $((N + 2 - $1)); }

cell() { printf '\033[%dA\033[%dG%s\033[%dB\r' "$1" "$2" "$3" "$1"; }

row() { # $1 = index, $2 = spinner glyph
  local i=$1 sp=$2 ic icc nm mid tail tc time used pad
  case "${state[i]}" in
    run)  ic="$sp"; icc="$YEL"; nm="$WHT"; mid="${WAVE[0]}"
          tail=$(fit running running); tc="$GRY"; time=$(secs 0) ;;
    ok)   ic="✔"; icc="$GRN"; nm="$GRY"; mid="$BLANK"
          tail=$(fit passed ok); tc="$GRN"; time=$(secs "${endd[i]}") ;;
    warn) ic="⚠"; icc="$YEL"; nm="$GRY"; mid="$BLANK"
          tail=$(fit "${note[i]}" failed); tc="$YEL"; time=$(secs "${endd[i]}") ;;
    bad)  ic="✘"; icc="$RED"; nm="${B}${RED}"; mid="$BLANK"
          tail=$(fit "${note[i]}" failed); tc="$RED"; time=$(secs "${endd[i]}") ;;
  esac
  used=$((5 + NW + 2 + WAVE_W + 2 + ${#tail}))
  pad=$((TIMECOL - 1 - used)); [ "$pad" -lt 1 ] && pad=1
  printf '  %s%s%s  %s%-*s%s  %s  %s%s%s%*s%s%*s%s' \
    "$icc" "$ic" "$R" "$nm" "$NW" "${LBL[i]:0:$NW}" "$R" \
    "$mid" "$tc" "$tail" "$R" "$pad" '' "$D" "$TIMEW" "$time" "$R"
}

meter() { # $1 = done count, $2 = deci elapsed
  local filled=$(($1 * TRACK / N)) bar="" j label used pad
  for ((j = 0; j < TRACK; j++)); do bar+="━"; done
  label="$1/$N"
  used=$((2 + TRACK + 2 + ${#label}))
  pad=$((TIMECOL - 1 - used)); [ "$pad" -lt 1 ] && pad=1
  printf '  %s%s%s%s%s  %s%s%s%*s%s%*s%s' \
    "$GRN" "${bar:0:filled}" "${D}${GRY}" "${bar:filled}" "$R" \
    "$WHT" "$label" "$R" "$pad" '' "$D" "$TIMEW" "$(secs "$2")" "$R"
}

# ── run the checks ───────────────────────────────────────────────────────────
mkdir -p "$OUT"
rm -f "$OUT"/*.result "$OUT"/*.log
for ((i = 0; i < N; i++)); do
  # Rename so the poller can never catch a result file mid-write and read it empty.
  ( bash -c "${CMD[i]}" > "$OUT/${IDS[i]}.log" 2>&1 < /dev/null
    echo "$?" > "$OUT/${IDS[i]}.partial"
    mv "$OUT/${IDS[i]}.partial" "$OUT/${IDS[i]}.result" ) &
done

DONE=0; CHANGED=0
poll() { # fold in finished checks; never call in a subshell or state is lost
  local t=$1 i u rc
  DONE=0; CHANGED=0
  for ((i = 0; i < N; i++)); do
    if [ "${state[i]}" = run ] && [ -f "$OUT/${IDS[i]}.result" ]; then
      rc=$(cat "$OUT/${IDS[i]}.result")
      [ -z "$rc" ] && continue          # belt and braces: still being written
      endd[i]=$t
      if [ "$rc" = 0 ]; then
        state[i]=ok
      else
        note[i]=$(summarise "$i")
        if [ "${OPT[i]}" = 1 ]; then state[i]=warn; else state[i]=bad; fi
      fi
      CHANGED=1
      if [ "$TTY" = 1 ]; then
        u=$(up_of "$i"); printf '\033[%dA\r\033[2K' "$u"; row "$i" ' '; printf '\033[%dB\r' "$u"
      else
        row "$i" ' '; printf '\n'
      fi
    fi
    [ "${state[i]}" != run ] && DONE=$((DONE + 1))
  done
}

SECONDS=0; frame=0; deci=0; last=0

[ ${#skipped[@]} -gt 0 ] && printf '\n  %sNot affected by the changes: %s%s' "$D" "$(IFS=,; echo "${skipped[*]}")" "$R"
printf '\n  %s◆%s %sPre-commit%s %s· %s · %d checks%s\n' \
  "$CYN" "$R" "$B" "$R" "$D" "$(basename "$PWD")" "$N" "$R"

if [ "$TTY" = 1 ]; then
  printf '\033[?25l\n'
  for ((i = 0; i < N; i++)); do row "$i" "${SPIN[0]}"; printf '\n'; done
  printf '\n'; meter 0 0; printf '\n'

  while :; do
    poll "$deci"
    [ "$DONE" -eq "$N" ] && break
    sleep 0.08
    frame=$((frame + 1)); deci=$((deci + 1))
    # Re-sync the tenths to the wall clock each second so drift cannot build up.
    if [ "$SECONDS" != "$last" ]; then last=$SECONDS; deci=$((SECONDS * 10)); fi

    sp="${SPIN[$((frame % 10))]}"
    for ((i = 0; i < N; i++)); do
      [ "${state[i]}" != run ] && continue
      u=$(up_of "$i")
      cell "$u" "$ICONCOL" "${YEL}${sp}${R}"
      cell "$u" "$WAVECOL" "${WAVE[$(((deci + i * 5) % FRAMES))]}"
      cell "$u" "$TIMECOL" "$(printf '%s%*s%s' "$D" "$TIMEW" "$(secs "$deci")" "$R")"
    done
    [ "$CHANGED" = 1 ] && { printf '\033[1A\r\033[2K'; meter "$DONE" "$deci"; printf '\n'; }
    cell 1 "$TIMECOL" "$(printf '%s%*s%s' "$D" "$TIMEW" "$(secs "$deci")" "$R")"
  done
  printf '\033[1A\r\033[2K'; meter "$DONE" "$deci"; printf '\n'
else
  printf '\n'
  while :; do
    poll "$deci"
    [ "$DONE" -eq "$N" ] && break
    sleep 1; deci=$((SECONDS * 10))
  done
  printf '\n'; meter "$DONE" "$deci"; printf '\n'
fi
wait
cleanup

# ── verdict ──────────────────────────────────────────────────────────────────
fails=0; warns=0
for ((i = 0; i < N; i++)); do
  [ "${state[i]}" = bad ]  && fails=$((fails + 1))
  [ "${state[i]}" = warn ] && warns=$((warns + 1))
done

echo
for ((i = 0; i < N; i++)); do
  [ "${state[i]}" = bad ] || continue
  printf '  %s╭%s %s%s%s %s· %s%s\n' "$RED" "$R" "$B" "${LBL[i]}" "$R" "$D" "${note[i]}" "$R"
  body=$(excerpt "${IDS[i]}")
  [ -z "$body" ] && body="full output in $OUT/${IDS[i]}.log"
  while IFS= read -r l; do
    if [ -z "$l" ]; then
      printf '  %s│%s\n' "$RED" "$R"
      continue
    fi
    # Wrap rather than cut - a truncated error message just hides the fix.
    while [ -n "$l" ]; do
      printf '  %s│%s %s%s%s\n' "$RED" "$R" "$GRY" "${l:0:$RULE}" "$R"
      l="${l:$RULE}"
    done
  done <<< "$body"
  printf '  %s╰%s %s%s%s\n\n' "$RED" "$R" "$D" "${HINT[i]}" "$R"
done

if [ "$fails" = 0 ]; then
  printf '  %s%s ✔ ready to commit %s\n' "$GRN" "$INV" "$R"
  for ((i = 0; i < N; i++)); do
    [ "${state[i]}" = warn ] || continue
    printf '  %s%s: %s · %s%s\n' "$D" "${LBL[i]}" "${note[i]}" "${HINT[i]}" "$R"
  done
  echo
  exit 0
fi

printf '  %s%s ✘ %d check(s) failed %s\n\n' "$RED" "$INV" "$fails" "$R"
exit 1
