#!/bin/bash

# Runs a long command and, on macOS with terminal-notifier, says how it ended. Keeps the exit code.
# Usage: notify.sh <label> <command> [arguments]

label=$1
shift
"$@"
status=$?

notifier=$(command -v terminal-notifier || echo "$HOME/Applications/terminal-notifier.app/Contents/MacOS/terminal-notifier")
if [[ -x $notifier ]]; then
    if [[ $status -eq 0 ]]; then
        message="Completed successfully" sound=default
    else
        message="Failed with exit code $status" sound=Basso
    fi
    "$notifier" -title "$(basename "$PWD")" -subtitle "$label" -message "$message" -sound "$sound" >/dev/null 2>&1 || true
fi
exit $status
