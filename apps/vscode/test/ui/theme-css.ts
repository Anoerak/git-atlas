import { THEMES } from '../../design/mockup/theme.mjs'

// The mock-up's Dark Modern and Light Modern values, under the names VS Code gives them to webviews.
export function themeCss(scheme: 'dark' | 'light'): string {
  const t = THEMES[scheme]
  const variables = {
    'font-family': '-apple-system, BlinkMacSystemFont, "Segoe UI", system-ui, sans-serif',
    'font-size': '13px',
    'editor-font-family': 'Menlo, Monaco, "Courier New", monospace',
    foreground: t.fg,
    descriptionForeground: t.mut,
    'editor-background': t.bg,
    'sideBar-background': t.side,
    'panel-border': t.bd,
    'widget-border': t.bd,
    'widget-shadow': t.shadow,
    focusBorder: t.acc,
    'textLink-foreground': t.acc,
    'textLink-activeForeground': t.acc,
    'button-background': t.btn,
    'button-foreground': '#ffffff',
    'button-hoverBackground': t.btnh,
    'list-hoverBackground': t.hov,
    'list-activeSelectionBackground': t.sel,
    'input-background': t.inp,
    'input-border': t.ibd,
    'menu-background': t.menu,
    'menu-border': t.menubd,
    'menu-selectionBackground': t.menuhov,
    'menu-selectionForeground': '#ffffff',
    'gitDecoration-addedResourceForeground': t.add,
    'gitDecoration-deletedResourceForeground': t.del,
    'gitDecoration-modifiedResourceForeground': t.mod,
    'gitDecoration-renamedResourceForeground': t.unt,
    'gitDecoration-untrackedResourceForeground': t.unt,
    'gitDecoration-conflictingResourceForeground': t.del,
    'editor-findMatchBackground': 'rgba(234, 92, 0, 0.33)',
    'editor-findMatchHighlightBackground': 'rgba(234, 92, 0, 0.2)',
  }
  const body = Object.entries(variables).map(([name, value]) => `--vscode-${name}: ${value};`).join('\n  ')
  return `:root {\n  ${body}\n}\nbody { margin: 0; padding: 0; overflow: hidden; background: var(--vscode-sideBar-background); }\n`
}
