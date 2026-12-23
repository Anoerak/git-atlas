#!/usr/bin/env bash
#
# Terminal polish for the kit's make targets: a banner, spinner steps that keep the log until something
# fails, help, doctor, stats and status. The look and the animation are the ones of the Dispatcher repo.
# Plain text when output is not a terminal.
#
#   fancy.sh banner | help <makefiles> | doctor | stats | status
#   fancy.sh step [--cd dir] "Label" -- command args...
#   fancy.sh say|ok|warn|bad <text>     fancy.sh skip "Label" "reason"     fancy.sh done <text>
#
# Settings (kit.config.sh): KIT_TAGLINE, KIT_TOOLS. Environment: NO_COLOR=1 for plain output,
# KIT_ANIM=off for no animation, FX_VERBOSE=1 to stream a step's output instead of a spinner.
# Works with bash 3.2 (the macOS default).

set -u
source "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/lib/config.sh"

ROOT=$KIT_ROOT
GITDIR=$(git rev-parse --absolute-git-dir 2>/dev/null || echo "$ROOT/.git")
KIT_TAGLINE=${KIT_TAGLINE:-}
KIT_NOTIFY_AFTER=${KIT_NOTIFY_AFTER:-8}        # seconds a step must take before it notifies

# ── terminal ────────────────────────────────────────────────────────────────────────────
if [[ -t 1 && -z ${NO_COLOR:-} && ${TERM:-dumb} != dumb ]]; then FANCY=1; else FANCY=0; fi
ANIM=0
if (( FANCY )) && [[ ${KIT_ANIM:-on} != off && -z ${CI:-} ]]; then ANIM=1; fi

COLS=$(tput cols 2>/dev/null || true)
[[ $COLS =~ ^[0-9]+$ ]] || COLS=80
(( COLS > 110 )) && COLS=110

if (( FANCY )); then
    R=$'\e[0m'; B=$'\e[1m'; D=$'\e[2m'
    RED=$'\e[38;5;203m'; GRN=$'\e[38;5;79m'; YEL=$'\e[38;5;221m'; BLU=$'\e[38;5;111m'; MAG=$'\e[38;5;177m'; CYN=$'\e[38;5;80m'
else
    R=; B=; D=; RED=; GRN=; YEL=; BLU=; MAG=; CYN=
fi
OK="✓"; BAD="✘"; WARN="▲"; ARROW="▸"; SKIP="○"
PALETTE=(177 111 80 79 221 203 74 117 153)      # a colour per row of stats

# ── time ────────────────────────────────────────────────────────────────────────────────
now_ms() {
    if [[ -n ${EPOCHREALTIME:-} ]]; then local t=${EPOCHREALTIME/[.,]/}; echo $(( t / 1000 ))
    else echo $(( SECONDS * 1000 )); fi
}
dur() { # milliseconds → 0.8s, 12.3s, 2m05s
    local ms=$1
    if (( ms < 60000 )); then printf '%d.%ds' $(( ms / 1000 )) $(( ms % 1000 / 100 ))
    else printf '%dm%02ds' $(( ms / 60000 )) $(( ms / 1000 % 60 )); fi
}

# ── messages ────────────────────────────────────────────────────────────────────────────
say()  { printf '  %s%s%s %s\n' "$BLU" "$ARROW" "$R" "$*"; }
ok()   { printf '  %s%s%s %s\n' "$GRN" "$OK" "$R" "$*"; }
warn() { printf '  %s%s%s %s\n' "$YEL" "$WARN" "$R" "$*"; }
bad()  { printf '  %s%s%s %s\n' "$RED" "$BAD" "$R" "$*"; }
skip() { printf '  %s%s %s  %s%s%s\n' "$D" "$SKIP" "$1" "$D" "${2:-}" "$R"; }

# ── banner ──────────────────────────────────────────────────────────────────────────────
spaced() { # "git atlas" → "G I T   A T L A S"
    local s out="" i ch
    s=$(printf '%s' "$1" | tr '[:lower:]' '[:upper:]')
    for (( i = 0; i < ${#s}; i++ )); do
        ch=${s:$i:1}
        if [[ $ch == " " ]]; then out+="  "; else out+="$ch "; fi
    done
    printf '%s' "${out% }"
}

banner() {
    local title tag=$KIT_TAGLINE i c out="" n w line
    local grad=(79 80 81 74 75 111 117 153)
    title=$(spaced "$KIT_PROJECT")
    n=${#title}
    for (( i = 0; i < n; i++ )); do
        c=${grad[$(( i * ${#grad[@]} / n ))]}
        if (( FANCY )); then out+=$'\e[1;38;5;'"$c"m"${title:$i:1}"; else out+="${title:$i:1}"; fi
        if (( ANIM )); then printf '\r  %s%s' "$out" "$R"; sleep 0.012; fi
    done
    (( FANCY )) && printf '\r'
    w=$(( n > ${#tag} ? n : ${#tag} )); w=$(( w + 4 ))
    (( w > COLS - 4 )) && w=$(( COLS - 4 ))
    line=$(printf '─%.0s' $(seq 1 "$w"))
    now_ms > "$GITDIR/kit-fx-start" 2>/dev/null
    printf '\n  %s╭%s╮%s\n' "$D" "$line" "$R"
    printf '  %s│%s  %s%s%*s%s│%s\n' "$D" "$R" "$out" "$R" $(( w - 2 - n )) "" "$D" "$R"
    if [[ -n $tag ]]; then
        printf '  %s│%s  %s%s%s%*s%s│%s\n' "$D" "$R" "$D" "$tag" "$R" $(( w - 2 - ${#tag} )) "" "$D" "$R"
    fi
    printf '  %s╰%s╯%s\n\n' "$D" "$line" "$R"
}

# Branch and working tree on one line, for under the banner.
context_line() {
    local branch changes
    branch=$(git symbolic-ref --short -q HEAD 2>/dev/null || git rev-parse --short HEAD 2>/dev/null) || return 0
    changes=$(git status --porcelain 2>/dev/null | wc -l | tr -d ' ')
    if (( changes > 0 )); then
        printf '  %s⎇ %s%s%s  %s·  %s%s uncommitted%s\n' "$D" "$CYN" "$branch" "$R$D" "$D" "$YEL" "$changes" "$R"
    else
        printf '  %s⎇ %s%s%s  %s·  clean%s\n' "$D" "$CYN" "$branch" "$R$D" "$D" "$R"
    fi
}

# ── notifications ───────────────────────────────────────────────────────────────────────
notify() { # label rc seconds
    local label=$1 rc=$2 secs=$3 msg
    (( secs >= KIT_NOTIFY_AFTER )) || return 0
    if (( rc == 0 )); then msg="Completed in $(dur $(( secs * 1000 )))"; else msg="Failed with exit code $rc"; fi
    if command -v notify-send >/dev/null 2>&1; then
        notify-send -a "$KIT_PROJECT" -i "$( (( rc == 0 )) && echo emblem-ok-symbolic || echo dialog-error-symbolic )" \
            "$KIT_PROJECT: $label" "$msg" >/dev/null 2>&1 || true
    else
        local tn
        tn=$(command -v terminal-notifier || echo "$HOME/Applications/terminal-notifier.app/Contents/MacOS/terminal-notifier")
        [[ -x $tn ]] && "$tn" -title "$KIT_PROJECT" -subtitle "$label" -message "$msg" \
            -sound "$( (( rc == 0 )) && echo default || echo Basso )" >/dev/null 2>&1 || true
    fi
}

# ── step ────────────────────────────────────────────────────────────────────────────────
# step [--cd dir] "Label" -- command args...   (a spinner while it runs, the log only if it fails)
step() {
    local dir=""
    if [[ ${1:-} == --cd ]]; then dir=$2; shift 2; fi
    local label=$1; shift
    [[ ${1:-} == -- ]] && shift
    local log; log="$(mktemp "${TMPDIR:-/tmp}/kit-step.XXXXXX")"
    local start=$SECONDS rc=0 t0; t0=$(now_ms)
    if (( FANCY )) && [[ -z ${FX_VERBOSE:-} ]]; then
        set -m
        ( cd "$ROOT/$dir" && "$@" ) >"$log" 2>&1 &
        local pid=$! i=0 last
        set +m
        local frames=(⠋ ⠙ ⠹ ⠸ ⠼ ⠴ ⠦ ⠧ ⠇ ⠏)
        printf '\e[?25l'
        trap 'kill -TERM -- -"$pid" 2>/dev/null; kill "$pid" 2>/dev/null; printf "\r\e[K\e[?25h"; rm -f "$log"; exit 130' INT TERM
        while kill -0 "$pid" 2>/dev/null; do
            last="$(tail -n 1 "$log" 2>/dev/null | tr -d '\r' | cut -c1-56)"
            printf '\r\e[K  %s%s%s %s %s%ss  %s%s' "$CYN" "${frames[$(( i % 10 ))]}" "$R" "$label" "$D" "$(( SECONDS - start ))" "$last" "$R"
            i=$(( i + 1 )); sleep 0.08
        done
        wait "$pid" || rc=$?
        printf '\r\e[K\e[?25h'
        trap - INT TERM
    elif [[ -n ${FX_VERBOSE:-} ]]; then
        printf '  %s %s\n' "$ARROW" "$label"
        ( cd "$ROOT/$dir" && "$@" ) 2>&1 | tee "$log" | sed 's/^/    /'
        rc=${PIPESTATUS[0]}
    else
        printf '  %s %s\n' "$ARROW" "$label"
        ( cd "$ROOT/$dir" && "$@" ) >"$log" 2>&1 || rc=$?
    fi
    local secs=$(( SECONDS - start )) ms=$(( $(now_ms) - t0 ))
    if (( rc == 0 )); then
        printf '  %s%s%s %s %s%ss%s\n' "$GRN" "$OK" "$R" "$label" "$D" "$secs" "$R"
    else
        local keep="$GITDIR/kit-last-failure.log"
        printf '  %s%s%s %s %s(exit %d, %ss)%s\n' "$RED" "$BAD" "$R" "$label" "$D" "$rc" "$secs" "$R"
        printf '  %s┌─ last output ─────────────────────────────%s\n' "$RED" "$R"
        tail -n 40 "$log" | sed -e $'s/\e\\[[0-9;?]*[a-zA-Z]//g' -e "s/^/  ${RED}│${R} /"
        printf '  %s└───────────────────────────────────────────%s\n' "$RED" "$R"
        cp "$log" "$keep" 2>/dev/null && printf '  %sfull log: %s%s\n' "$D" "${keep#"$ROOT"/}" "$R"
    fi
    notify "$label" "$rc" $(( ms / 1000 ))
    rm -f "$log"
    return "$rc"
}

# done "message": the success line of a chain of steps, with the time since the banner.
finish() {
    local t0 ms=""
    t0=$(cat "$GITDIR/kit-fx-start" 2>/dev/null || true)
    [[ $t0 =~ ^[0-9]{6,}$ ]] && (( t0 > 100000000000 )) && ms=" ${D}in $(dur $(( $(now_ms) - t0 )))${R}"
    ok "$*$ms"
}

# ── doctor ──────────────────────────────────────────────────────────────────────────────
FAILS=0; WARNS=0
row() { # name status detail
    local icon color
    case $2 in
        ok)   icon=$OK;   color=$GRN ;;
        warn) icon=$WARN; color=$YEL; WARNS=$(( WARNS + 1 )) ;;
        skip) icon=$SKIP; color=$D ;;
        *)    icon=$BAD;  color=$RED; FAILS=$(( FAILS + 1 )) ;;
    esac
    printf '  %s%s%s  %-14s %s%s%s\n' "$color" "$icon" "$R" "$1" "$D" "$3" "$R"
}

# "Label::command::only on this OS::optional"; the last two may be left out.
check_tool() {
    local entry=$1 label cmd rest os opt out rc
    label=${entry%%::*}; rest=${entry#*::}
    cmd=${rest%%::*}; rest=${rest#"$cmd"}; rest=${rest#::}
    os=${rest%%::*}; rest=${rest#"$os"}; rest=${rest#::}; opt=$rest
    if [[ -n $os && $os != "$(uname -s)" ]]; then row "$label" skip "only on $os"; return; fi
    out=$(bash -c "$cmd" 2>&1); rc=$?; out=${out%%$'\n'*}
    if (( rc == 0 )); then row "$label" ok "${out:0:60}"
    elif [[ $opt == optional ]]; then row "$label" warn "not found"
    else row "$label" bad "not found"; fi
}

doctor() {
    banner
    local entry email host
    printf '  %sTools%s\n' "$B" "$R"
    check_tool "git::git --version"
    if command -v gh >/dev/null 2>&1; then
        host=$(git remote get-url origin 2>/dev/null | sed -E 's#^(git@|https?://|ssh://git@)([^/:]+)[/:].*#\2#')
        if gh auth status ${host:+--hostname "$host"} >/dev/null 2>&1; then row "gh" ok "signed in${host:+ to $host}"
        else row "gh" warn "not signed in${host:+ to $host}, run: gh auth login${host:+ --hostname $host}"; fi
    else
        row "gh" bad "not found (https://cli.github.com)"
    fi
    for entry in ${KIT_TOOLS[@]+"${KIT_TOOLS[@]}"}; do check_tool "$entry"; done

    printf '\n  %sRepository%s\n' "$B" "$R"
    email=$(git config user.email || true)
    if [[ -z $KIT_GIT_EMAIL ]]; then row "commit email" ok "${email:-not set}"
    elif [[ $email == "$KIT_GIT_EMAIL" ]]; then row "commit email" ok "$email"
    else row "commit email" bad "${email:-none}, expected $KIT_GIT_EMAIL"; fi
    if [[ -f kit.local.sh ]]; then row "kit.local.sh" ok "found"; else row "kit.local.sh" warn "missing, your accounts are not set"; fi
    if cmp -s "$KIT_DIR/scripts/precommit/hook.sh" "$(git rev-parse --git-path hooks)/pre-commit" 2>/dev/null; then
        row "pre-commit" ok "hook installed"
    else
        row "pre-commit" warn "not installed, run: make install-hooks"
    fi
    case $KIT_WRITER in
        off) row "writer" skip "off" ;;
        *)
            if command -v copilot >/dev/null 2>&1 || command -v claude >/dev/null 2>&1 || [[ -n $KIT_CLAUDE_BIN ]]; then
                row "writer" ok "$KIT_WRITER ($( { command -v copilot >/dev/null 2>&1 && echo copilot; command -v claude >/dev/null 2>&1 && echo claude; } | paste -sd, - ) found)"
            else
                row "writer" warn "no Copilot or Claude CLI, run: make writer-setup"
            fi ;;
    esac
    echo
    if (( FAILS > 0 )); then bad "$FAILS missing, fix those first"; return 1
    elif (( WARNS > 0 )); then warn "ready, with $WARNS thing(s) to do"
    else ok "all good"; fi
}

# ── stats ───────────────────────────────────────────────────────────────────────────────
LANGS=("Rust|rs" "TypeScript|ts tsx" "JavaScript|js mjs cjs jsx" "Swift|swift" "Python|py" "Shell|sh bash zsh"
       "Kotlin|kt" "Go|go" "C and C++|c h cc cpp hpp" "CSS|css scss" "HTML|html" "QML|qml" "Markdown|md")

count_lines() { # extensions…
    local specs=() ext
    for ext in "$@"; do specs+=("*.$ext"); done
    git ls-files -z --cached --others --exclude-standard -- "${specs[@]}" ':(exclude)*lock*' ':(exclude)*.min.*' 2>/dev/null \
        | { IFS= read -r -d '' first || exit 0; { printf '%s\0' "$first"; cat; } | xargs -0 cat 2>/dev/null; } | wc -l | tr -d ' '
}

bar() { # n max → a bar of 28 cells with eighth-block precision
    local n=$1 max=$2 w=28 eighths full part i s="" P=(" " ▏ ▎ ▍ ▌ ▋ ▊ ▉)
    (( max < 1 )) && max=1
    eighths=$(( n * w * 8 / max )); full=$(( eighths / 8 )); part=$(( eighths % 8 ))
    for (( i = 0; i < full; i++ )); do s+="█"; done
    if (( full < w )); then s+="${P[$part]}"; for (( i = full + 1; i < w; i++ )); do s+="░"; done; fi
    printf '%s' "$s"
}

stats() {
    banner
    local entry name exts n i total=0 max=0 rows files commits people col
    local names=() counts=()
    for entry in "${LANGS[@]}"; do
        name=${entry%%|*}; exts=${entry#*|}
        # shellcheck disable=SC2086
        n=$(count_lines $exts)
        (( n > 0 )) || continue
        names+=("$name"); counts+=("$n"); total=$(( total + n )); (( n > max )) && max=$n
    done
    # sort by lines, largest first (small lists, so a selection sort keeps bash 3.2 happy)
    local j k tmp
    for (( i = 0; i < ${#names[@]}; i++ )); do
        k=$i
        for (( j = i + 1; j < ${#names[@]}; j++ )); do (( counts[j] > counts[k] )) && k=$j; done
        if (( k != i )); then
            tmp=${counts[i]}; counts[i]=${counts[k]}; counts[k]=$tmp
            tmp=${names[i]}; names[i]=${names[k]}; names[k]=$tmp
        fi
    done
    rows=${#names[@]}
    printf '  %sLines of code%s\n' "$B" "$R"
    for (( i = 0; i < rows; i++ )); do
        col=""; (( FANCY )) && col=$'\e[38;5;'"${PALETTE[$(( i % ${#PALETTE[@]} ))]}m"
        printf '  %s%-12s%s %s%s%s %6d\n' "$col" "${names[i]}" "$R" "$col" "$(bar "${counts[i]}" "$max")" "$R" "${counts[i]}"
    done
    files=$(git ls-files --cached --others --exclude-standard | wc -l | tr -d ' ')
    commits=$(git rev-list --count HEAD 2>/dev/null || echo 0)
    people=$(git shortlog -sn HEAD 2>/dev/null | wc -l | tr -d ' ')
    printf '\n  %s%s lines  ·  %s files  ·  %s commits  ·  %s contributor(s)%s\n\n' "$D" "$total" "$files" "$commits" "$people" "$R"
}

# ── status ──────────────────────────────────────────────────────────────────────────────
status() {
    banner
    local branch upstream ahead=0 behind=0 staged modified untracked last
    branch=$(git symbolic-ref --short -q HEAD 2>/dev/null || echo "detached at $(git rev-parse --short HEAD)")
    upstream=$(git rev-parse --abbrev-ref --symbolic-full-name '@{u}' 2>/dev/null || true)
    if [[ -n $upstream ]]; then
        read -r behind ahead < <(git rev-list --left-right --count "$upstream"...HEAD 2>/dev/null || echo "0 0")
    fi
    staged=$(git diff --cached --name-only | wc -l | tr -d ' ')
    modified=$(git diff --name-only | wc -l | tr -d ' ')
    untracked=$(git ls-files --others --exclude-standard | wc -l | tr -d ' ')
    printf '  %s⎇%s  %s%s%s' "$D" "$R" "$CYN$B" "$branch" "$R"
    if [[ -n $upstream ]]; then
        printf '  %s→ %s%s' "$D" "$upstream" "$R"
        (( ahead > 0 )) && printf '  %s↑%s%s' "$GRN" "$ahead" "$R"
        (( behind > 0 )) && printf '  %s↓%s%s' "$YEL" "$behind" "$R"
        (( ahead == 0 && behind == 0 )) && printf '  %sin sync%s' "$D" "$R"
    else
        printf '  %sno upstream%s' "$D" "$R"
    fi
    printf '\n\n'
    if (( staged + modified + untracked == 0 )); then
        ok "working tree clean"
    else
        (( staged > 0 ))    && printf '  %s●%s %-3s staged\n' "$GRN" "$R" "$staged"
        (( modified > 0 ))  && printf '  %s✎%s %-3s modified\n' "$YEL" "$R" "$modified"
        (( untracked > 0 )) && printf '  %s?%s %-3s untracked\n' "$BLU" "$R" "$untracked"
    fi
    last=$(git log -1 --format='%C(yellow)%h%C(reset) %s %C(dim)(%cr)%C(reset)' 2>/dev/null || true)
    [[ -n $last ]] && printf '\n  %slast%s  %s\n' "$D" "$R" "$last"
    echo
}

# ── help ────────────────────────────────────────────────────────────────────────────────
# Reads "target: ## text" and "##@ Section" lines from the makefiles it is given.
help() {
    banner
    context_line
    local width
    width=$(grep -hoE '^[0-9a-zA-Z_-]+:.*## ' "$@" | sed 's/:.*//' | awk '{ if (length($0) > m) m = length($0) } END { print m + 0 }')
    printf '\n  %sUsage:%s make %s<target>%s\n' "$B" "$R" "$CYN" "$R"
    # Sections are collected first so "Start here" can come first, then the rest in file order.
    awk -v W="$width" -v R="$R" -v C="$CYN" -v D="$D" -v M="$MAG" '
        /^##@/ {
            cur = substr($0, 5)
            if (!(cur in text)) { order[++n] = cur; text[cur] = "" }
            next
        }
        /^[0-9a-zA-Z_-]+:.*## / {
            split($0, a, ":.*## ")
            text[cur] = text[cur] sprintf("    %s%-" W "s%s %s%s%s\n", C, a[1], R, D, a[2], R)
        }
        function show(s) { printf "\n  %s%s%s\n%s", M, s, R, text[s] }
        END {
            for (i = 1; i <= n; i++) if (order[i] == "Start here") show(order[i])
            for (i = 1; i <= n; i++) if (order[i] != "Start here") show(order[i])
        }' "$@"
    echo
}

cmd=${1:-help}; shift || true
case $cmd in
    banner) banner ;;
    step) step "$@" ;;
    help) help "$@" ;;
    doctor) doctor ;;
    stats) stats ;;
    status) status ;;
    say) say "$*" ;;
    ok) ok "$*" ;;
    warn) warn "$*" ;;
    bad) bad "$*" ;;
    skip) skip "$@" ;;
    done) finish "$*" ;;
    *) echo "unknown command: $cmd" >&2; exit 2 ;;
esac
