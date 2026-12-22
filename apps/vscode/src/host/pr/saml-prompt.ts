import * as vscode from 'vscode'
import type { PullRequests } from './pull-requests.ts'

const SIGN_IN_AGAIN = 'Sign In Again'
const SHOW_OUTPUT = 'Show Output'

// Offers the way out once per blocked period; the message on the page alone has no button.
export function promptOnSamlBlock(pull: PullRequests): vscode.Disposable {
  let prompted = false

  const check = (): void => {
    if (pull.store.notice?.code !== 'saml') {
      prompted = false
      return
    }
    if (prompted) return
    prompted = true
    void vscode.window
      .showWarningMessage('Git Atlas: GitHub refused the sign-in token because of SAML single sign-on.', SIGN_IN_AGAIN, SHOW_OUTPUT)
      .then((choice) => {
        if (choice === SIGN_IN_AGAIN) void vscode.commands.executeCommand('gitAtlas.signInAgain')
        else if (choice === SHOW_OUTPUT) void vscode.commands.executeCommand('gitAtlas.showOutput')
      })
  }

  check()
  return pull.onDidChange(check)
}
