%global app_id dev.gitatlas.GitAtlas
# A Rust program has no separate debug sources for rpm to find.
%global debug_package %{nil}

Name:           git-atlas
Version:        1.2.2
Release:        1%{?build_number:.%{build_number}}%{?dist}
Summary:        Git client with a commit graph, pull requests and an inbox

License:        MIT
URL:            https://github.com/Anoerak/git-atlas
# Both archives come from make-source.sh; the second one holds the crates, so the build needs no network.
Source0:        %{name}-%{version}.tar.gz
Source1:        %{name}-%{version}-vendor.tar.gz

# The GTK crates ask for Rust 1.92 and the program for GTK 4.14 and libadwaita 1.8 (Fedora 43 or newer).
BuildRequires:  cargo
BuildRequires:  rust >= 1.92
BuildRequires:  gcc
BuildRequires:  gettext
BuildRequires:  python3
BuildRequires:  desktop-file-utils
BuildRequires:  appstream
BuildRequires:  glib2-devel
BuildRequires:  pkgconfig(gtk4) >= 4.14
BuildRequires:  pkgconfig(libadwaita-1) >= 1.8
BuildRequires:  pkgconfig(libsoup-3.0)
BuildRequires:  pkgconfig(libsecret-1)

# The program runs the git of the system on the user's repositories.
Requires:       git-core
Requires:       hicolor-icon-theme
Requires:       libadwaita >= 1.8
Recommends:     gnome-keyring

%description
A Git client built around a commit graph. It shows every local and remote
branch, the changes in the working tree, a comparison of any two refs, a
search over the whole history, and the pull requests and notifications that
need you. Pull requests can be read and written from the app. A widget for the
bar of Plasma or GNOME Shell and a tray icon show what needs you.

The GitHub token is kept in the Secret Service of the desktop and is never
written to a file. The widget for the Omarchy shell is put in the user's
folder with git-atlas-install-widget.

%prep
%autosetup -n %{name}-%{version}
tar -xf %{SOURCE1} -C apps/linux

%build
cd apps/linux
mkdir -p .cargo
cat > .cargo/config.toml <<'EOF'
[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "vendor"
EOF
# The program tells its own build number to the update check, and its commit to the About window.
GIT_ATLAS_BUILD="%{?build_number}" GIT_ATLAS_COMMIT="%{?commit_id}" cargo build --release --frozen -p atlas-gtk

%install
cd apps/linux
bash tools/install-files.sh %{buildroot} %{_prefix} "$PWD/target/release/git-atlas"
# No debuginfo package is made (debug_package is off), so rpm does not strip the program by itself.
strip --strip-unneeded %{buildroot}%{_bindir}/git-atlas
cd ../..
%find_lang %{name}

%check
desktop-file-validate %{buildroot}%{_datadir}/applications/%{app_id}.desktop
appstreamcli validate --no-net %{buildroot}%{_datadir}/metainfo/%{app_id}.metainfo.xml || echo "appstreamcli reported problems"

%files -f %{name}.lang
%license LICENSE
%{_bindir}/git-atlas
%{_bindir}/git-atlas-install-widget
%{_datadir}/applications/%{app_id}.desktop
%{_datadir}/dbus-1/services/%{app_id}.service
%{_datadir}/metainfo/%{app_id}.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/%{app_id}.svg
%{_datadir}/icons/hicolor/scalable/apps/%{app_id}-attention.svg
%{_datadir}/icons/hicolor/symbolic/apps/%{app_id}-symbolic.svg
%{_datadir}/git-atlas/
%{_datadir}/plasma/plasmoids/dev.gitatlas.widget/
%{_datadir}/gnome-shell/extensions/git-atlas@gitatlas.dev/

%changelog
* Sat Jan 02 2027 Anørak - 1.2.2-1
- The READMEs say that gh attestation verify needs gh signed in, and how to check a package without an account.
- No change to the program.

* Sat Jan 02 2027 Anørak - 1.2.1-1
- The packages of a release carry a build attestation, made by the release workflow, that gh attestation verify checks.
- No change to the program.

* Fri Jan 01 2027 Anørak - 1.2.0-1
- The Arch package for aarch64 is built with each release.
- GitHub pictures for commits made with a noreply address.
- Discard deletes only the files it was asked about.
- The translations read naturally, and each sentence is translated as a whole.

* Wed Dec 30 2026 Anørak - 1.1.0-1
- An About window with the build facts.
- The feed of the shell widgets is read within a size limit.

* Wed Dec 30 2026 Anørak - 1.0.0-1
- First stable release.

* Fri Dec 25 2026 Anørak - 0.1.0-1
- First package.
