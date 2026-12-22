import dialogs from '../../../templates/dialogs.html'
import index from '../../../templates/index.html'
import prPage from '../../../templates/pr-page.html'
import prs from '../../../templates/prs.html'
import search from '../../../templates/search.html'
import settings from '../../../templates/settings.html'
import rebasePage from '../../../templates/rebase-page.html'
import rebase from '../../../templates/rebase.html'
import sprite from '../../../templates/sprite.html'
import toolbar from '../../../templates/toolbar.html'
import tree from '../../../templates/tree.html'

// index.html holds the page and the shared templates; each partial holds the templates of one feature.
// A function replacer keeps `$` in the markup from being read as a replacement pattern.
export const pageTemplate = index.replace('{{sprite}}', () => sprite).replace('{{partials}}', () => [toolbar, search, dialogs, settings, tree, prs, prPage].join('\n'))

// The rebase editor is a page of its own: the shared dialogs and icons, plus its own templates.
export const rebasePageTemplate = rebasePage.replace('{{sprite}}', () => sprite).replace('{{partials}}', () => [dialogs, rebase].join('\n'))
