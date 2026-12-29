# Git Atlas for Zed

The base of the Zed project of Git Atlas. **Nothing is built yet:** this folder holds the files a Zed extension needs and no feature.
The extension has not been compiled or run, and it has not been installed in Zed.

## What is here

| File                       | What it is                                                                                          |
| -------------------------- | --------------------------------------------------------------------------------------------------- |
| `extension.toml`           | The manifest Zed reads: id, name, version, schema version, authors, description, repository.        |
| `Cargo.toml`, `src/lib.rs` | The Rust side, compiled to WebAssembly by Zed. It registers an extension that provides nothing yet. |
| `LICENSE`                  | MIT, in the extension's own folder, where Zed's publishing rules look for it.                       |
| [PLAN.md](PLAN.md)         | What the extension API offers, what it does not say, and the options for the first feature.         |

## Trying it

In Zed, run the action `zed: install dev extension` and pick this folder. Zed compiles the Rust code itself; for that it needs the
`wasm32-wasip2` target (rustup installs add it by themselves) and the `zed_extension_api` crate from crates.io, which is a download.
Output and errors go to `zed: open log`, or run `zed --foreground`.

## Licence

MIT, see [LICENSE](LICENSE). Part of [Git Atlas](../../README.md), next to the [macOS app](../macos), the [Linux app](../linux) and the
[VS Code extension](../vscode).
