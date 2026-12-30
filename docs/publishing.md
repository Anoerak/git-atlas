# Publishing

Where each app is published, what the workflows do by themselves, and what only the maintainer can provide. Change this page when a
channel changes.

| Channel | App | State | What it needs |
| --- | --- | --- | --- |
| GitHub Releases | all | Wired: the Release workflow makes the release, the `.vsix`, the Linux RPM (x86_64 and aarch64) and Arch package (x86_64), and the rolling `-edge` pre-releases | nothing |
| AUR | Linux | The recipe is in [`apps/linux/packaging/aur`](../apps/linux/packaging/aur), not published | an account on the AUR with an SSH key, and a release the recipe can build, which is the next one (see the [packaging notes](../apps/linux/packaging/README.md#aur)) |
| Visual Studio Marketplace | VS Code | Wired, and off until the secret exists: [`publish-vscode.yml`](../.github/workflows/publish-vscode.yml) | a publisher id in `apps/vscode/package.json`, and the secret `VSCE_PAT` |
| Open VSX | VS Code | Not wired | `ovsx` as a pinned dev dependency of the extension, a namespace, and the secret `OVSX_PAT` |
| Homebrew | macOS, Linux | Not wired | see below |
| Flatpak | Linux | Not wired, and decided against | see below |
| Zed | Zed | Not wired | later |

## Visual Studio Marketplace

The workflow runs after every Release run on `main`. When that run published a stable `vscode-v*` release, it downloads the `.vsix`
attached to the release and publishes those bytes, so what was tested is what ships. Without the secret it does nothing and says so in
the run. A failed publish is tried again from Actions, "Publish the extension", Run workflow, with the tag of the release; publishing
a version that is already there succeeds without doing anything.

Only stable releases go to the Marketplace. It takes each version once, and the rc and beta of a version carry the same number as the
stable release, so a pre-release could not be published twice.

To set it up, once:

1. Make a publisher at <https://marketplace.visualstudio.com/manage> with a Microsoft account.
2. Make a token with the Marketplace Manage scope for all accessible organizations, as the
   [publishing guide](https://code.visualstudio.com/api/working-with-extensions/publishing-extension) of VS Code describes.
3. Store it as the repository secret `VSCE_PAT`: `gh secret set VSCE_PAT` asks for the value, which keeps it out of the shell history
   and out of every file.
4. Put the id of the publisher in `publisher` in `apps/vscode/package.json`. It is `local` today, and the workflow refuses to publish
   that.

## Homebrew

Nothing is wired, for two reasons.

- **macOS.** A cask must open on any Mac, which takes a Developer ID signature and notarization from the paid Apple Developer
  Program. The build is signed with a personal development certificate for one Mac, and the macOS releases carry no file yet.
- **Linux.** A formula would build the tagged source against the GTK 4 and libadwaita of Homebrew. It needs a tap, which is a public
  repository of its own, and a token that lets the workflow update it, and it cannot be tried without Homebrew on a machine.

Both can be done once the signing exists and a tap has been made.

## Flatpak

Decided against, with the reasons in [packaging/README.md](../apps/linux/packaging/README.md#no-flatpak): the program starts the
user's own `git`, SSH agent and tools, and its widgets live outside the sandbox. A Flatpak that let all of that through would need the
permissions that take the sandbox away. Reversing the decision means a manifest, the crates as offline sources made from
`Cargo.lock`, a build with `flatpak-builder` and a GNOME runtime, and changes to the program for the place the widgets read its feed
from. That is a project of its own, and it comes before any workflow.
