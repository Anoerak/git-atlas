// Stand-ins for the modules GNOME Shell gives an extension (`gi://...` and `resource:///org/gnome/shell/...`), so that node can run the
// extension's own code: the widgets are plain objects that keep their children, their signals and the properties they were made with.
// They are not GNOME: what the real St, Clutter and PanelMenu do with these calls is not tested here.

const sources = {
  'gi://Clutter': `export default {ActorAlign: {START: 'start', CENTER: 'center'}, EVENT_STOP: true, EVENT_PROPAGATE: false}`,
  'gi://GObject': `export default {registerClass: (cls) => cls}`,
  'gi://GLib': `export default {
    get_user_state_dir: () => '/state', build_filenamev: (parts) => parts.join('/'), PRIORITY_DEFAULT: 0, SOURCE_CONTINUE: true,
    timeout_add_seconds: () => 1, source_remove: () => {},
  }`,
  'gi://Gio': `
    export const ran = [];
    // A process that has run answers a read with the text of the feed at once, or, when the harness holds the reads back, when it lets them go.
    const held = [];
    export const reads = {held, started: 0, fail: false, release() { for (const done of held.splice(0)) done(); }};
    export const monitor = {handlers: []};
    export default {
      FileMonitorFlags: {NONE: 0}, SubprocessFlags: {NONE: 0, STDOUT_PIPE: 1, STDERR_SILENCE: 2},
      Subprocess: {new(argv, flags) {
        if (reads.fail && flags) throw new Error('no such program');
        ran.push(argv);
        return {
          communicate_utf8_async(_input, _cancel, done) {
            reads.started += 1;
            const finish = () => done(this, {});
            if (globalThis.HOLD_READS) held.push(finish); else finish();
          },
          communicate_utf8_finish: () => [true, globalThis.FEED_TEXT, ''],
        };
      }},
      File: {new_for_path: () => ({
        monitor_file: () => ({connect(_name, handler) { monitor.handlers.push(handler); }, cancel() {}}),
      })},
    }`,
  'gi://St': `
    class Actor {
      constructor(props = {}) {
        Object.assign(this, {children: [], handlers: {}, visible: true, style: '', parent: null}, props);
        this.clutter_text = {ellipsize: 0, line_wrap: false, connect() {}};
        // A button made with a child holds it, as the real one does.
        if (props.child) this.add_child(props.child);
      }
      connect(name, fn) { (this.handlers[name] ??= []).push(fn); }
      emit(name, ...args) { for (const fn of this.handlers[name] ?? []) fn(this, ...args); }
      add_child(child) { child.parent = this; this.children.push(child); }
      set_child(child) { this.add_child(child); }
      destroy_all_children() { this.children = []; }
      destroy() { this.children = []; }
      set_text(text) { this.text = text; }
      get_text() { return this.text ?? ''; }
    }
    export default {
      Widget: Actor, BoxLayout: Actor, Label: Actor, Icon: Actor, Entry: Actor, ScrollView: Actor, Button: Actor, DrawingArea: Actor,
      ButtonMask: {ONE: 1, TWO: 2, THREE: 4},
    }`,
  'resource:///org/gnome/shell/extensions/extension.js': `export class Extension { uuid = 'git-atlas@gitatlas.dev' }
export const gettext = (text) => text;
export const ngettext = (one, many, n) => (n === 1 ? one : many);`,
  'resource:///org/gnome/shell/ui/main.js': `
    export const notices = [];
    export const panel = {addToStatusArea(_id, actor) { globalThis.INDICATOR = actor; }};
    export const notify = (...args) => { notices.push(args); };`,
  'resource:///org/gnome/shell/ui/panelMenu.js': `
    export class Button {
      constructor(...args) { this._init(...args); }
      _init() {
        this.children = []; this.handlers = {}; this.visible = true; this.closed = 0;
        const self = this;
        this.menu = {
          isOpen: false, items: [], handlers: {},
          addMenuItem(item) { this.items.push(item); },
          connect(name, fn) { (this.handlers[name] ??= []).push(fn); },
          open() { this.isOpen = true; for (const fn of this.handlers['open-state-changed'] ?? []) fn(this, true); },
          close() { this.isOpen = false; self.closed += 1; },
        };
      }
      connect(name, fn) { (this.handlers[name] ??= []).push(fn); }
      add_child(child) { this.children.push(child); }
      destroy() {}
    }`,
  'resource:///org/gnome/shell/ui/popupMenu.js': `
    export class PopupBaseMenuItem {
      constructor() { this.children = []; }
      add_child(child) { this.children.push(child); }
    }`,
};

export function resolve(specifier, context, next) {
  if (specifier in sources) return {url: `stub:${specifier}`, shortCircuit: true};
  return next(specifier, context);
}

export function load(url, context, next) {
  if (url.startsWith('stub:')) return {format: 'module', source: sources[url.slice(5)], shortCircuit: true};
  return next(url, context);
}
