# The rules of this project for the kit. Committed; see kit/README.md for every setting.
KIT_PROJECT="Git Atlas"
KIT_MODULES=(VSCode macOS Linux Internal)
KIT_MILESTONE=off
KIT_RELEASES=("vscode-v|apps/vscode/CHANGELOG.md" "macos-v|" "linux-v|")
KIT_CHECKS=(
    "VS Code build::cd apps/vscode && npm run build::^apps/vscode/"
    "VS Code tests::cd apps/vscode && npm test::^apps/vscode/"
    "macOS Kit tests::cd apps/macos/GitAtlasKit && swift test::^apps/macos/"
    "Linux core tests::cd apps/linux && cargo test -p atlas-core::^apps/linux/"
)
KIT_DIFF_SKIP=(':(exclude)apps/vscode/dist')
