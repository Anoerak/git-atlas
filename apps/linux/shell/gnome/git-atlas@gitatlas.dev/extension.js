// Git Atlas in the GNOME Shell top bar: its icon with the number of things that need you, and a menu with the repository, the pull requests
// and the inbox. It reads the feed the app writes and asks the app to act through `gapplication`, one argument list at a time and never
// through a shell. It keeps no token and talks to no server.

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

function label(text, styleClass = '') {
    return new St.Label({text: String(text), style_class: styleClass, y_align: Clutter.ActorAlign.CENTER});
}

function button(text, onClick) {
    const widget = new St.Button({label: String(text), style_class: 'button', can_focus: true, reactive: true});
    widget.connect('clicked', onClick);
    return widget;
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

const Indicator = GObject.registerClass(
class GitAtlasIndicator extends PanelMenu.Button {
    _init() {
        super._init(0.0, 'Git Atlas', false);
        this._feed = null;
        this._tab = 'Changes';
        this._repoPath = '';
        this._amend = false;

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
            this._text.style = `padding-left: 6px; max-width: 18em;${tint ? ` color: ${tint};` : ''}`;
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

    _render() {
        this._body.destroy_all_children();
        const feed = this._feed;
        const repo = this._repo();
        if (this._away()) {
            this._body.add_child(label(Model.tr('Git Atlas is not running'), 'popup-subtitle-menu-item'));
            this._body.add_child(button(Model.tr('Start Git Atlas'), () => this._go(Model.startArgs())));
            return;
        }

        const head = new St.BoxLayout({x_expand: true});
        const title = label(repo ? repo.name + (repo.branch ? ` \u00b7 ${repo.branch}` : '') : 'Git Atlas');
        title.style = 'font-weight: bold;';
        title.x_expand = true;
        head.add_child(title);
        if (feed.repos.length > 1) {
            head.add_child(button(Model.tr('Next repository'), () => {
                const at = Math.max(0, feed.repos.findIndex(candidate => repo && candidate.path === repo.path));
                this._repoPath = feed.repos[(at + 1) % feed.repos.length].path;
                this._render();
            }));
        }
        head.add_child(button(Model.tr('Settings'), () => this._go(Model.plainArgs('open-settings'))));
        this._body.add_child(head);

        const status = label(Model.statusLine(this._tab, feed, repo, Date.now()));
        status.style = 'opacity: 0.7;';
        this._body.add_child(status);

        for (const activity of feed.activities) {
            const text = (activity.count ? `${activity.count}  ` : '') + activity.title + (activity.subtitle ? ` \u00b7 ${activity.subtitle}` : '');
            this._body.add_child(button(text, () => this._go(Model.activityArgs(activity))));
        }

        const tabs = new St.BoxLayout({style: 'spacing: 6px;'});
        for (const name of Model.TABS) {
            const badge = Model.badge(feed, name, repo);
            const tab = button(Model.tabLabel(name) + (badge > 0 ? ` (${badge})` : ''), () => {
                this._tab = name;
                this._render();
            });
            if (name === this._tab)
                tab.style = 'font-weight: bold;';
            tabs.add_child(tab);
        }
        this._body.add_child(tabs);

        const scroll = new St.ScrollView({style: 'max-height: 22em;', overlay_scrollbars: true});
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

    _graph(list, repo) {
        if (!repo)
            return;
        for (const commit of repo.commits) {
            const text = (commit.refs.length ? `[${commit.refs[0]}${commit.refs.length > 1 ? ` +${commit.refs.length - 1}` : ''}] ` : '') +
                commit.subject + `  \u00b7  ${commit.author}`;
            const content = label(text);
            content.clutter_text.ellipsize = 3;
            list.add_child(row(content, () => this._go(Model.noticeArgs('graph', repo.path)), [],
                Model.commitMenu(commit, repo), item => this._pick(item)));
        }
    }

    _changes(list, repo) {
        if (!repo)
            return;
        for (const group of Model.groupedFiles(repo)) {
            const head = new St.BoxLayout({x_expand: true});
            const text = label(`${group.label}  ${group.rows.length}`);
            text.style = 'font-weight: bold;';
            text.x_expand = true;
            head.add_child(text);
            if (group.key !== 'conflicted') {
                const staged = group.key === 'staged';
                head.add_child(button(staged ? Model.tr('Unstage all') : Model.tr('Stage all'), () => run(Model.stageArgs(repo.path, '', !staged))));
            }
            list.add_child(head);
            for (const file of group.rows) {
                const content = label(`${file.status}  ${file.path}`);
                content.clutter_text.ellipsize = 2;
                const staged = file.group === 'staged';
                list.add_child(row(content, () => this._go(Model.noticeArgs('changes', repo.path)),
                    [button(staged ? Model.tr('Unstage') : Model.tr('Stage'), () => run(Model.stageArgs(repo.path, file.path, !staged)))],
                    Model.fileMenu(file, repo), item => this._pick(item)));
            }
        }
        if (repo.failure) {
            const failure = label(repo.failure);
            failure.style = 'color: #f66;';
            list.add_child(failure);
        }
    }

    _commitBox(repo) {
        const entry = new St.Entry({hint_text: Model.tr('Commit message'), can_focus: true, x_expand: true});
        const amend = button(this._amend ? Model.tr('Amend: on') : Model.tr('Amend'), () => {
            this._amend = !this._amend;
            amend.label = this._amend ? Model.tr('Amend: on') : Model.tr('Amend');
        });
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
        const box = new St.BoxLayout({style: 'spacing: 6px;'});
        box.add_child(entry);
        box.add_child(amend);
        box.add_child(button(Model.tr('Commit'), send));
        this._body.add_child(box);
    }

    _pulls(list, feed) {
        for (const pull of feed.pulls) {
            const content = label(`#${pull.number}  ${pull.title}  \u00b7  ${pull.repo.split('/').pop()}`);
            content.clutter_text.ellipsize = 3;
            list.add_child(row(content, () => {
                if (pull.url.startsWith('https://'))
                    this._go(Model.noticeArgs('pull', pull.url));
            }, [], Model.pullMenu(pull), item => this._pick(item)));
        }
    }

    _inbox(list, feed) {
        for (const thread of feed.threads) {
            const content = new St.BoxLayout({vertical: true});
            const title = label(thread.title);
            if (thread.unread)
                title.style = 'font-weight: bold;';
            title.clutter_text.ellipsize = 3;
            const sub = label(`${thread.repo} \u00b7 ${thread.reason.replace(/_/g, ' ')}`);
            sub.style = 'opacity: 0.7;';
            content.add_child(title);
            content.add_child(sub);
            list.add_child(row(content, () => {
                if (thread.url.startsWith('https://'))
                    this._go(Model.noticeArgs('web', thread.url));
            }, [
                button(Model.tr('Done'), () => run(Model.threadArgs(thread.id, false))),
                button(Model.tr('Mute'), () => run(Model.threadArgs(thread.id, true))),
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

    _read() {
        this._file.load_contents_async(null, (file, result) => {
            let feed = null;
            try {
                const [, contents] = file.load_contents_finish(result);
                feed = Model.parseFeed(new TextDecoder().decode(contents));
            } catch (_error) {
                feed = null;
            }
            this._indicator?.setFeed(feed);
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
