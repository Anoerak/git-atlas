#!/bin/bash

# GitHub Copilot CLI or Claude Code as the writer of branch, commit and pull request text. Sourced after lib/config.sh
# and lib/ui.sh. KIT_WRITER picks one, "ask" offers those installed, "off" hides both.
# The writer only sees the text in the prompt: every tool is denied and it runs in an empty directory.

WRITER_MAX_CHARS=60000
# Copilot takes the prompt as one argument, and Linux refuses an argument over 128 KiB.
WRITER_MAX_BYTES=120000
COPILOT_DOCS=https://docs.github.com/en/copilot/how-tos/copilot-cli/set-up-copilot-cli/install-copilot-cli
CLAUDE_DOCS=https://code.claude.com/docs/en/setup
WRITER_DIFF_SKIP=(':(exclude)*.lock' ':(exclude)*package-lock.json' ':(exclude).env*' ':(exclude)kit.local.sh'
    ':(exclude)*.pem' ':(exclude)*.p12' "${KIT_DIFF_SKIP[@]}")

# The host name of origin in lowercase (example.ghe.com). Fails when there is no origin or it has no host.
origin_host() {
    local url host
    url=$(git remote get-url origin 2>/dev/null) || return 1
    host=$(sed -E -e 's#^[a-z+]+://([^@/]*@)?([^/:]+).*#\2#' -e t -e 's#^[^@]+@([^:]+):.*#\1#' <<< "$url")
    [[ $host =~ ^[A-Za-z0-9.-]+$ ]] || return 1
    tr '[:upper:]' '[:lower:]' <<< "$host"
}

# The host of origin as copilot login wants it (https://example.ghe.com). Prints nothing for github.com.
copilot_login_host() {
    local host
    host=$(origin_host) || return 0
    [[ $host != github.com ]] && echo "https://$host"
    return 0
}

# The host and login Copilot last signed in with, as "example.ghe.com login", read from its own state file. Fails when
# the file or the entry is missing. Only these two values are read, because the file can hold a token.
copilot_account() {
    local cfg=${COPILOT_HOME:-$HOME/.copilot}/config.json entry key value account=
    [[ -r $cfg ]] || return 1
    entry=$(tr '\n' ' ' < "$cfg" | sed -nE 's/.*"lastLoggedInUser"[[:space:]]*:[[:space:]]*\{([^}]*)\}.*/\1/p')
    for key in host login; do
        value=$(sed -nE 's/.*"'"$key"'"[[:space:]]*:[[:space:]]*"([^"]+)".*/\1/p' <<< "$entry")
        [[ $value =~ ^[A-Za-z0-9._:/-]+$ ]] || return 1
        if [[ $key == host ]]; then
            value=$(sed -E -e 's#^[A-Za-z+]+://##' -e 's#/.*$##' <<< "$value" | tr '[:upper:]' '[:lower:]')
        fi
        account+="$value "
    done
    echo "${account% }"
}

# Offers the package managers found here. Succeeds when copilot is on the PATH afterwards.
copilot_install() {
    local options=() commands=() i
    if command -v brew >/dev/null; then
        options+=("Homebrew: brew install --cask copilot-cli")
        commands+=("brew install --cask copilot-cli")
    fi
    if command -v npm >/dev/null; then
        options+=("npm, needs Node.js 22 or later: npm install -g @github/copilot")
        commands+=("npm install -g @github/copilot")
    fi
    if command -v winget >/dev/null; then
        options+=("WinGet: winget install GitHub.Copilot")
        commands+=("winget install GitHub.Copilot")
    fi

    echo ""
    echo -e "${YELLOW}GitHub Copilot CLI is not installed.${RESET} It needs a GitHub Copilot subscription."
    if [[ ${#commands[@]} -eq 0 ]]; then
        echo "Homebrew, npm and WinGet were not found. Install it as described on $COPILOT_DOCS"
        return 1
    fi

    MENU_DEFAULT=1 menu "Install it with" "${options[@]}" "Not now"
    [[ $MENU_ANSWER == "Not now" ]] && return 1
    for i in "${!options[@]}"; do
        [[ ${options[$i]} == "$MENU_ANSWER" ]] || continue
        echo -e "${DIM}Running:${RESET} ${commands[$i]}"
        if ! bash -c "${commands[$i]}"; then
            echo -e "${RED}✗ The install failed. Other ways to install it: $COPILOT_DOCS${RESET}"
            return 1
        fi
    done

    hash -r
    command -v copilot >/dev/null && return 0
    echo -e "${YELLOW}Installed, but copilot is not on the PATH of this terminal yet. Open a new terminal and run the command again.${RESET}"
    return 1
}

# Signs in against the host of the repository, so a company account is used rather than github.com.
copilot_login() {
    local host args=(login)
    host=$(copilot_login_host)
    [[ -n $host ]] && args+=(--host "$host")
    echo ""
    echo -e "${DIM}Running:${RESET} copilot ${args[*]}"
    echo -e "${DIM}It opens your browser. Sign in with the account that has GitHub Copilot${host:+ on $host}.${RESET}"
    copilot "${args[@]}"
}

# Checks, before anything is sent, that Copilot is signed in on the host of origin, so a personal github.com account
# does not receive the changes of a company repository. Succeeds when the prompt may go. Copilot cannot be asked which
# account it uses, so this reads the login it stored, and a token in the environment, which Copilot may use instead,
# cannot be checked at all.
copilot_account_ok() {
    local wanted account var name options
    if ! wanted=$(origin_host); then
        account=$(copilot_account) || account="an account that cannot be read"
        echo -e "${YELLOW}There is no origin host to compare the Copilot account with.${RESET}"
        confirm "Send the changes to $account?" n
        return
    fi

    while true; do
        var=""
        for name in COPILOT_GITHUB_TOKEN GH_TOKEN GITHUB_TOKEN; do
            if [[ -n ${!name:-} ]]; then var=$name; break; fi
        done
        options=("Sign in to $wanted" "Send it anyway" "Cancel")

        if [[ -n $var ]]; then
            options=("Cancel" "Send it anyway")
            echo ""
            echo -e "${YELLOW}$var is set.${RESET} Copilot may use it instead of the account it signed in with, so its host cannot be checked. This repository is on $wanted."
        elif account=$(copilot_account); then
            if [[ ${account% *} == "$wanted" ]]; then
                echo -e "${DIM}Copilot account: ${account#* } on ${account% *}${RESET}"
                return 0
            fi
            echo ""
            echo -e "${YELLOW}Copilot is signed in as ${account#* } on ${account% *}, but this repository is on $wanted.${RESET} The changes would go to that account."
        else
            echo ""
            echo -e "${YELLOW}Copilot is not signed in, or its sign-in could not be read.${RESET} This repository is on $wanted."
        fi

        MENU_DEFAULT=1 menu "What now?" "${options[@]}"
        case "$MENU_ANSWER" in
            "Sign in to"*) copilot_login || return 1 ;;
            "Send it anyway") return 0 ;;
            *) echo -e "${YELLOW}Nothing was sent.${RESET}"; return 1 ;;
        esac
    done
}

# The prompt in $1 kept to WRITER_MAX_BYTES bytes. The instructions come first, so only data is lost: the cut falls
# at the end of a line, never inside a character.
writer_fit() {
    if (($(printf '%s' "$1" | wc -c) <= WRITER_MAX_BYTES)); then
        printf '%s' "$1"
        return
    fi
    echo -e "${DIM}The prompt is long, so only its first $((WRITER_MAX_BYTES / 1000)) KB are sent.${RESET}" >&2
    printf '%s' "$1" | head -c "$WRITER_MAX_BYTES" | sed '$d'
    printf '[cut here, the rest is left out]'
}

claude_bin() { echo "${KIT_CLAUDE_BIN:-$(command -v claude)}"; }

claude_install() {
    local options=() commands=()
    command -v brew >/dev/null && { options+=("Homebrew: brew install --cask claude-code"); commands+=("brew install --cask claude-code"); }
    command -v npm >/dev/null && { options+=("npm: npm install -g @anthropic-ai/claude-code"); commands+=("npm install -g @anthropic-ai/claude-code"); }
    echo ""
    echo -e "${YELLOW}Claude Code is not installed.${RESET}"
    [[ ${#commands[@]} -gt 0 ]] || { echo "Install it as described on $CLAUDE_DOCS"; return 1; }
    MENU_DEFAULT=1 menu "Install it with" "${options[@]}" "Not now"
    local i
    for i in "${!options[@]}"; do
        [[ ${options[$i]} == "$MENU_ANSWER" ]] || continue
        echo -e "${DIM}Running:${RESET} ${commands[$i]}"
        bash -c "${commands[$i]}" || return 1
        hash -r
        [[ -n $(claude_bin) ]] && return 0
    done
    return 1
}

# A string field of `claude auth status`, which prints JSON.
claude_field() { sed -nE 's/.*"'"$1"'"[[:space:]]*:[[:space:]]*"([^"]*)".*/\1/p' <<< "$2" | head -1; }

# A Claude sign-in is not tied to the git host, so the account is shown and either matched against KIT_CLAUDE_ACCOUNT
# or confirmed before anything is sent.
claude_account_ok() {
    local bin var status email org
    bin=$(claude_bin)
    for var in ANTHROPIC_API_KEY ANTHROPIC_AUTH_TOKEN CLAUDE_CODE_OAUTH_TOKEN CLAUDE_CODE_USE_BEDROCK CLAUDE_CODE_USE_VERTEX; do
        [[ -n ${!var:-} ]] || continue
        echo -e "${YELLOW}$var is set.${RESET} Claude uses it instead of its sign-in, so the account cannot be checked."
        confirm "Send it anyway?" n && return 0
        return 1
    done

    if ! status=$("$bin" auth status 2>/dev/null); then
        echo -e "${YELLOW}Claude is not signed in.${RESET}"
        confirm "Sign in now?" y || return 1
        "$bin" auth login && status=$("$bin" auth status 2>/dev/null) || return 1
    fi
    email=$(claude_field email "$status")
    org=$(claude_field orgName "$status")
    echo -e "${DIM}Claude account: ${email:-unknown}${org:+, $org}${RESET}"
    if [[ -n $KIT_CLAUDE_ACCOUNT ]]; then
        [[ $email == "$KIT_CLAUDE_ACCOUNT" ]] && return 0
        echo -e "${RED}This repository expects $KIT_CLAUDE_ACCOUNT. Nothing was sent.${RESET}"
        return 1
    fi
    confirm "Send the changes to this account?" n
}

# One call each. $1 is the prompt, the answer goes to stdout.
copilot_call() {
    local args=(-s --no-color --no-ask-user --no-custom-instructions --disable-builtin-mcps --no-auto-update
        --available-tools kit-no-tools --deny-tool shell --deny-tool write --deny-tool url --disallow-temp-dir)
    [[ -n $KIT_COPILOT_MODEL ]] && args+=(--model "$KIT_COPILOT_MODEL")
    # Pins the sign-in to the repository's host, also when Copilot falls back to a token it finds elsewhere.
    local host
    host=$(origin_host) && export COPILOT_GH_HOST=$host
    copilot -p "$1" "${args[@]}" </dev/null
}

claude_call() {
    local args=(-p --tools "" --disallowedTools "mcp__*" --strict-mcp-config --no-session-persistence
        --setting-sources user --disable-slash-commands)
    [[ -n $KIT_CLAUDE_MODEL ]] && args+=(--model "$KIT_CLAUDE_MODEL")
    "$(claude_bin)" "${args[@]}" <<< "$1"
}

writer_title() { [[ $1 == claude ]] && echo Claude || echo Copilot; }

# Installs the writer when missing and checks its account. $1 is copilot or claude.
writer_ready() {
    if [[ $1 == claude ]]; then
        [[ -n $(claude_bin) ]] || claude_install || return 1
        claude_account_ok
    else
        command -v copilot >/dev/null || copilot_install || return 1
        copilot_account_ok
    fi
}

# Asks the writer in WRITER and puts the answer in WRITER_ANSWER. $1 is the whole prompt, data included.
writer_ask() {
    local dir err status prompt signed_in=false name
    name=$(writer_title "$WRITER")
    writer_ready "$WRITER" || return 1
    prompt=$(writer_fit "$1")
    dir=$(mktemp -d) || return 1
    err=$(mktemp) || return 1

    while true; do
        echo -e "${DIM}Asking $name...${RESET}"
        WRITER_ANSWER=$(cd "$dir" && "${WRITER}_call" "$prompt" 2>"$err")
        status=$?
        if [[ $status -eq 0 && -n ${WRITER_ANSWER//[[:space:]]/} ]]; then
            rm -rf "$dir" "$err"
            return 0
        fi

        echo -e "${RED}✗ $name did not answer.${RESET}"
        sed 's/^/  /' "$err" | head -12
        if [[ $WRITER == copilot && $signed_in == false ]] && grep -qi 'authenticat' "$err" && confirm "Sign in to GitHub Copilot now?" y; then
            signed_in=true
            copilot_login && continue
        fi
        rm -rf "$dir" "$err"
        return 1
    done
}

# Asks where the text comes from. $1 names the changes ("the staged changes"), $2 is yes when there are some.
# Puts copilot or claude in WRITER, content, words or manual in WRITER_SOURCE, and what was typed in WRITER_WORDS.
writer_source() {
    local options=() name
    WRITER="" WRITER_SOURCE=manual WRITER_WORDS=""
    case $KIT_WRITER in
        off) return 0 ;;
        copilot | claude) WRITER=$KIT_WRITER ;;
        *)
            command -v copilot >/dev/null && options+=("Copilot")
            [[ -n $(claude_bin) ]] && options+=("Claude")
            [[ ${#options[@]} -gt 0 ]] || options=("Copilot" "Claude")
            MENU_DEFAULT=1 menu "Who writes it?" "${options[@]}" "I write it myself"
            case $MENU_ANSWER in
                Copilot) WRITER=copilot ;;
                Claude) WRITER=claude ;;
                *) return 0 ;;
            esac
            ;;
    esac
    name=$(writer_title "$WRITER")

    options=()
    [[ $2 == yes ]] && options+=("$name, from $1")
    options+=("$name, from a few words I type" "I write it myself")
    MENU_DEFAULT=1 menu "From what?" "${options[@]}"
    case $MENU_ANSWER in
        "$name, from $1") WRITER_SOURCE=content ;;
        "$name, from a few words I type")
            echo -ne "${YELLOW}Say it in a few words${RESET}: "
            read -r WRITER_WORDS || exit 1
            [[ -n ${WRITER_WORDS//[[:space:]]/} ]] && WRITER_SOURCE=words
            ;;
    esac
}

# A labelled piece of data for a prompt, cut to the size limit. $1 is the label, $2 the text.
writer_block() {
    local text=$2
    if ((${#text} > WRITER_MAX_CHARS)); then
        text="${text:0:$WRITER_MAX_CHARS}"$'\n[cut here, the rest is left out]'
    fi
    printf '\n=== %s ===\n%s\n' "$1" "$text"
}

# The first line of an answer that has text and is not a code fence, without bullets, quotes or backticks around it, and
# without dashes used as punctuation. Prints nothing when the answer has no such line.
writer_line() {
    { grep -v '^[[:space:]]*```' <<< "$1" || true; } | { grep -m1 '[^[:space:]]' || true; } |
        sed -E 's/^[[:space:]"`'"'"'*-]+//; s/[[:space:]"`'"'"']+$//; s/ (–|—) /, /g'
}

# A branch name part from an answer: lowercase words joined by hyphens, at most 60 characters.
writer_slug() {
    local slug
    slug=$(writer_line "$1" | tr '[:upper:]' '[:lower:]' | sed -E 's/[^a-z0-9]+/-/g; s/^-+//; s/-+$//')
    if ((${#slug} > 60)); then
        slug=$(cut -c1-60 <<< "$slug" | sed -E 's/-[^-]*$//')
    fi
    echo "$slug"
}
