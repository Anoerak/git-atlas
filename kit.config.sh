# The rules of this project for the kit. Committed; see kit/README.md for every setting.
KIT_PROJECT="Git Atlas"
KIT_TAGLINE="commit graph, pull requests, notification inbox"
KIT_TOOLS=(
    "node::node --version"
    "npm::npm --version"
    "cargo::cargo --version"
    "gtk4::pkg-config --modversion gtk4::Linux::optional"
    "libadwaita::pkg-config --modversion libadwaita-1::Linux::optional"
    "libsoup3::pkg-config --modversion libsoup-3.0::Linux::optional"
    "libsecret::pkg-config --modversion libsecret-1::Linux::optional"
    "swift::swift --version::Darwin"
)
KIT_MODULES=(VSCode macOS Linux Zed Internal)
KIT_MILESTONE=required
KIT_RELEASES=("vscode-v|apps/vscode/CHANGELOG.md" "macos-v|" "linux-v|")
KIT_CHECKS=(
    "VS Code build::cd apps/vscode && npm run build::^apps/vscode/"
    "VS Code tests::cd apps/vscode && npm test::^apps/vscode/"
    "macOS Kit tests::cd apps/macos/GitAtlasKit && swift test::^apps/macos/"
    "Linux core tests::cd apps/linux && cargo test -p atlas-core::^apps/linux/"
    "GitHub labels::bash .github/scripts/check-labels.sh::^\.github/"
)
KIT_DIFF_SKIP=(':(exclude)apps/vscode/dist')
