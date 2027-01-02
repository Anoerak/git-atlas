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

It builds the checkout it sits in, not a download; CI and `make linux-pkg` use it. The recipe for the AUR is the other one, below. Needs `cargo`, `gettext` and `python`;
`makepkg -s` installs them. For another architecture nothing changes: `arch` lists `x86_64` and `aarch64`.

From the repository root, `make linux-pkg` builds the package into `packaging/arch/out` without installing it (makepkg on Arch, a
container elsewhere), `make linux-rpm` builds the RPM into `packaging/fedora/out` (`FEDORA=43` for another release, 45 by default), and
`make linux-packages` builds both and lists them. They call the scripts named below, which also work by hand.

## AUR

`aur/PKGBUILD` is the recipe for the AUR. Where `arch/PKGBUILD` builds the checkout it sits in, this one downloads the archive that GitHub
makes of the release tag (`linux-v<version>`) and builds that. No binary is hosted for it, and it works on x86_64 and aarch64 alike, which
was the way onto an Arch Linux ARM machine such as an Omarchy Mac before the releases held a package for it. It stands alone because the AUR wants a recipe that does; `aur/check.sh`
fails when its package lists or its version drift from `arch/PKGBUILD` and `Cargo.toml`, and the job "Workflows and scripts" runs it.
Stable versions only: a `pkgver` cannot hold the `-rc.1` of a pre-release, and the tag has to exist before the recipe can build it. The
tag `linux-v0.1.0` is from 2026-12-24, before `tools/install-files.sh` and the recipes existed, so this recipe cannot build it; the first
release it can build is `linux-v1.0.0`. The recipe keeps `SKIP` in place of the checksum of the tag's archive, which is written in when the
package is sent to the AUR. Once it is there, on Omarchy: `omarchy pkg aur add git-atlas`, and `git-atlas-install-widget` for the bar widget. A program built this way has no build
number, so the update check tells it only of a newer version, never of a newer build of the same one. Nothing has been published to the
AUR yet. Until it is, the recipe builds a release by hand on any Arch machine. It is the way onto aarch64 for the releases up to `linux-v1.1.0`, which hold no Arch package for it; from the next release on the job `linux-arm` (below) attaches one, a part of it that has not run on a tag yet. For the release tag `linux-v1.1.0`:

```bash
mkdir git-atlas-build && cd git-atlas-build
curl -LO https://raw.githubusercontent.com/Anoerak/git-atlas/linux-v1.1.0/apps/linux/packaging/aur/PKGBUILD
makepkg -si
```

`-s` installs the build dependencies and `-i` the package, both with sudo; another tag gives another release. The checksum line says `SKIP`, so makepkg checks nothing about the archive it downloads from GitHub over https. The real sum is written in only when the recipe is sent to the AUR.

## Fedora and Bazzite

The program needs Rust 1.92 or newer (the GTK crates ask for it), GTK 4.14 and libadwaita 1.8, which is Fedora 43 or newer. Bazzite
has none of the build tools, so the RPM is built in a Fedora container:

```bash
cd apps/linux
bash packaging/fedora/build-rpm.sh          # the Fedora release of this machine; or: build-rpm.sh 43
```

It needs podman and the network (the image, the build packages and the crates). The RPM lands in `packaging/fedora/out`. It is built
for the architecture of the machine it runs on, so build it on the machine that will run it.

The shortest way, on Fedora and Bazzite, from a normal terminal or from a distrobox (which has no podman: the host's is used through
`distrobox-host-exec`, nothing to set up):

```bash
make linux-rpm-install
```

It builds the RPM, installs it (`rpm-ostree` on Bazzite, `dnf` on Fedora Workstation; `sudo` asks for the password) and removes the user
install of `make linux-install`, which would otherwise hide the package's binary. Your settings are kept. On Bazzite, reboot afterwards.
`make linux-uninstall-user` removes the user install alone.

By hand, on Fedora:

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
attached to the release that it publishes. They are downloaded from the releases page, or with `gh release download linux-edge`.

A second job of the Release workflow, `linux-arm`, builds the RPM and then the Arch package for aarch64 on an `ubuntu-26.04-arm` runner
and adds each to the same releases as soon as it is built, once the Linux leg has made them (the leg passes on which ones as job
outputs); it does nothing when that leg released nothing.

The official Arch image exists for x86_64 only, so on aarch64 `build-pkg.sh` builds in the root file system of Arch Linux ARM.
`arch/alarm-root.sh` downloads it with its detached signature over http (the certificate of the server does not verify, so the
signature is what is trusted), has `arch/verify-signature.sh` check that signature against the build system key of Arch Linux ARM
(`arch/archlinuxarm-build.asc`, pinned by its fingerprint in `alarm-root.sh`), and only then imports the file as an image. The image is
named after the signature, so a machine that has it does not download it again. The pacman of that file system could not apply Landlock
inside rootless podman, so `build-pkg.sh` leaves the filesystem part of its download sandbox off there (`--disable-sandbox-filesystem`);
every package is still checked against the keyring. `arch/verify-signature-test.sh` tries the signature check with throwaway keys and
runs in the job "Linux packages" of `ci.yml`.

A pull request builds no aarch64 package, to keep its run short. `list-packages.sh rpm` and `list-packages.sh pkg` list and require one
kind each, for the two steps of the aarch64 job.

**The build number.** A package built with `BUILD_NUMBER=auto` carries the number of commits behind HEAD in its release:
`git-atlas-0.1.0-1.102.fc45` for the RPM, `git-atlas-0.1.0-1.102` for Arch. The number only grows along main and a commit always gives
the same one, so dnf and pacman see each edge package as an upgrade of the one before it, while a rebuild of the same commit is the same
version. Both workflows set it; `BUILD_NUMBER=auto make linux-packages` does the same by hand. Without it the release is a plain `1`.
The number is read with `git rev-list --count`, so it needs the whole history: `packaging/build-number.sh` refuses a shallow clone
(CI checks out with `fetch-depth: 0`) and the scripts refuse a value that is neither digits nor `auto`.
The program is told its own number when it is built (`GIT_ATLAS_BUILD`, taken from `BUILD_NUMBER` by the PKGBUILD and the spec), and the
update check uses it to tell whether a release on GitHub is newer than the program that runs. A program built by hand has no number.
The About window and the bug report also name the commit (`GIT_ATLAS_COMMIT`). `packaging/build-commit.sh` prints it only inside a checkout of this
repository, and the two build scripts pass it into the container and `makepkg` or `rpmbuild`, since a source archive carries no history. A build
from an archive, such as the AUR recipe, names no commit; the other facts of the build (Rust version, profile, target) are always there.

`build-pkg.sh` is the Arch counterpart of `build-rpm.sh`. Where `makepkg` exists, which is Arch, it runs it here; otherwise it uses the
official Arch image (on aarch64 the root file system of Arch Linux ARM, above), installs what the PKGBUILD names with `pacman`, and runs
`makepkg` as a normal user (`--container` forces that route on Arch too). Both scripts use podman, or docker where there is no podman
(the runners have docker). The containers build for the architecture of the machine, which on `ubuntu-latest` is x86_64; the aarch64
packages have a job of their own (above).
`list-packages.sh` prints what the two left behind and fails when either is missing, so that a
release is never made without them.

The packages are not signed with a key. The `linux-arm` job attests them instead: the Linux leg hands its x86_64 packages to that job as a
workflow artifact (`linux-x86_64-packages`, kept one day), and after the last upload the job attests all four with `actions/attest` (build
provenance, kept by GitHub and logged in Sigstore). Only that job has `id-token: write` and `attestations: write`, so the release job, which
also builds the extension and the macOS app, cannot sign. Stable releases and the edge pre-release are attested; a package attached before
this had none. The step ran on GitHub on 2027-01-02, on the `linux-edge` build that the merge of pull request 208 made, and the run succeeded. One statement covers the four
packages of a build: its subjects are the four files, with the digests of the release assets. `gh attestation verify` was run on the aarch64 Arch package of that
build: signed in, the command of the READMEs exits 0; signed out it asks for `gh auth login`; signed out with the bundle from the public API (`--bundle`) it
exits 0; a copy with a byte added, a wrong commit and a wrong signer workflow fail. It was not run on the other three packages. `gh attestation verify` with the repository, the signer workflow and the commit of the
tag checks a package (the READMEs give the command).

An edge package carries its build number in the release (see above), so the next one is an upgrade of the
one it replaces; the ordering was checked with the comparers of pacman and rpm, and an upgrade of an installed package has not been tried, on Bazzite or elsewhere.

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

On the same machine, 2026-12-29, the Fedora route, with the downloads the author approved (the Fedora images, the build packages, the crates):
`build-rpm.sh 43` and `build-rpm.sh 45` ran to the end in podman. `rpmbuild` ran the spec and its `%check` (the launcher entry and the
AppStream file validate), 84 vendored crates compiled, and each RPM (2.4 to 2.7 MB) was installed with `dnf` into a clean container of the
same Fedora release, where its dependencies resolved (Fedora 43 gives libadwaita 1.8.8 and GTK 4.20.4, Fedora 45 gives libadwaita 1.10.0
and GTK 4.24.2, the versions of the Omarchy machine) and the program has no library missing. `rpmlint` found three kinds of error on
the first RPM (the Omarchy `install.sh` shipped without its execute bit, a description line over 79 columns, 194 KB of duplicated files
that it counts as waste), and the unstripped binary as a warning (rpmlint 2.8.0, Fedora 43). The first, the second and the stripping are
fixed; the duplicates are not (the Plasma and GNOME packages need the same catalogs, and the Omarchy copy of the logic is a second copy).
The Fedora 45 RPM, built after the fixes and read by rpmlint 2.9.0, has 0 errors; that version reports the duplicates as warnings
only, so it is not known what 2.8.0 would say of it. What `rpmlint` still said then: no manual page and no documentation, a license that was not an SPDX one (it is `MIT` now, and rpmlint
was not run again), the catalogs of the widgets have no `%lang` tag, and the Plasma and GNOME packages hold the same catalogs twice.

On the same day the change that adds the CI builds was checked as far as this machine allows: `build-rpm.sh 45` ran again, with the
spec's new `python3` build requirement (`shell/build.sh gnome` calls `python3`; the Arch recipe lacked it too, and the Arch base image
has no Python, found by reading the script, not by a failed build), in about three minutes with the image cached. The two
workflows parse as YAML, the filter that decides which pull requests build packages was tried on sample file lists, and
`list-packages.sh` was run with and without an Arch package. `make linux-packages` then built the Arch package natively with makepkg
(aarch64, 227 files, integrity checked with `zstd -t`, not installed) and the Fedora 45 RPM in podman, in 5 minutes. That run showed that
this machine's `makepkg.conf` names `.pkg.tar.xz` as the package extension, so the script pins `.pkg.tar.zst`.

Not run: the container route of `build-pkg.sh` (the official Arch image is x86_64, this machine is aarch64, and no Arch image was pulled), the docker
path of the two scripts (docker is installed here but this user cannot reach its daemon), the two workflows on GitHub (actionlint is not
installed here; the job "Workflows and scripts" lints them on the pull request), and a build for x86_64 (this machine is aarch64, and the RPM is built for the machine that runs the script, so a Bazzite on
x86_64 builds its own), the program from the RPM (the containers have no display), an install with `rpm-ostree` on Bazzite, and the
widgets on Plasma or GNOME.

On the same day the build number was added and run: `make linux-packages BUILD_NUMBER=auto` built both packages in 13 minutes (the
cause of the longer time than the 5 of the first run was not looked into), `git-atlas-0.1.0-1.102.fc45` and
`git-atlas-0.1.0-1.102`, and `pacman -Qip` and `rpm -qp` in the Fedora 45 container read those versions back. The ordering was checked
with pacman's `vercmp` and with `rpm.vercmp` in the container: 1.102 is newer than the plain 1, 1.103 than 1.102, 1.1000 than 1.999,
and the same number is equal. Values that are not digits or `auto` are refused by both scripts (exit 2), and a shallow clone is refused
by `build-number.sh`. Not run: the workflows with `BUILD_NUMBER: auto` on GitHub, and an upgrade of a package over an installed one.

On the same machine, 2026-12-30, for the AUR recipe and the aarch64 job: `makepkg` built `aur/PKGBUILD` from a `git archive` of the commit
(one folder around the tree, as in GitHub's archive of a tag; the recipe drops that folder whatever its name), with cargo offline from
the local crate cache and nothing installed, and `build-pkg.sh` built the recipe CI uses from the same commit. Both packages pass
`zstd -t`, hold the same 234 entries, and have the same `.PKGINFO` apart from the build date, size, packager and release; their binaries
are not byte for byte equal (the CI recipe sets a build number, the AUR recipe none; the cause was not looked into further).
`aur/check.sh` passes on the tree and fails on three copies broken on purpose (a dependency, the version, the licence), and
`list-packages.sh` was run in a scratch tree with and without `rpm` (exit 0, 1 and 2 where expected). Read from GitHub on that day: the
Release workflow has run on x86_64 (the `linux-edge` release holds `git-atlas-0.1.0-1.43-x86_64.pkg.tar.zst` and
`git-atlas-0.1.0-1.43.fc45.x86_64.rpm`), the archive URL of the tag `linux-v0.1.0` answers 200, the tag lacks the installer (see AUR
above), and the name `git-atlas` is free on the AUR.

Not run then: the job `linux-arm` and the handing of its outputs from the matrix of the Linux leg, on GitHub (actionlint is not
installed here; the three files parse as YAML), `updpkgsums` against a tag that can be built, an install of either package, `namcap`
(not installed), and anything on the AUR.

Read from GitHub later the same day: the Release run for the merge that added `linux-arm` (13:04 to 13:15 UTC) ended green in all four
jobs, `linux-arm` among them. That job starts only when the Linux leg has passed on a tag or the edge flag, so the handing of the
outputs works. `linux-edge` then held `git-atlas-0.1.0-1.46-x86_64.pkg.tar.zst`, `git-atlas-0.1.0-1.46.fc45.x86_64.rpm` and
`git-atlas-0.1.0-1.46.fc45.aarch64.rpm` (2.6 MB), all with the build number 46. Not run: opening or installing the aarch64 RPM, and a
release made by a run that publishes (the part of `linux-arm` that attaches the RPM to a tag has not been used).

On the same machine, 2027-01-01, with the download the author approved (the root file system of Arch Linux ARM, 829 MB): `build-pkg.sh` ran in
rootless podman. `alarm-root.sh` downloaded the file and its signature, `verify-signature.sh` accepted the signature against the build
system key, and the file was imported as an image. The first run stopped in pacman on Landlock, which rootless podman does not allow
(`switching to sandbox user 'alpm' failed`); with `--disable-sandbox-filesystem` the second run built the aarch64 package, version
1.1.0-1.120 by `pacman -Qip`, with 6 dependencies and 241 entries. Its program is an aarch64 ELF whose 13 libraries all resolve on this
machine. The package was not installed and the program was not started.

Read from GitHub the same day: the Release run for the merge that added the aarch64 Arch package (12:10 UTC, commit d1973f1) ended
green in all four jobs. In `linux-arm` the steps "Build the Arch package" (about three minutes) and "Attach the Arch package" passed,
and `linux-edge` now holds `git-atlas-1.1.0-1.120-aarch64.pkg.tar.zst` (3,758,114 bytes) beside the other three files. Not run: opening
or installing that file, and the part of `linux-arm` that attaches the files to a tag (no release has been published since).

Reported by the author, 2027-01-01: an RPM built locally is installed and running on a Bazzite 45 machine (x86_64). The version of the
package and the way it was built and installed were not given. Not reported: an RPM file from a release on any machine, the aarch64 RPM
on a real machine, and Fedora Workstation.
