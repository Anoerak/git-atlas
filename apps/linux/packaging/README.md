# Packaging

Recipes for Arch and for Fedora, and so for Bazzite. Both put the same files in the same places through
[`tools/install-files.sh`](../tools/install-files.sh), which also works by hand: `tools/install-files.sh DESTDIR PREFIX [BINARY]`.
The user install, [`tools/install-user.sh`](../tools/install-user.sh), stays what it is: it builds, copies into the home folder and
needs no root.

What a package holds: the program, the launcher entry, the D-Bus service the widgets start the app with, the icons, the AppStream file,
the 15 translation catalogs of the window, the widgets for Plasma 6 and GNOME Shell where those shells look for them, and the Omarchy widget under
`/usr/share/git-atlas/shell`. Omarchy only loads plugins from the user's own folder, so `git-atlas-install-widget` copies it there and
puts it on the bar, as the user install does.

## Arch

```bash
cd apps/linux/packaging/arch
makepkg -si
```

It builds the checkout it sits in, not a download: the repository is private and no release archive exists. Needs `cargo`, `gettext` and `python`;
`makepkg -s` installs them. For another architecture nothing changes: `arch` lists `x86_64` and `aarch64`.

From the repository root, `make linux-pkg` builds the package into `packaging/arch/out` without installing it (makepkg on Arch, a
container elsewhere), `make linux-rpm` builds the RPM into `packaging/fedora/out` (`FEDORA=43` for another release, 45 by default), and
`make linux-packages` builds both and lists them. They call the scripts named below, which also work by hand.

## Fedora and Bazzite

The program needs Rust 1.92 or newer (the GTK crates ask for it), GTK 4.14 and libadwaita 1.8, which is Fedora 43 or newer. Bazzite
has none of the build tools, so the RPM is built in a Fedora container:

```bash
cd apps/linux
bash packaging/fedora/build-rpm.sh          # the Fedora release of this machine; or: build-rpm.sh 43
```

It needs podman and the network (the image, the build packages and the crates). The RPM lands in `packaging/fedora/out`. It is built
for the architecture of the machine it runs on, so build it on the machine that will run it.

Install it on Fedora:

```bash
sudo dnf install packaging/fedora/out/git-atlas-*.x86_64.rpm
```

On Bazzite, which keeps `/usr` read only, the RPM is added to the system image and used after a reboot:

```bash
rpm-ostree install packaging/fedora/out/git-atlas-*.x86_64.rpm
```

Then: Plasma, right click a panel, Add Widgets, Git Atlas. GNOME Shell: `gnome-extensions enable git-atlas@gitatlas.dev`, then log out
and in so that the shell sees the new extension. Omarchy: `git-atlas-install-widget`.

`make-source.sh` makes the two archives the spec builds from: the repository files, and the crates (`cargo vendor`), so that the
build itself needs no network.

## Built by CI

A pull request that touches the packaging (the recipes, `tools/install-files.sh`, `shell/build.sh`, `Cargo.toml`, `Cargo.lock` or the
Release workflow) runs the job "Linux packages" of `ci.yml`. It builds the RPM for Fedora 45 with `build-rpm.sh` and the Arch package
with `build-pkg.sh`, and keeps both for 7 days as the artifact `linux-packages`, so a broken recipe shows before the merge. The job is
part of "CI OK". Bazzite runs Fedora 45, which is why the RPM is built for it.

After a merge, the Linux leg of the Release workflow builds the same two packages when the push touched `apps/linux`, and replaces the
`linux-edge` pre-release with them. When the push also raised the version or changed `apps/linux/release-channel`, the same files are
attached to the release that it publishes. The repository is private, so a download needs the login: `gh release download linux-edge`.

`build-pkg.sh` is the Arch counterpart of `build-rpm.sh`. Where `makepkg` exists, which is Arch, it runs it here; otherwise it uses the
official Arch image, installs what the PKGBUILD names with `pacman`, and runs `makepkg` as a normal user (`--container` forces that route
on Arch too). Both scripts use podman, or docker where there is no podman (the runners have docker). The containers build for the
architecture of the machine, which on a runner is x86_64; an aarch64 runner is one more entry in the
workflow, once there is one to use. `list-packages.sh` prints what the two left behind and fails when either is missing, so that a
release is never made without them.

The packages are not signed. An edge package carries the version of `Cargo.toml`, the same as the release it precedes, so a package
manager that compares versions sees nothing newer; that has not been tried on Bazzite.

## No Flatpak

A Flatpak runs the program in a sandbox, and this program needs what the sandbox takes away. It starts the `git` of the system on the
user's repositories, with their credentials, SSH agent and signing; it starts the commit message tools the user installed; and the
widgets of the bar live outside it and read the feed it writes. A sandbox that lets all of that through, with `flatpak-spawn --host`
and a home folder, protects nothing and runs the host's `git` anyway. An RPM keeps all of it working, so there is none.

## What was run

On Arch Linux ARM (aarch64), 2026-12-25, twice: `makepkg` built the Arch package in a scratch folder, the second time from the
reformatted tree with the catalogs of the widgets (2.2 MB). Its file list holds the program, 15 catalogs of the window, 15 of the Plasma
widget and 15 of the GNOME extension, the Omarchy widget with its JSON catalogs and no tests; its metadata and the libraries of its
binary (none missing, all covered by `depends`) were read; the binary holds none of the debug variables; a German text read from the
Plasma catalog inside the package comes out German; `desktop-file-validate` passes on the launcher entry and `appstreamcli validate`
on the AppStream file (one pedantic note); `make-source.sh source` was run twice in the first run and gives the same bytes. The
package was not installed.

On the same machine, 2026-12-29, the Fedora route, with the downloads he approved (the Fedora images, the build packages, the crates):
`build-rpm.sh 43` and `build-rpm.sh 45` ran to the end in podman. `rpmbuild` ran the spec and its `%check` (the launcher entry and the
AppStream file validate), 84 vendored crates compiled, and each RPM (2.4 to 2.7 MB) was installed with `dnf` into a clean container of the
same Fedora release, where its dependencies resolved (Fedora 43 gives libadwaita 1.8.8 and GTK 4.20.4, Fedora 45 gives libadwaita 1.10.0
and GTK 4.24.2, the versions of the Omarchy machine) and the program has no library missing. `rpmlint` found three kinds of error on
the first RPM (the Omarchy `install.sh` shipped without its execute bit, a description line over 79 columns, 194 KB of duplicated files
that it counts as waste), and the unstripped binary as a warning (rpmlint 2.8.0, Fedora 43). The first, the second and the stripping are
fixed; the duplicates are not (the Plasma and GNOME packages need the same catalogs, and the Omarchy copy of the logic is a second copy).
The Fedora 45 RPM, built after the fixes and read by rpmlint 2.9.0, has 0 errors; that version reports the duplicates as warnings
only, so I cannot say what 2.8.0 would say of it. What `rpmlint` still says: no manual page and no documentation, the license is not an SPDX one, the catalogs of the widgets
have no `%lang` tag, and the Plasma and GNOME packages hold the same catalogs twice.

On the same day the change that adds the CI builds was checked as far as this machine allows: `build-rpm.sh 45` ran again, with the
spec's new `python3` build requirement (`shell/build.sh gnome` calls `python3`; the Arch recipe lacked it too, and the Arch base image
has no Python, which I found by reading the script, not by a failed build), in about three minutes with the image cached. The two
workflows parse as YAML, the filter that decides which pull requests build packages was tried on sample file lists, and
`list-packages.sh` was run with and without an Arch package. `make linux-packages` then built the Arch package natively with makepkg
(aarch64, 227 files, integrity checked with `zstd -t`, not installed) and the Fedora 45 RPM in podman, in 5 minutes. That run showed that
this machine's `makepkg.conf` names `.pkg.tar.xz` as the package extension, so the script pins `.pkg.tar.zst`.

Not run: the container route of `build-pkg.sh` (the official Arch image is x86_64, this machine is aarch64, and I pulled no Arch image), the docker
path of the two scripts (docker is installed here but this user cannot reach its daemon), the two workflows on GitHub (actionlint is not
installed here; the job "Workflows and scripts" lints them on the pull request), and a build for x86_64 (this machine is aarch64, and the RPM is built for the machine that runs the script, so a Bazzite on
x86_64 builds its own), the program from the RPM (the containers have no display), an install with `rpm-ostree` on Bazzite, and the
widgets on Plasma or GNOME.
