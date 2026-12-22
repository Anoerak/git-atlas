import { basename } from 'node:path';

const GIT_WRITES = [
    'add', 'commit', 'push', 'pull', 'checkout', 'switch', 'stash', 'reset', 'rebase', 'merge',
    'cherry-pick', 'revert', 'restore', 'clean', 'am', 'rm', 'mv', 'worktree',
];
const MAKE_TARGETS = ['branch', 'commit', 'pr', 'release'];

const tokenize = (command) => command.match(/(?:'[^']*'|"(?:\\.|[^"\\])*"|\\.|[^\s;&|()`])+|&&|\|\||[;&|()`\n]/g) ?? [];
const unquote = (token) =>
    token.replace(/'([^']*)'|"((?:\\.|[^"\\])*)"|\\(.)/g, (_, single, double, escaped) => single ?? double ?? escaped);

const optionArguments = new Set(['-C', '-c', '--git-dir', '--work-tree', '--namespace', '--config-env']);
const makeOptionArguments = new Set(['-C', '-f', '-j', '--directory', '--file', '--makefile', '--jobs']);
const wrappers = new Set(['command', 'exec', 'nohup', 'time']);
const shellCommands = new Set(['sh', 'bash', 'zsh', 'dash', 'ksh']);
const separators = new Set([';', '&', '&&', '|', '||', '(', ')', '`', '\n']);
const prefixes = new Set(['if', 'then', 'else', 'elif', 'while', 'until', 'do', '{', '}', '!']);

const skipOptions = (words, start, optionsWithArguments) => {
    let index = start;
    while (index < words.length && words[index].startsWith('-')) {
        const option = words[index++];
        if (option === '--') {
            break;
        }
        if (optionsWithArguments.has(option)) {
            if ((option === '-j' || option === '--jobs') && !/^\d+$/.test(words[index] ?? '')) {
                continue;
            }
            index++;
        }
    }
    return index;
};

const forbiddenGit = (words) => {
    const index = skipOptions(words, 1, optionArguments);
    const action = words[index];
    if (action === 'branch') {
        const args = words.slice(index + 1);
        if (
            args.some((word) =>
                /^-[dDmMcfu]|^--(?:delete|move|copy|force|set-upstream-to|unset-upstream|edit-description)(?:=|$)/.test(
                    word,
                ),
            )
        ) {
            return true;
        }
        if (
            args.some((word) =>
                /^-(?:l|r|a)$|^--(?:list|contains|no-contains|merged|no-merged|points-at)(?:=|$)/.test(word),
            )
        ) {
            return false;
        }
        return args.some((word) => !word.startsWith('-'));
    }
    if ((action === 'stash' || action === 'worktree') && ['list', 'show'].includes(words[index + 1])) {
        return false;
    }
    return GIT_WRITES.includes(action);
};

const commandIndex = (words) => {
    let index = 0;
    while (index < words.length) {
        const word = words[index];
        if (prefixes.has(word) || /^[A-Za-z_]\w*=/.test(word)) {
            index++;
        } else if (wrappers.has(word)) {
            index = skipOptions(words, index + 1, new Set(['-a']));
        } else if (word === 'env' || word === 'sudo') {
            index = skipOptions(
                words,
                index + 1,
                new Set(['-u', '-g', '-h', '-C', '--user', '--group', '--unset', '--chdir']),
            );
        } else {
            break;
        }
    }
    return index;
};

const forbiddenCommand = (words, depth = 0) => {
    if (depth > 8 || words.length === 0) {
        return false;
    }
    const index = commandIndex(words);
    const command = basename(words[index] ?? '');
    const args = words.slice(index);
    if (command === 'git') {
        return forbiddenGit(args);
    }
    if (command === 'make') {
        return args.slice(skipOptions(args, 1, makeOptionArguments)).some((word) => MAKE_TARGETS.includes(word));
    }
    if (shellCommands.has(command)) {
        const option = args.findIndex((word, position) => position > 0 && /^-[a-z]*c[a-z]*$/.test(word));
        return option !== -1 && forbiddenShell(args[option + 1] ?? '', depth + 1);
    }
    if (command === 'eval') {
        return forbiddenShell(args.slice(1).join(' '), depth + 1);
    }
    if (command === 'xargs' || command === 'find') {
        const nested = args.findIndex((word, position) => position > 0 && ['git', 'make'].includes(basename(word)));
        return nested !== -1 && forbiddenCommand(args.slice(nested), depth + 1);
    }
    return false;
};

const hasShellCommand = (line) => {
    let words = [];

    for (const token of tokenize(line)) {
        if (separators.has(token)) {
            if (shellCommands.has(basename(words[commandIndex(words)] ?? ''))) {
                return true;
            }
            words = [];
        } else {
            words.push(unquote(token));
        }
    }

    return shellCommands.has(basename(words[commandIndex(words)] ?? ''));
};

const normalizeLineContinuations = (command) => {
    let normalized = '';
    let quote = '';

    for (let index = 0; index < command.length;) {
        const character = command[index];

        if (quote === "'") {
            normalized += character;
            if (character === "'") {
                quote = '';
            }
            index++;
            continue;
        }

        if (character === '\\') {
            const newlineLength = command[index + 1] === '\r' && command[index + 2] === '\n'
                ? 2
                : command[index + 1] === '\n' ? 1 : 0;
            if (newlineLength > 0) {
                index += newlineLength + 1;
                continue;
            }
            normalized += character;
            if (index + 1 < command.length) {
                normalized += command[index + 1];
                index += 2;
                continue;
            }
        } else {
            if (quote === '"' && character === '"') {
                quote = '';
            } else if (quote === '' && (character === '"' || character === "'")) {
                quote = character;
            }
            normalized += character;
        }

        index++;
    }

    return normalized;
};

const hereDocuments = (line) => {
    const declarations = [];
    let quote = '';
    let arithmeticDepth = 0;

    for (let index = 0; index < line.length; index++) {
        const character = line[index];
        if (character === '\\' && quote !== "'" && index + 1 < line.length) {
            index++;
            continue;
        }
        if (quote === "'") {
            if (character === "'") {
                quote = '';
            }
            continue;
        }
        if (quote === '"') {
            if (character === '"') {
                quote = '';
            }
            continue;
        }
        if (character === "'" || character === '"') {
            quote = character;
            continue;
        }
        if (arithmeticDepth > 0) {
            if (character === '(') {
                arithmeticDepth++;
            } else if (character === ')') {
                arithmeticDepth--;
            }
            continue;
        }
        if (
            (character === '$' && line[index + 1] === '(' && line[index + 2] === '(')
            || (character === '(' && line[index + 1] === '(')
        ) {
            arithmeticDepth = 2;
            index += character === '$' ? 2 : 1;
            continue;
        }
        if (character === '#' && (index === 0 || /[\s;&|()]/.test(line[index - 1]))) {
            break;
        }
        if (character !== '<' || line[index + 1] !== '<' || line[index + 2] === '<') {
            continue;
        }

        let delimiterIndex = index + 2;
        const stripTabs = line[delimiterIndex] === '-';
        if (stripTabs) {
            delimiterIndex++;
        }
        while (line[delimiterIndex] === ' ' || line[delimiterIndex] === '\t') {
            delimiterIndex++;
        }

        let delimiter = '';
        let delimiterQuote = '';
        let quoted = false;
        while (delimiterIndex < line.length) {
            const part = line[delimiterIndex];
            if (delimiterQuote === '' && /[\s;&|()<>]/.test(part)) {
                break;
            }
            if (part === '\\' && delimiterQuote !== "'" && delimiterIndex + 1 < line.length) {
                quoted = true;
                delimiter += line[delimiterIndex + 1];
                delimiterIndex += 2;
                continue;
            }
            if (delimiterQuote === '') {
                if (part === "'" || part === '"') {
                    delimiterQuote = part;
                    quoted = true;
                    delimiterIndex++;
                    continue;
                }
            } else if (part === delimiterQuote) {
                delimiterQuote = '';
                delimiterIndex++;
                continue;
            }
            delimiter += part;
            delimiterIndex++;
        }

        if (delimiter !== '') {
            declarations.push({ delimiter, quoted, stripTabs });
            index = delimiterIndex - 1;
        }
    }

    return declarations;
};

const stripHereDocumentBodies = (command) => {
    const lines = command.split('\n');
    const shellLines = [];
    const expandableBodies = [];
    const executableBodies = [];

    for (let index = 0; index < lines.length; index++) {
        const line = lines[index];
        shellLines.push(line);

        for (const { delimiter, quoted, stripTabs } of hereDocuments(line)) {
            let body = '';
            let bodyIndex = index + 1;
            let foundDelimiter = false;
            const executesBody = hasShellCommand(line);

            while (bodyIndex < lines.length) {
                const bodyLine = lines[bodyIndex];
                const delimiterLine = stripTabs ? bodyLine.replace(/^\t+/, '') : bodyLine;
                if (delimiterLine === delimiter) {
                    foundDelimiter = true;
                    break;
                }
                if (!quoted || executesBody) {
                    body += `${bodyLine}\n`;
                }
                bodyIndex++;
            }
            if (!foundDelimiter) {
                shellLines.push(...lines.slice(index + 1));
                return { command: shellLines.join('\n'), expandableBodies, executableBodies };
            }
            index = bodyIndex;
            if (executesBody) {
                executableBodies.push(body);
            } else if (!quoted) {
                expandableBodies.push(body);
            }
        }
    }

    return { command: shellLines.join('\n'), expandableBodies, executableBodies };
};

const substitutionAt = (command, start) => {
    const parentheses = [null];
    let quote = '';

    for (let index = start + 2; index < command.length; index++) {
        const character = command[index];
        if (character === '\\' && quote !== "'" && index + 1 < command.length) {
            index++;
            continue;
        }
        if (quote === "'") {
            if (character === "'") {
                quote = '';
            }
            continue;
        }
        if (quote === '"') {
            if (character === '"') {
                quote = '';
            } else if (character === '$' && command[index + 1] === '(') {
                parentheses.push(quote);
                quote = '';
                index++;
            }
            continue;
        }
        if (quote === '`') {
            if (character === '`') {
                quote = '';
            }
            continue;
        }
        if (character === "'" || character === '"') {
            quote = character;
        } else if (character === '`') {
            quote = '`';
        } else if (character === '$' && command[index + 1] === '(') {
            parentheses.push(null);
            index++;
        } else if (character === '(') {
            parentheses.push(null);
        } else if (character === ')') {
            const previousQuote = parentheses.pop();
            if (parentheses.length === 0) {
                return { body: command.slice(start + 2, index), end: index + 1 };
            }
            quote = previousQuote ?? '';
        }
    }

    return null;
};

const substitutions = (command, hereDocument = false) => {
    let masked = '';
    let quote = '';
    const bodies = [];

    for (let index = 0; index < command.length;) {
        const character = command[index];
        if (character === '\\' && (!hereDocument || index + 1 < command.length)) {
            masked += command.slice(index, Math.min(index + 2, command.length));
            index += 2;
            continue;
        }
        if (!hereDocument && quote === "'") {
            masked += character;
            if (character === "'") {
                quote = '';
            }
            index++;
            continue;
        }
        if (!hereDocument && quote === '"') {
            if (character === '"') {
                quote = '';
            } else if (character === '$' && command[index + 1] === '(') {
                const substitution = substitutionAt(command, index);
                if (substitution !== null) {
                    bodies.push(substitution.body);
                    masked += '__COMMAND_SUBSTITUTION__';
                    index = substitution.end;
                    continue;
                }
            } else if (character === '`') {
                const end = command.indexOf('`', index + 1);
                if (end !== -1) {
                    bodies.push(command.slice(index + 1, end));
                    masked += '__COMMAND_SUBSTITUTION__';
                    index = end + 1;
                    continue;
                }
            }
            masked += character;
            index++;
            continue;
        }
        if (!hereDocument && (character === "'" || character === '"')) {
            quote = character;
            masked += character;
            index++;
            continue;
        }
        if (character === '$' && command[index + 1] === '(') {
            const substitution = substitutionAt(command, index);
            if (substitution !== null) {
                bodies.push(substitution.body);
                masked += '__COMMAND_SUBSTITUTION__';
                index = substitution.end;
                continue;
            }
        } else if (character === '`') {
            const end = command.indexOf('`', index + 1);
            if (end !== -1) {
                bodies.push(command.slice(index + 1, end));
                masked += '__COMMAND_SUBSTITUTION__';
                index = end + 1;
                continue;
            }
        }
        masked += character;
        index++;
    }

    return { command: masked, bodies };
};

const forbiddenShell = (command, depth = 0) => {
    if (depth > 8) {
        return false;
    }

    const { command: withoutHereDocuments, expandableBodies, executableBodies } = stripHereDocumentBodies(command);
    for (const body of executableBodies) {
        if (forbiddenShell(body, depth + 1)) {
            return true;
        }
    }
    for (const body of expandableBodies) {
        const { bodies } = substitutions(normalizeLineContinuations(body), true);
        for (const nested of bodies) {
            if (forbiddenShell(nested, depth + 1)) {
                return true;
            }
        }
    }

    const { command: withoutSubstitutions, bodies } = substitutions(
        normalizeLineContinuations(withoutHereDocuments),
    );
    for (const body of bodies) {
        if (forbiddenShell(body, depth + 1)) {
            return true;
        }
    }

    let words = [];
    for (const token of tokenize(withoutSubstitutions)) {
        if (separators.has(token)) {
            if (forbiddenCommand(words, depth)) {
                return true;
            }
            words = [];
        } else {
            words.push(unquote(token));
        }
    }
    return forbiddenCommand(words, depth);
};

export { forbiddenShell };
