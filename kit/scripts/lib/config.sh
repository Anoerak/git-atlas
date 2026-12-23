#!/bin/bash

# Settings of the kit. Sourced first by every script: moves to the repository root, then reads
# kit.config.sh (committed, the project's rules) and kit.local.sh (ignored, your accounts).

KIT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
KIT_ROOT=$(git rev-parse --show-toplevel 2>/dev/null) || { echo "Not a git repository" >&2; exit 1; }
cd "$KIT_ROOT" || exit 1

# Set in the environment, these win over both files: KIT_WRITER=off make commit
kit_env_writer=${KIT_WRITER:-}

KIT_PROJECT=$(basename "$KIT_ROOT")
KIT_TAGLINE=""                         # the line under the banner of make help
KIT_TOOLS=()                           # "Label::command::only on this OS::optional", shown by make doctor
KIT_MODULES=(General Internal)
KIT_BRANCH_TYPES=(feature bugfix hotfix refactor docs test chore release)
KIT_MILESTONE=optional                 # off | optional | required
KIT_RELEASES=("v|CHANGELOG.md")        # "<tag prefix>|<changelog, may be empty>"
KIT_CHECKS=()                          # "Label::command::changed-path regex::optional"
KIT_DIFF_SKIP=()                       # git pathspecs left out of what the writer reads
KIT_REVIEW_LIMIT=15
KIT_REVIEW_RULES=()                    # "reason::path regex"
KIT_CONTEXT_ROOTS='.github|apps|src|scripts|tests|config|kit'

KIT_USER=""
KIT_WRITER=ask                         # ask | copilot | claude | off
KIT_GIT_EMAIL=""                       # make commit and pr stop when git would use another address
KIT_COPILOT_MODEL=""
KIT_COPILOT_HOME=""                    # a second Copilot sign-in, kept apart from the default one
KIT_CLAUDE_MODEL=""
KIT_CLAUDE_CONFIG_DIR=""               # the same for Claude
KIT_CLAUDE_ACCOUNT=""                  # expected email of the Claude sign-in
KIT_CLAUDE_BIN=""

[[ -f kit.config.sh ]] && source ./kit.config.sh
[[ -f kit.local.sh ]] && source ./kit.local.sh
[[ -n $kit_env_writer ]] && KIT_WRITER=$kit_env_writer

[[ -n $KIT_COPILOT_HOME ]] && export COPILOT_HOME=$KIT_COPILOT_HOME
[[ -n $KIT_CLAUDE_CONFIG_DIR ]] && export CLAUDE_CONFIG_DIR=$KIT_CLAUDE_CONFIG_DIR

# Stops when the next commit would carry another address than the one this repository expects.
kit_check_identity() {
    local email
    [[ -n $KIT_GIT_EMAIL ]] || return 0
    email=$(git config user.email)
    [[ $email == "$KIT_GIT_EMAIL" ]] && return 0
    echo "git would commit as ${email:-nobody}, but this repository expects $KIT_GIT_EMAIL." >&2
    echo "Fix it with: git config --local user.email $KIT_GIT_EMAIL" >&2
    exit 1
}
