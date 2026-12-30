// Git Atlas in the GNOME Shell top bar: its icon with the number of things that need you, and a menu with the repository, what is going on,
// the graph, the changes, the pull requests and the inbox, drawn as the cards of the Omarchy and Plasma widgets are. It reads the feed the
// app writes and asks the app to act through `gapplication`, one argument list at a time and never through a shell. It keeps no token and
// talks to no server.
//
// GNOME Shell has no tooltips for the rows of a menu and moves over them with the keys of its own (Tab, the arrows, Return), so the card
// has neither the tooltips nor the letter keys of the other two.

import Clutter from 'gi://Clutter';
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import GObject from 'gi://GObject';
import St from 'gi://St';

import {Extension, gettext as _, ngettext} from 'resource:///org/gnome/shell/extensions/extension.js';
import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';

import * as Model from './model.js';

const ICON = 'dev.gitatlas.GitAtlas-symbolic';
const POLL_SECONDS = 30;
// The colour of an activity's text in the top bar, by its kind; an ordinary one keeps the bar's own colour.
const TINT = {alert: '#f66', success: '#57e389', running: '#78aeed', info: ''};
// The tones of the cards, as the Omarchy widget has them: a line and a wash of the text colour, whatever the theme.
const LINE = 'rgba(128, 128, 128, 0.35)';
const WASH = 'rgba(128, 128, 128, 0.12)';
const AMBER = '#f8c04a';
const ACCENT = '#78aeed';
// The width the bars of the blocks are drawn at, in pixels: a bar of St cannot take a share of its parent.
const BAR = 300;
// The icons of the feed, as stock symbolic icons that every GNOME theme has.
const ICONS = {
    checks: 'emblem-synchronizing-symbolic', passed: 'emblem-ok-symbolic', failed: 'dialog-error-symbolic', dotted: 'content-loading-symbolic',
    push: 'go-up-symbolic', pull: 'go-down-symbolic', fetch: 'emblem-synchronizing-symbolic', operation: 'media-playlist-shuffle-symbolic',
    review: 'avatar-default-symbolic', merged: 'emblem-ok-symbolic', app: 'folder-symbolic', more: 'view-more-symbolic',
};
// The lanes of the graph: six colours, as the other cards have them, as red, green and blue for Cairo.
const LANES = [[0.47, 0.68, 0.93], [0.48, 0.64, 0.97], [0.34, 0.89, 0.54], [0.97, 0.76, 0.29], [0.75, 0.6, 1], [0.49, 0.81, 1]];
const LANE = 11;

function feedPath() {
    return GLib.build_filenamev([GLib.get_user_state_dir(), 'git-atlas', 'feed.json']);
}

function run(argv) {
    if (!argv)
        return;
    try {
        Gio.Subprocess.new(argv, Gio.SubprocessFlags.NONE);
    } catch (error) {
        console.error(`git-atlas: could not run ${argv[0]}: ${error.message}`);
    }
}

function label(text, style = '') {
    return new St.Label({text: String(text), style, y_align: Clutter.ActorAlign.CENTER});
}

function dim(text) {
    return label(text, 'opacity: 150;');
}

function icon(name, tint = '', size = 14) {
    return new St.Icon({icon_name: ICONS[name] ?? name, icon_size: size, style: tint ? `color: ${tint};` : ''});
}

// A pill with a short text: the buttons of the card, as the chips of the Omarchy widget. `strong` fills it with its tint.
function chip(text, onClick, {tint = '', strong = false, enabled = true} = {}) {
    const edge = strong && tint ? tint : LINE;
    const fill = strong && tint ? `${tint}24` : WASH;
    const widget = new St.Button({
        label: String(text), can_focus: enabled, reactive: enabled,
        style: `border-radius: 99px; padding: 1px 10px; border: 1px solid ${edge}; background-color: ${fill};${enabled ? '' : ' opacity: 110;'}`,
    });
    if (enabled)
        widget.connect('clicked', onClick);
    return widget;
}

function button(text, onClick) {
    return chip(text, onClick);
}

// A box with a wash and a line round it: the blocks above the tabs.
function block() {
    return new St.BoxLayout({
        vertical: true, x_expand: true,
        style: `padding: 8px 10px; spacing: 6px; border-radius: 8px; border: 1px solid ${LINE}; background-color: ${WASH};`,
    });
}

function bar(parts) {
    const total = parts.reduce((sum, part) => sum + part.n, 0);
    const line = new St.BoxLayout({style: 'spacing: 2px;'});
    for (const part of parts) {
        if (part.n > 0 && total > 0) {
            const width = Math.max(3, Math.round((BAR - 2 * (parts.length - 1)) * part.n / total));
            line.add_child(new St.Widget({style: `width: ${width}px; height: 4px; border-radius: 2px; background-color: ${part.color};`}));
        }
    }
    return line;
}

// A row that can be clicked: its content on the left and what it offers on the right. A right click opens the row's menu under it, a
// button for each entry the model gives (open, copy, done, stage); `pick` runs the one that is chosen.
function row(left, onClick, extras = [], menu = [], pick = null) {
    const wrap = new St.BoxLayout({vertical: true, x_expand: true});
    const line = new St.BoxLayout({style_class: 'git-atlas-row', x_expand: true});
    const main = new St.Button({
        child: left, x_expand: true, x_align: Clutter.ActorAlign.START, can_focus: true, reactive: true,
        button_mask: St.ButtonMask.ONE | St.ButtonMask.THREE,
    });
    let entries = null;
    main.connect('clicked', (_button, which) => {
        if (which !== 3) {
            onClick();
            return;
        }
        if (!pick || menu.length === 0)
            return;
        if (!entries) {
            entries = new St.BoxLayout({vertical: true, x_expand: true, style: 'padding-left: 1.5em; spacing: 2px;'});
            for (const item of menu) {
                if (item.separator) {
                    entries.add_child(new St.Widget({style: 'height: 1px; background-color: rgba(128, 128, 128, 0.4); margin: 2px 0;'}));
                    continue;
                }
                entries.add_child(button(item.label, () => {
                    entries.visible = false;
                    pick(item);
                }));
            }
            wrap.add_child(entries);
            return;
        }
        entries.visible = !entries.visible;
    });
    line.add_child(main);
    for (const extra of extras)
        line.add_child(extra);
    wrap.add_child(line);
    return wrap;
}

function grow(widget) {
    widget.x_expand = true;
    return widget;
}

function cut(widget, mode = 3) {
    widget.clutter_text.ellipsize = mode;
    return widget;
}

// The lines of a commit of the graph, drawn as the other cards draw them: the lanes that pass or join, a dot for the commit, a ring for a merge.
function lanes(commit, columns) {
    const width = columns * LANE + 10;
    const height = 28;
    const area = new St.DrawingArea({width, height});
    area.connect('repaint', () => {
        const cr = area.get_context();
        try {
            const mid = height / 2;
            const x = column => 5 + Math.min(column, 5) * LANE + LANE / 2;
            const tone = color => LANES[Math.abs(color) % LANES.length];
            const node = x(commit.column);
            cr.setLineWidth(1.5);
            cr.setLineCap(1);
            for (const seg of commit.lanes) {
                const [r, g, b] = tone(seg.color);
                const from = x(seg.from);
                const to = x(seg.to);
                cr.setSourceRGBA(r, g, b, 1);
                cr.setDash(seg.dashed ? [3, 3] : [], 0);
                if (seg.kind === 0) {
                    cr.moveTo(from, 0);
                    cr.lineTo(from, height);
                } else if (seg.kind === 1) {
                    cr.moveTo(from, 0);
                    if (from === to)
                        cr.lineTo(from, mid);
                    else
                        cr.curveTo(from, mid, node, 0, node, mid);
                } else {
                    cr.moveTo(from, mid);
                    if (from === to)
                        cr.lineTo(from, height);
                    else
                        cr.curveTo(from, height, to, mid, to, height);
                }
                cr.stroke();
            }
            cr.setDash([], 0);
            const [r, g, b] = tone(commit.color);
            cr.setSourceRGBA(r, g, b, 1);
            cr.arc(node, mid, commit.merge ? 3.5 : 4, 0, 2 * Math.PI);
            if (commit.merge) {
                cr.setLineWidth(2);
                cr.stroke();
            } else {
                cr.fill();
            }
        } catch (error) {
            console.error(`git-atlas: could not draw the graph: ${error.message}`);
        } finally {
            cr.$dispose();
        }
    });
    return area;
}

const Indicator = GObject.registerClass(
class GitAtlasIndicator extends PanelMenu.Button {
    _init() {
        super._init(0.0, 'Git Atlas', false);
        this._feed = null;
        this._tab = 'Changes';
        this._repoPath = '';
        this._amend = false;
        this._options = false;
        this._clock = 0;

        const box = new St.BoxLayout({style_class: 'panel-status-menu-box'});
        this._icon = new St.Icon({icon_name: ICON, style_class: 'system-status-icon'});
        this._count = new St.Label({y_align: Clutter.ActorAlign.CENTER, style: 'font-weight: bold; padding-left: 4px;'});
        // The most urgent activity, while there is one: a rebase that stopped, checks running, a push. It is cut with an ellipsis.
        this._text = new St.Label({y_align: Clutter.ActorAlign.CENTER, visible: false});
        this._text.clutter_text.ellipsize = 3;
        box.add_child(this._icon);
        box.add_child(this._text);
        box.add_child(this._count);
        this.add_child(box);

        const item = new PopupMenu.PopupBaseMenuItem({reactive: false, can_focus: false});
        this._body = new St.BoxLayout({vertical: true, x_expand: true, style: 'min-width: 26em; spacing: 6px;'});
        item.add_child(this._body);
        this.menu.addMenuItem(item);
        this.menu.connect('open-state-changed', (_menu, open) => {
            if (open)
                this._render();
            else
                this._stopClock();
        });

        // A middle click starts the app.
        this.connect('button-press-event', (_actor, event) => {
            if (event.get_button() === 2) {
                run(Model.startArgs());
                return Clutter.EVENT_STOP;
            }
            return Clutter.EVENT_PROPAGATE;
        });
    }

    destroy() {
        this._stopClock();
        super.destroy();
    }

    setFeed(feed) {
        this._feed = feed;
        const live = Model.isLive(feed, Date.now());
        const view = Model.barState(feed, live);
        this._live = live;
        this._view = view;
        this.visible = view.mode !== 'hidden';
        // With an activity going on the text is the headline, as in the pill of the Omarchy bar, and the count waits for it to end.
        const pill = view.mode === 'pill';
        this._text.visible = pill;
        if (pill) {
            const tint = TINT[view.left?.tint] ?? '';
            this._text.text = view.text;
            this._text.style = `padding: 0 10px; margin-left: 6px; border: 1px solid ${tint || LINE}; border-radius: 99px; max-width: 18em;${tint ? ` color: ${tint};` : ''}`;
        }
        this._count.text = view.mode === 'away' || pill || view.count === 0 ? '' : String(view.count);
        this._icon.opacity = view.mode === 'away' ? 120 : 255;
        if (this.menu.isOpen)
            this._render();
    }

    _away() {
        return !this._live || !this._feed;
    }

    _repo() {
        return Model.pickRepo(this._feed, this._repoPath);
    }

    _go(argv) {
        run(argv);
        this.menu.close();
    }

    // An entry of a row's menu: one that brings the app to the front closes the menu of the bar, one that copies or marks leaves it.
    _pick(item) {
        if (item.show)
            this._go(item.argv);
        else
            run(item.argv);
    }

    _stopClock() {
        if (this._clock) {
            GLib.source_remove(this._clock);
            this._clock = 0;
        }
    }

    // The time a push, a fetch or a pull has run counts up on its own, while the menu is open, without drawing the card again.
    _startClock(started, text) {
        this._clock = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 1, () => {
            text.text = Model.elapsedText(started, Date.now());
            return GLib.SOURCE_CONTINUE;
        });
    }

    _render() {
        this._stopClock();
        this._body.destroy_all_children();
        const feed = this._feed;
        const repo = this._repo();
        if (this._away()) {
            this._body.add_child(label(Model.tr('Git Atlas is not running'), 'opacity: 150;'));
            this._body.add_child(chip(Model.tr('Start Git Atlas'), () => this._go(Model.startArgs()), {tint: ACCENT, strong: true}));
            return;
        }

        const operation = Model.operationView(feed, repo);
        const pills = feed.activities.filter(item => !(item.kind === 'operation' && operation && repo && item.repoPath === repo.path));
        const lead = Model.leadView(pills);

        this._head(feed, repo);
        const status = dim(Model.statusLine(this._tab, feed, repo, Date.now()));
        this._body.add_child(status);

        if (pills.length > 0) {
            const flow = new St.BoxLayout({vertical: true, style: 'spacing: 4px;'});
            for (const activity of pills)
                flow.add_child(this._pill(activity));
            this._body.add_child(flow);
        }
        if (operation)
            this._body.add_child(this._operation(operation));
        if (lead)
            this._body.add_child(this._lead(lead));

        this._body.add_child(this._tabs(feed, repo));

        const scroll = new St.ScrollView({style: `max-height: ${operation || lead ? 15 : 22}em;`, overlay_scrollbars: true});
        const list = new St.BoxLayout({vertical: true, x_expand: true});
        scroll.set_child(list);
        this._body.add_child(scroll);
        if (this._tab === 'Graph')
            this._graph(list, repo);
        else if (this._tab === 'Changes')
            this._changes(list, repo);
        else if (this._tab === 'Pulls')
            this._pulls(list, feed);
        else
            this._inbox(list, feed);
        if (this._tab === 'Changes' && repo)
            this._commitBox(repo);
    }

    // The repository as a chip that shows the next one when pressed, and the menu of the options.
    _head(feed, repo) {
        const head = new St.BoxLayout({x_expand: true, style: 'spacing: 8px;'});
        const name = repo ? repo.name + (repo.branch ? ` \u00b7 ${repo.branch}` : '') : 'Git Atlas';
        head.add_child(chip(name, () => {
            if (feed.repos.length < 2)
                return;
            const at = Math.max(0, feed.repos.findIndex(candidate => repo && candidate.path === repo.path));
            this._repoPath = feed.repos[(at + 1) % feed.repos.length].path;
            this._render();
        }, {tint: ACCENT}));
        head.add_child(grow(new St.Widget()));
        head.add_child(chip('\u22ef', () => {
            this._options = !this._options;
            this._render();
        }, {strong: this._options, tint: ACCENT}));
        this._body.add_child(head);
        if (!this._options)
            return;
        const options = new St.BoxLayout({vertical: true, x_expand: true, style: 'padding-left: 1.5em; spacing: 2px;'});
        const entries = [
            [Model.tr('Settings'), () => this._go(Model.plainArgs('open-settings'))],
            [Model.tr('Open Repository\u2026'), () => this._go(Model.plainArgs('open-repository'))],
            [Model.tr('Open Git Atlas'), () => this._go(Model.startArgs())],
            [Model.tr('Quit Git Atlas'), () => this._go(Model.plainArgs('quit'))],
        ];
        for (const [text, onClick] of entries)
            options.add_child(button(text, onClick));
        this._body.add_child(options);
    }

    // An activity as a capsule: its icon, its count and its words, in its tint. Pressing it opens what it is about in the app.
    _pill(activity) {
        const tint = TINT[activity.tint] || ACCENT;
        const content = new St.BoxLayout({style: 'spacing: 6px;'});
        content.add_child(icon(activity.icon, tint));
        if (activity.count)
            content.add_child(label(activity.count, `font-weight: bold; color: ${tint};`));
        content.add_child(cut(grow(label(activity.title + (activity.subtitle ? ` \u00b7 ${activity.subtitle}` : '')))));
        const widget = new St.Button({
            child: content, x_expand: true, can_focus: true, reactive: true, x_align: Clutter.ActorAlign.START,
            style: `padding: 3px 10px; border-radius: 8px; border: 1px solid ${activity.tint === 'alert' ? `${tint}80` : LINE}; background-color: ${WASH};`,
        });
        widget.connect('clicked', () => this._go(Model.activityArgs(activity)));
        return widget;
    }

    // What git is stopped in: the steps, the commit it stopped at, the files in conflict, and Continue and Abort.
    _operation(view) {
        const tint = view.stuck ? TINT.alert : AMBER;
        const box = block();
        const title = new St.BoxLayout({style: 'spacing: 6px;'});
        title.add_child(icon('operation', tint));
        title.add_child(label(view.title, `font-weight: bold; color: ${tint};`));
        box.add_child(title);

        const color = {done: TINT.success, now: AMBER, stuck: TINT.alert, todo: LINE};
        if (view.segments.length > 0) {
            const steps = new St.BoxLayout({x_expand: true, style: 'spacing: 3px;'});
            for (const state of view.segments)
                steps.add_child(new St.Widget({x_expand: true, style: `height: 4px; border-radius: 2px; background-color: ${color[state]};`}));
            box.add_child(steps);
        } else if (view.total > 1) {
            const fill = Math.round(BAR * view.fraction);
            const line = new St.BoxLayout({style: 'spacing: 0px;'});
            if (fill > 0)
                line.add_child(new St.Widget({style: `width: ${fill}px; height: 4px; border-radius: 2px; background-color: ${TINT.success};`}));
            line.add_child(new St.Widget({style: `width: ${BAR - fill}px; height: 4px; border-radius: 2px; background-color: ${LINE};`}));
            box.add_child(line);
        }
        if (view.stoppedHash !== '') {
            const stopped = new St.BoxLayout({style: 'spacing: 6px;'});
            stopped.add_child(dim(Model.tr('Stopped at')));
            stopped.add_child(label(view.stoppedHash, 'font-family: monospace;'));
            stopped.add_child(cut(dim(view.stoppedSubject)));
            box.add_child(stopped);
        }
        const detail = dim(view.detail);
        detail.clutter_text.line_wrap = true;
        box.add_child(detail);
        for (const file of view.files) {
            const line = new St.BoxLayout({style: 'spacing: 8px;'});
            line.add_child(label('U', `font-weight: bold; color: ${TINT.alert}; background-color: ${TINT.alert}28; border-radius: 4px; padding: 0 5px;`));
            line.add_child(label(file.name, 'font-weight: bold;'));
            line.add_child(cut(dim(file.dir), 2));
            box.add_child(line);
        }
        if (view.more > 0)
            box.add_child(dim(Model.tr('and {count} more', {count: view.more})));
        const actions = new St.BoxLayout({x_expand: true, style: 'spacing: 8px;'});
        actions.add_child(grow(new St.Widget()));
        actions.add_child(chip(Model.tr('Continue'), () => run(Model.continueArgs(view.repoPath)),
            {tint: TINT.success, strong: true, enabled: view.canContinue}));
        actions.add_child(chip(Model.tr('Abort {kind}', {kind: view.kind}), () => this._go(Model.abortArgs(view.repoPath)),
            {tint: TINT.alert, strong: true}));
        box.add_child(actions);
        return box;
    }

    // The most urgent activity, in detail: what it is, the checks by outcome, and how long a push, a fetch or a pull has run.
    _lead(view) {
        const tint = TINT[view.tint] || ACCENT;
        const box = block();
        const title = new St.BoxLayout({style: 'spacing: 6px;'});
        title.add_child(icon(view.icon, tint));
        title.add_child(label(view.title, `font-weight: bold; color: ${tint};`));
        if (view.startedAt > 0) {
            const elapsed = label(Model.elapsedText(view.startedAt, Date.now()), 'opacity: 120;');
            title.add_child(elapsed);
            this._startClock(view.startedAt, elapsed);
        }
        box.add_child(title);
        view.lines.forEach((line, index) => box.add_child(cut(index === 0 ? label(line) : dim(line))));
        if (view.bar.length > 0)
            box.add_child(bar(view.bar.map(part => ({n: part.n, color: TINT[part.tint] || ACCENT}))));
        if (view.words !== '')
            box.add_child(label(view.words, 'opacity: 120; font-size: 0.85em;'));
        const widget = new St.Button({child: box, x_expand: true, can_focus: view.args !== null, reactive: view.args !== null});
        if (view.args)
            widget.connect('clicked', () => this._go(view.args));
        return widget;
    }

    // The four tabs as rounded buttons: the one on show lifted and bold, with the number that wants you after the name.
    _tabs(feed, repo) {
        const tabs = new St.BoxLayout({style: 'spacing: 4px;'});
        for (const name of Model.TABS) {
            const badge = Model.badge(feed, name, repo);
            const on = name === this._tab;
            const tab = new St.Button({
                label: Model.tabLabel(name) + (badge > 0 ? ` (${badge})` : ''), can_focus: true, reactive: true,
                style: `padding: 3px 11px; border-radius: 6px; border: 1px solid ${on ? LINE : 'transparent'}; background-color: ${on ? WASH : 'transparent'};${on ? ' font-weight: bold;' : ''}`,
            });
            tab.connect('clicked', () => {
                this._tab = name;
                this._render();
            });
            tabs.add_child(tab);
        }
        return tabs;
    }

    _empty(list, text) {
        list.add_child(label(text, 'opacity: 150; padding: 24px 0; text-align: center;'));
    }

    _graph(list, repo) {
        if (!repo) {
            this._empty(list, Model.tr('No repository is open in Git Atlas'));
            return;
        }
        if (repo.commits.length === 0) {
            this._empty(list, Model.tr('No commits yet'));
            return;
        }
        let most = 0;
        for (const commit of repo.commits) {
            most = Math.max(most, commit.column);
            for (const seg of commit.lanes)
                most = Math.max(most, seg.from, seg.to);
        }
        const columns = Math.min(most, 5) + 1;
        const now = Date.now();
        for (const commit of repo.commits) {
            const content = new St.BoxLayout({x_expand: true, style: 'spacing: 6px;'});
            content.add_child(lanes(commit, columns));
            if (commit.refs.length > 0)
                content.add_child(cut(label(commit.refs[0], `padding: 0 8px; border-radius: 99px; border: 1px solid ${LINE}; background-color: ${WASH}; max-width: 12em;`), 1));
            if (commit.refs.length > 1)
                content.add_child(label(`+${commit.refs.length - 1}`, `padding: 0 8px; border-radius: 99px; border: 1px solid ${LINE}; opacity: 150;`));
            content.add_child(cut(grow(label(commit.subject))));
            const when = commit.time > 0 ? ` \u00b7 ${Model.ago(Math.max(0, (now - commit.time * 1000) / 1000))}` : '';
            content.add_child(dim(commit.author + when));
            list.add_child(row(content, () => this._go(Model.noticeArgs('graph', repo.path)), [],
                Model.commitMenu(commit, repo), item => this._pick(item)));
        }
    }

    _changes(list, repo) {
        if (!repo) {
            this._empty(list, Model.tr('No repository is open in Git Atlas'));
            return;
        }
        const groups = Model.groupedFiles(repo);
        if (groups.length === 0)
            this._empty(list, Model.tr('Nothing changed'));
        for (const group of groups) {
            const head = new St.BoxLayout({x_expand: true, style: 'spacing: 8px; padding-top: 4px;'});
            head.add_child(label(group.label.toUpperCase(), 'font-weight: bold; opacity: 150; letter-spacing: 1px; font-size: 0.85em;'));
            head.add_child(label(String(group.rows.length), 'opacity: 110; font-size: 0.85em;'));
            head.add_child(grow(new St.Widget()));
            if (group.key !== 'conflicted') {
                const staged = group.key === 'staged';
                head.add_child(chip(staged ? Model.tr('Unstage all') : Model.tr('Stage all'), () => run(Model.stageArgs(repo.path, '', !staged))));
            }
            list.add_child(head);
            for (const file of group.rows) {
                const content = new St.BoxLayout({x_expand: true, style: 'spacing: 8px;'});
                const colour = file.group === 'conflicted' || file.status === 'D' ? TINT.alert
                    : file.status === 'A' || file.status === '?' ? TINT.success : AMBER;
                content.add_child(label(file.status, `font-weight: bold; color: ${colour}; min-width: 1em;`));
                content.add_child(cut(grow(label(file.path)), 2));
                if (file.additions > 0)
                    content.add_child(label(`+${file.additions}`, `color: ${TINT.success}; font-size: 0.85em;`));
                if (file.deletions > 0)
                    content.add_child(label(`\u2212${file.deletions}`, `color: ${TINT.alert}; font-size: 0.85em;`));
                const staged = file.group === 'staged';
                list.add_child(row(content, () => this._go(Model.noticeArgs('changes', repo.path)),
                    [chip(staged ? Model.tr('Unstage') : Model.tr('Stage'), () => run(Model.stageArgs(repo.path, file.path, !staged)))],
                    Model.fileMenu(file, repo), item => this._pick(item)));
            }
        }
        if (repo.failure) {
            const failure = label(repo.failure);
            failure.style = `color: ${TINT.alert};`;
            list.add_child(failure);
        }
    }

    // The message, the Commit button that is Amend while amending, and the chip that turns amending on with the commit it would change.
    _commitBox(repo) {
        const entry = new St.Entry({hint_text: Model.tr('Commit message'), can_focus: true, x_expand: true});
        const hash = repo.headHash ? repo.headHash.slice(0, 7) : '';
        const reason = label('', 'font-size: 0.85em;');
        cut(reason);
        const refresh = () => {
            entry.hint_text = this._amend ? Model.tr('Keep the message, or write a new one') : Model.tr('Commit message');
            const why = Model.commitReason(repo, entry.get_text(), this._amend);
            const note = repo.failure || (entry.get_text().trim() === '' && !this._amend ? '' : why);
            reason.text = note;
            reason.style = `font-size: 0.85em; ${repo.failure ? `color: ${TINT.alert};` : 'opacity: 150;'}`;
        };
        const send = () => {
            const why = Model.commitReason(repo, entry.get_text(), this._amend);
            if (why !== '') {
                Main.notify('Git Atlas', why);
                return;
            }
            run(Model.commitArgs(repo.path, entry.get_text(), this._amend));
            entry.set_text('');
            this._amend = false;
            this._render();
        };
        entry.clutter_text.connect('activate', send);
        entry.clutter_text.connect('text-changed', refresh);
        const box = new St.BoxLayout({style: 'spacing: 6px;'});
        box.add_child(entry);
        box.add_child(chip(this._amend ? Model.tr('Amend') : Model.tr('Commit'), send, {tint: ACCENT, strong: true}));
        this._body.add_child(box);
        const second = new St.BoxLayout({x_expand: true, style: 'spacing: 10px;'});
        second.add_child(chip(hash ? Model.tr('Amend {hash}', {hash}) : Model.tr('Amend'), () => {
            this._amend = !this._amend;
            this._render();
        }, {tint: ACCENT, strong: this._amend}));
        second.add_child(grow(reason));
        this._body.add_child(second);
        refresh();
    }

    _pulls(list, feed) {
        if (feed.pulls.length === 0)
            this._empty(list, feed.signedIn ? Model.tr('No pull requests need you') : Model.tr('Sign in to GitHub in Git Atlas'));
        for (const pull of feed.pulls) {
            const content = new St.BoxLayout({x_expand: true, style: 'spacing: 8px;'});
            const state = Model.checksIcon(pull.checks);
            const tint = state === 'failed' ? TINT.alert : state === 'passed' ? TINT.success : pull.checks === 'pending' ? AMBER : '';
            content.add_child(icon(state, tint, 13));
            content.add_child(label(`#${pull.number}`));
            content.add_child(cut(grow(label(pull.title))));
            content.add_child(dim(pull.repo.split('/').pop() + (pull.author ? ` \u00b7 ${pull.author}` : '')));
            list.add_child(row(content, () => {
                if (pull.url.startsWith('https://'))
                    this._go(Model.noticeArgs('pull', pull.url));
            }, [], Model.pullMenu(pull), item => this._pick(item)));
        }
    }

    _inbox(list, feed) {
        if (feed.threads.length === 0)
            this._empty(list, feed.signedIn ? Model.tr('Nothing unread') : Model.tr('Sign in to GitHub in Git Atlas'));
        for (const thread of feed.threads) {
            const content = new St.BoxLayout({x_expand: true, style: 'spacing: 8px;'});
            content.add_child(new St.Widget({
                y_align: Clutter.ActorAlign.CENTER,
                style: `width: 7px; height: 7px; border-radius: 4px; background-color: ${thread.unread ? ACCENT : 'transparent'};`,
            }));
            const text = new St.BoxLayout({vertical: true, x_expand: true});
            const title = cut(label(thread.title, thread.unread ? 'font-weight: bold;' : ''));
            text.add_child(title);
            text.add_child(cut(dim(`${thread.repo} \u00b7 ${thread.reason.replace(/_/g, ' ')}`)));
            content.add_child(text);
            list.add_child(row(content, () => {
                if (thread.url.startsWith('https://'))
                    this._go(Model.noticeArgs('web', thread.url));
            }, [
                chip(Model.tr('Done'), () => run(Model.threadArgs(thread.id, false))),
                chip(Model.tr('Mute'), () => run(Model.threadArgs(thread.id, true))),
            ], Model.threadMenu(thread), item => this._pick(item)));
        }
    }
});

export default class GitAtlasExtension extends Extension {
    enable() {
        // The words come from the catalogs of the extension (locale/), by the English text itself.
        Model.setTranslator(_, ngettext);
        this._indicator = new Indicator();
        Main.panel.addToStatusArea(this.uuid, this._indicator);
        this._file = Gio.File.new_for_path(feedPath());
        // The folder may not exist before the app has run once: the poll below picks the file up then.
        this._monitor = this._file.monitor_file(Gio.FileMonitorFlags.NONE, null);
        this._monitor.connect('changed', () => this._read());
        this._poll = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, POLL_SECONDS, () => {
            this._read();
            return GLib.SOURCE_CONTINUE;
        });
        this._read();
    }

    // The same bounded read as the other two widgets, in a process of its own: a regular file only, at most the limit of the model, ended
    // after two seconds. A change that comes while it runs is read after it.
    _read() {
        if (this._reading) {
            this._again = true;
            return;
        }
        this._reading = true;
        let reader = null;
        try {
            reader = Gio.Subprocess.new(Model.feedReadCommand(feedPath()), Gio.SubprocessFlags.STDOUT_PIPE | Gio.SubprocessFlags.STDERR_SILENCE);
        } catch (_error) {
            this._reading = false;
            this._indicator?.setFeed(null);
            return;
        }
        reader.communicate_utf8_async(null, null, (process, result) => {
            let feed = null;
            try {
                const [, stdout] = process.communicate_utf8_finish(result);
                feed = Model.readFeedText(stdout);
            } catch (_error) {
                feed = null;
            }
            this._reading = false;
            if (!this._indicator)
                return;
            this._indicator.setFeed(feed);
            if (this._again) {
                this._again = false;
                this._read();
            }
        });
    }

    disable() {
        if (this._poll) {
            GLib.source_remove(this._poll);
            this._poll = null;
        }
        this._monitor?.cancel();
        this._monitor = null;
        this._indicator?.destroy();
        this._indicator = null;
        this._file = null;
        Model.setTranslator();
    }
}
