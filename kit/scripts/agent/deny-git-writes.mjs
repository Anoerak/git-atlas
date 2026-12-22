/**
 * preToolUse hook: denies the git writes and make targets the agent contract reserves for the developer.
 * Reads one JSON object on stdin, writes one JSON decision on stdout. Input it cannot read is allowed.
 */

import { Buffer } from 'node:buffer';
import process from 'node:process';

import { forbiddenShell } from './shell-command-classifier.mjs';

const SHELL_TOOLS = /^(?:bash|powershell|shell|sh|execute|run_?in_?terminal|terminal)$/i;
const REASON = 'Blocked by .github/hooks/git-guard.json: staging, committing, pushing, switching branch and make branch, commit, pr or release belong to the developer. Propose the command instead.';

// Shell tools are told apart by a `command` argument, so a tool name this script does not know still counts.
const commandOf = (input) => {
    const tool = input.toolName ?? input.tool_name ?? '';
    let args = input.toolArgs ?? input.tool_input ?? input.toolInput;

    if (typeof args === 'string') {
        try {
            args = JSON.parse(args);
        } catch {
            return SHELL_TOOLS.test(tool) ? args : '';
        }
    }

    if (args === null || typeof args !== 'object') {
        return '';
    }

    return [args.command, args.cmd].find((value) => typeof value === 'string') ?? '';
};

const verdict = (raw) => {
    try {
        const command = commandOf(JSON.parse(raw));

        return forbiddenShell(command) ? REASON : null;
    } catch {
        return null;
    }
};

const readStdin = async () => {
    const chunks = [];

    for await (const chunk of process.stdin) {
        chunks.push(chunk);
    }

    return Buffer.concat(chunks).toString('utf8');
};

const reason = verdict(await readStdin());

if (reason === null) {
    process.stdout.write('{}\n');
} else {
    process.stdout.write(`${JSON.stringify({ permissionDecision: 'deny', permissionDecisionReason: reason })}\n`);
    process.stderr.write(`${reason}\n`);
    process.exitCode = 2;
}
