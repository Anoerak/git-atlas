# Git Atlas for Zed: plan

Written 2026-12-29, as the base of the project. What follows about Zed comes from the documentation pages named in the last section, read
on that day; nothing was run in Zed. A fact the pages do not state is marked **not stated**, which is not the same as "not possible".

## What an extension can provide

The pages list: languages (with grammars), debuggers, themes, icon themes, snippets and MCP servers. Slash command and agent server
extensions are deprecated and no longer accepted, and new MCP server extensions are not accepted for now. An extension that has Rust code
is compiled to WebAssembly (`wasm32-wasip2`) and may use three capabilities that the user can restrict: run a process, download a file,
install an npm package.

**Not stated:** whether an extension can add its own view, panel, status bar item or webview. The pages read do not mention any. So a
commit graph or a pull request page drawn inside Zed is not something the documented API offers, and the first feature cannot be planned
as if it were.

## Options for the first feature

1. **Open the repository in the desktop app from Zed.** Not an extension: a Zed task that starts the Linux app (`git-atlas <folder>` works,
   the app takes folders and `gitatlas://` links on its command line) or the macOS app for the folder that is open. Needs the task format
   and its variables checked in Zed's documentation before it is written; I have not read that page.
2. **An extension that holds the crate and the manifest only** (this folder), kept as the place for anything the API allows later. It
   cannot be published for that: it provides nothing.
3. **Wait** for an API that can draw a view, and ask in Zed's channels before building on a guess.

Decision: not taken. It is the author's call.

## Publishing, when there is something to publish

From the pages: the repository must be public, the id kebab-case and without "zed" or "extension" in it (`git-atlas` is fine), the version
in `extension.toml` must match the one in the registry entry, and the licence file sits in the extension's own folder (MIT is accepted).
An extension in a subfolder is added with a `path` entry. One extension per pull request to `zed-industries/extensions`, and an answer to a
maintainer within three weeks.

## Not verified

- That the files here compile: `zed_extension_api = "0.1.0"` is the version the docs show, not checked against crates.io, and nothing was
  built (that needs the crate and the target, a download that needs the author's OK).
- That Zed accepts the manifest as written, and the exact required fields: the pages show seven fields and do not say which are required.
- Everything about Zed tasks, keybindings and settings.

## Sources

- https://zed.dev/docs/extensions/developing-extensions
- https://zed.dev/docs/extensions/capabilities
- https://zed.dev/docs/extensions/mcp-extensions
- https://zed.dev/docs/extensions/publishing/prerequisites
- https://zed.dev/docs/extensions/publishing/license-requirements
- https://zed.dev/docs/extensions/publishing/publishing-guide
