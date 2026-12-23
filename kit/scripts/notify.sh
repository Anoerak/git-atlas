#!/bin/bash

# Runs a long command and says how it ended: notify-send on Linux, terminal-notifier on macOS. Keeps the exit code.
# Usage: notify.sh <label> <command> [arguments]

label=$1
shift
"$@"
status=$?

if command -v notify-send >/dev/null 2>&1; then
    if [[ $status -eq 0 ]]; then message="Completed successfully" icon=emblem-ok-symbolic
    else message="Failed with exit code $status" icon=dialog-error-symbolic; fi
    notify-send -a "$(basename "$PWD")" -i "$icon" "$label" "$message" >/dev/null 2>&1 || true
    exit $status
fi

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
