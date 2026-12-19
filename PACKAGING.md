# Packaging

[`native-packages.yaml`](native-packages.yaml) is the packaging configuration:
it pins the shared CLI and nFPM versions and declares Linux amd64/arm64 inputs,
DEB/RPM/Arch/AppImage contents, dependencies, recipe templates and downstream repositories.
Application assets and native recipes stay in `packaging/`.

Version 0.13.0 introduces the ZapFast name and `zapfast` binary. Its AUR recipes
provide and replace the corresponding FastsApp packages. The GitHub repository is
`crmne/zapfast`, so source archives extract into `zapfast-VERSION`. Use the
configuration from the matching tag to rebuild an older FastsApp release.
Existing release files keep their original names.

```sh
gem install native-packages --version 0.14.1
native-packages validate
native-packages doctor --target linux-amd64 --target linux-arm64
native-packages build --release v1.2.3 --target linux-amd64 --target linux-arm64
```

Replace `v1.2.3` with an existing stable application release. Local use also
requires nFPM 2.47.0, `bsdtar`, `readelf` and, for the AppImage,
`mksquashfs` (squashfs-tools); AUR generation needs `makepkg`
or Docker. CI installs its tooling. To package local release archives, put
every configured input and recipe asset under `dist/`, then run
`native-packages build --version 1.2.3 --target linux-amd64 --target linux-arm64`. Outputs go to
`dist/packages/1.2.3`; use `--output` for a fresh destination when rebuilding.

Stable tags run the existing native build jobs first. After binaries and
`checksums.txt` are published, the shared workflow verifies their hashes,
builds the configured packages, and attaches them to the GitHub release.
Configured recipes are attached as an archive. Package checksums are separate
from the original binary checksums. PR validation never publishes.

Review or publish an existing build with the same installed CLI:

```sh
native-packages publish --from dist/packages/1.2.3 --to github
native-packages repositories
native-packages status --offline
```

For applications with configured AUR or Homebrew destinations, stage the
recipes with `native-packages stage TARGET dist/packages/1.2.3/recipes`,
inspect `native-packages diff TARGET`, run native package validation, and
publish with `native-packages publish TARGET`. These destinations use ignored
managed Git clones, recorded in this application's YAML configuration.
AUR automation needs `PUBLISH_AUR=true`, `AUR_SSH_KEY` and `AUR_KNOWN_HOSTS`;
Homebrew automation needs `PUBLISH_HOMEBREW=true` and
`HOMEBREW_TAP_GITHUB_TOKEN`. Enable only configured destinations.

The native macOS configuration, Windows and Flatpak build steps remain responsible
for their native artifacts. Additional nFPM formats require suitable platform
inputs and dependencies; adding a format does not port the application.
See the [shared CLI documentation](https://github.com/crmne/native-packages/tree/v0.14.1)
for commands and supported formats.

To upgrade the tool, change `tool.version` in `native-packages.yaml`, the matching immutable workflow reference, and any release-job gem installation
pin together. Applications need no packaging Gemfile, lockfile or Ruby wrapper.

## Package repositories

Linux machines can install and update ZapFast with their own package manager
from the signed repositories at `https://pkgs.plenty.is`, which ZapFast shares
with Takt and the other apps published there under the name `plenty`: the DEB
goes to apt at `/apt`, the RPM to dnf (and zypper) at `/rpm`, and the Arch
package to pacman at `/arch`, all signed with the OpenPGP key
`B0B95BF2B3E883399AD408210F7B5D50F63E25E8`. The `apt`, `dnf` and `pacman`
sections of `native-packages.yaml` configure them: native-packages publishes
straight into the R2 bucket `pkgs` behind the site, one folder per repository,
under a lock so apps can release at the same time, and keeps the newest 5
versions of each package. The AppImage is attached to the release only, and
the AUR recipes are separate and unchanged.

The shared workflow publishes them right after attaching the packages to the
release, for a stable release only and only while the repository variable
`PUBLISH_HOSTED` is `true`. It needs these repository secrets, the same ones
Takt uses; the Takt session that set up the repositories sets them from
1Password:

- `NATIVE_PACKAGES_GPG_KEY`: the repositories' OpenPGP secret key,
  ASCII-armoured (`NATIVE_PACKAGES_GPG_PASSPHRASE` too if it has a passphrase).
- `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`: an R2 API token with Object
  Read & Write on the `pkgs` bucket alone.

The install script, `docs/install` (served at zapfast.rocks/install), adds the
same repositories: the same URL, prefixes, repository name and key. Change
them together.

## Automatic macOS notarization

`packaging/macos/entitlements.plist` grants microphone access under the hardened
runtime, and `Info.plist` supplies the permission prompt. `bundle.sh` embeds the
entitlement in its initial signature so native-packages preserves it when signing
with Developer ID. After notarization, `verify.sh` mounts the final DMG and checks
its ticket, Gatekeeper acceptance, both architectures, and microphone metadata.

The macOS release job builds the app first, then uses
`native-packages.yaml` and `packaging/macos/dmg.rb` to package it.
The shared gem signs its owned input copy, notarizes the DMG, staples and validates
Apple's ticket, and only then records final checksums. Configure these repository
secrets, which the job exposes as environment variables:

- `APPLE_CERTIFICATE_P12`: base64 PKCS#12 Developer ID Application certificate and private key.
- `APPLE_CERTIFICATE_PASSWORD`: the export password.
- `APPLE_SIGNING_IDENTITY`: exact `Developer ID Application: Name (TEAMID)` identity.
- `APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_PASSWORD`: Apple email, Team ID and app-specific password.

A complete set enables notarization automatically. An incomplete set fails;
no values retain local builds without Developer ID signing. Application inputs
and the user's normal keychains remain unchanged. See the shared
[Apple setup and phase contract](https://github.com/crmne/native-packages/blob/v0.8.1/docs/apple-notarization.md).

After preparing `dist/macos-input` on a Mac, test packaging without publishing:

```sh
native-packages build \
  --version 1.2.3 --target macos-universal --defer-recipes --output dist/macos-packages-test
```

Secret configuration applies to future builds. Existing published DMGs retain
their original signatures; this setup does not replace release assets.

Linux releases build in a Debian 12 container. The binaries need glibc 2.35 or
newer (the newest symbol they use), and the packages install on Debian 12,
Ubuntu 22.10 and Fedora 37 onwards. Ubuntu 22.04 has glibc 2.35 but is not
supported: its libpipewire is older than the 0.3.53 fastframe-audio's PipeWire
output builds against. native-packages derives the `libc6`/`glibc` floor from the binary; do
not declare one. DEB/RPM recipes declare runtime-loaded Wayland, X11 and EGL
libraries as well as ALSA (`libasound2t64 | libasound2`, the package's name
before and after the 64-bit time transition) and libpipewire
(`libpipewire-0.3-0t64 | libpipewire-0.3-0`, `pipewire-libs`). Sound goes to
PipeWire or PulseAudio directly, so ALSA's PulseAudio plugin is not needed.
Packaging CI builds both architectures from the published v0.13.1 fixture on
PRs; release runs use their own tag. Clean Ubuntu, Debian and Fedora containers
install and remove each package, check GUI libraries loaded with `dlopen`, and
verify desktop and theme assets. Run the same check locally with
`bash packaging/test-install.sh ubuntu:24.04 /path/to/native-packages-output`. The macOS job selects `macos-universal`
from the same configuration with `--defer-recipes`, leaving Linux inputs and AUR
recipe generation to the Linux packaging job after release assets exist.

## Windows installer

Windows releases ship the portable zip and a per-user Windows Installer
package, `whatsappRust-vX.Y.Z-<target>.msi`, built by native-packages from
`packaging/windows/whatsappRust.wxs` (`packaging/windows/msi.rb`). Releases up to
0.20.1 also shipped an Inno Setup program (`-setup.exe`); it is gone, because
the package is the one winget's manifests install, and the one signed and tested.

The package takes over a copy the Inno Setup program installed: it installs
into that folder, removes Inno's uninstaller and its Settings > Apps entry, and
leaves the user's data (session, archive, settings) alone, as they live
outside the program folder. ZapFast 0.20.0 and later update to the package by
themselves (the updater prefers the `.msi`). Older versions look for a
`-setup.exe` that new releases no longer have, so they stop finding updates;
their users download the `.msi` once (`docs/_guide/download.md` says so).
`packaging/windows/whatsappRust.iss` stays only so `test-installer.ps1` can make an
Inno install for the package to take over.

The package also registers the `whatsapp:` link scheme for the user, under
`HKCU\Software\Classes`, as `io.github.chandan0000001.whatsappRust.desktop` declares it on Linux: a link
runs `whatsappRust.exe` with the link. When another program already registered
`whatsapp:`, with a `whatsapp\shell\open\command` or a default verb of its
own under `whatsapp\shell`, for the user or the whole machine, the package
leaves the links to it; a registration that is exactly the command the
replaced install wrote is renewed. Windows Installer removes these values by
name on uninstall and when an update replaces the package, so a program that
registered `whatsapp:` after ZapFast loses its registration then. `wa:`, which
`io.github.chandan0000001.whatsappRust.desktop` also declares, is left out because ZapFast does not read
`wa:` links.

## Windows signing

Tag releases sign `whatsappRust.exe` and the MSI with Azure Artifact Signing, as
**PlentyLabs UG (haftungsbeschränkt) & Co. KG**, through native-packages:
`windows.signing` in `native-packages.yaml` turns it on,
`native-packages sign-windows` signs `whatsappRust.exe` before the zip and the MSI
pack it, and `native-packages build` signs the MSI before recording its
checksum. Each
signature is SHA-256 Authenticode with Microsoft's RFC 3161 timestamp, checked
to be `Valid` and PlentyLabs' before anything is attested or uploaded (see
native-packages'
[Windows code signing](https://github.com/crmne/native-packages/blob/v0.14.1/docs/_guides/windows-signing.md)).
The account, `plentylabs` in West Europe,
is shared by Carmine's Windows apps and managed in `crmne/terraform`
(`azure/signing.tf`, its README's "Code signing").

No secret is involved. The Windows build jobs run in this repository's
`windows-signing` environment, which deploys only from `v*` tags, and sign in
through GitHub's OIDC token as the Entra app `GitHub zapfast Windows signing`.
That app trusts only `repo:crmne@106617/zapfast@1350713137:environment:windows-signing` (GitHub's immutable subject, with the owner's and repository's ids) and holds
the "Artifact Signing Certificate Profile Signer" role on the account. The
environment's variables, none of them secret, are `AZURE_CLIENT_ID`,
`AZURE_TENANT_ID`, `AZURE_SUBSCRIPTION_ID`, `AZURE_SIGNING_ENDPOINT`,
`AZURE_SIGNING_ACCOUNT` and `AZURE_SIGNING_PROFILE`.

`AZURE_SIGNING_PROFILE` names the Public Trust certificate profile
`plentylabs`, created once PlentyLabs' identity validation completed
(2026-10-26), so every tag release signs. Without the environment's signing
variables releases build unsigned; with only some of them, the Windows build
fails rather than ship unsigned.

A signature doesn't silence SmartScreen at once: reputation builds as people
download releases signed by the same publisher, so keep signing every release
with this identity.

## Flatpak

`packaging/flatpak/io.github.chandan0000001.whatsappRust.yml` builds from source, with offline Cargo
sources generated from the selected revision's lockfile. The adjacent bundle
manifest reuses the Linux release binary, as in Spotifast. Both grant Wayland/X11,
GPU, audio, network, keyring and tray access; attachments chosen by the user use
portals. No home-directory permission is granted. `--persist=.local/state` keeps
the archive and session on Flatpak versions without `XDG_STATE_HOME`.

Generate a pinned Flathub checkout (Python needs `aiohttp`, `tomlkit` and `PyYAML`):

```sh
packaging/flatpak/flathub.sh vX.Y.Z /path/to/flathub-checkout
flatpak-builder --user --install --force-clean build-dir /path/to/flathub-checkout/io.github.chandan0000001.whatsappRust.yml
```

Flathub submission/review is a separate publication step; the manifest alone does
not make ZapFast available in Flathub. A maintainer must submit it manually:
[Flathub's requirements](https://docs.flathub.org/docs/for-app-authors/requirements#generative-ai-policy)
prohibit AI agents from submitting or writing submission interactions and require
disclosure of generated material. Review the manifests and these changes before
submitting. The manifests use the current Freedesktop 26.08 runtime; the CI builder
container is 25.08 and installs the runtime and SDK named by the manifest. The GitHub release job includes the bundle
in `checksums.txt`. No existing release files are replaced by this change.

## openSUSE OBS

`packaging/rpm/whatsappRust.spec` builds whatsappRust from its release source for the
`home:paolino` OBS project. Fill in `@VERSION@` and `@DATE@` (in RPM changelog
form, such as `Tue Nov 03 2026`), then build a source RPM and submit it. Cargo
fetches the locked dependencies during the build, so the OBS package needs
network access during builds.

```sh
sed -e "s/@VERSION@/X.Y.Z/g" -e "s/@DATE@/$(LC_ALL=C date '+%a %b %d %Y')/" \
  packaging/rpm/whatsappRust.spec > whatsappRust.spec
spectool -g -R whatsappRust.spec && rpmbuild -bs whatsappRust.spec
```

Fedora users install ZapFast from the RPM repository at `https://pkgs.plenty.is`
(Package repositories above), which the one-line installer adds to dnf.

## Fedora COPR bridge

None on this fork. Upstream's section described a bridge scriptlet
(`packaging/rpm/copr-bridge.sh`) that moved its retired COPR's users to
`pkgs.plenty.is`; the fork deleted that script and its test, has no COPR,
and publishes no `pkgs.plenty.is` build, so `whatsappRust.spec` carries no
`%post -f` scriptlet and no Fedora release-number branch. Do not re-add a
bridge reference without a fork COPR and a fork repository to bridge to.

## winget

`packaging/winget/` holds the manifests for the `crmne.ZapFast` package in
[microsoft/winget-pkgs](https://github.com/microsoft/winget-pkgs). They install
the per-user MSI of each stable release, which also takes over a copy installed
by the Inno Setup installer; its fixed UpgradeCode tells winget which installed
program is ZapFast. v0.19.0 and earlier ship no MSI, so the first winget
version is the first release that does.

Submission is a manual step for the maintainer, after the release's assets and
`checksums.txt` exist. Nothing in CI submits it. Write the manifests from the
published release, then validate and submit them from a fork of winget-pkgs:

```sh
python3 packaging/winget/manifests.py vX.Y.Z /path/to/winget-pkgs
winget validate --manifest /path/to/winget-pkgs/manifests/c/crmne/ZapFast/X.Y.Z
winget install --manifest /path/to/winget-pkgs/manifests/c/crmne/ZapFast/X.Y.Z
```

Commit only that version's directory and open a pull request to
`microsoft/winget-pkgs` (or use `wingetcreate submit` on the directory). Its
validation installs the package and records anything else it needs. Later
releases can reuse the same command or `wingetcreate update crmne.ZapFast`;
change the templates here when the description or installers change, so the
next submission keeps them.

## Fork CI/CD and controlled releases (Phase 27)

Canonical repository: `https://github.com/chandanpersonal01/whatsappRust`
(transferred from `chandan0000001/whatsappRust` in Phase 26D; the
application identifier `io.github.chandan0000001.whatsappRust` is unchanged
everywhere by design). Default branch: `integration/stable`. Recovery work
lands on `fix/security-and-data-integrity` and reaches the default branch
only through PR #1 or its successors. Never push to `crmne/zapfast`.

### Pull request checks (`.github/workflows/ci.yml`, `packaging.yml`, `flatpak.yml`, `policy.yml`)

Pull requests run Linux-only by design, to save hosted runner minutes:
Ubuntu quality (format, clippy with all features, rustdoc, advisory audit),
the full test suite on Ubuntu, Nix x86_64-linux, plus the packaging
workflow's configuration validation, real Windows installer test
(`windows-installer` job on `windows-latest`), user installer test, and the
Flatpak source build. Documentation-only changes skip the build jobs through
`paths-ignore`; the required `policy` check lives in `policy.yml` and still
reports on those changes.

### Default branch and manual full matrix

Pushes to `integration/stable` (and legacy `main`) trigger the full matrix:
Ubuntu, macOS and Windows tests, Debian 12 compile, Windows ARM64 compile,
and Nix on x86_64-linux, aarch64-linux and aarch64-darwin. The same matrix
runs on demand without any push:

```sh
gh workflow run ci.yml --repo chandanpersonal01/whatsappRust --ref fix/security-and-data-integrity
```

Skipped jobs in a PR run (Debian 12, Windows ARM64, macOS, Windows) are
skipped by the workflow's own conditions, not failures. Their evidence comes
from default-branch pushes and manual dispatches.

### Packaging safety

External publishing is off everywhere until the fork owns verified
destinations and credentials: `packaging.yml`'s `workflow_call.publish`
defaults to false, `release.yml` passes `publish: false` explicitly, and the
dispatch input defaults to false. No AUR, Homebrew, COPR or hosted
apt/dnf/pacman destination is published to, and `native-packages.yaml` still
names upstream destinations for those gated paths. PR packaging runs
validate configuration only (no fixture download): upstream's published
v0.13.1 assets are named `zapfast-*` and can never satisfy this fork's
`whatsappRust-*` asset names, which is exactly the 404 seen in run
50354100500. The Windows installer job still builds and installs a real MSI
on a Windows runner, and the user installer test runs on Linux.

### Release dry run (no publishing)

```sh
gh workflow run release.yml --repo chandanpersonal01/whatsappRust --ref fix/security-and-data-integrity -f version=0.22.1
```

The version must equal `Cargo.toml`'s version (with or without the `v`
prefix). A dry run executes the same cross-platform builds, packaging,
attestations and artifact uploads as a real release, writes per-job
`SHA256SUMS` files next to the archives, and verifies the macOS bundle
structurally instead of notarization. The publish and packaging jobs are
skipped: no GitHub Release is created and nothing is published anywhere.
Artifacts expire with the repository's normal Actions retention (90 days by
default). Verify a dry run by downloading an artifact and running
`sha256sum -c SHA256SUMS` inside it.

### Real release (separate, explicit action)

1. Merge the recovery branch into `integration/stable` through the PR.
2. Bump `version` in `Cargo.toml`, write `packaging/release-notes/vX.Y.Z.md`,
   update the Flatpak metainfo release list and docs version files, run the
   full checks, and push `integration/stable`.
3. Tag `vX.Y.Z` on a commit already reachable from `integration/stable`.
   The `release-source` job enforces this against the repository's actual
   default branch (`github.event.repository.default_branch`), never a
   hardcoded branch name, and the build jobs re-check tag against
   `Cargo.toml`.
4. The tag run builds Linux (Debian 12 containers), Windows (x64 and ARM64;
   MSI per user via WiX) and a universal macOS app and DMG, builds the
   Flatpak bundle from the same Linux binary, attests every package, and the
   publish job signs the update manifest and creates the GitHub Release
   (draft for prerelease tags). The packaging job then builds native packages
   with `publish: false`.
5. Verify every asset link in the published release and the checksum file
   before announcing. Signing is optional until the fork owns its own
   credentials: without the `windows-signing` environment variables Windows
   builds stay unsigned, and without the complete Apple secret set the macOS
   build stays unsigned and unnotarized. Never invent identities.

### Troubleshooting

- "The job was not started because your account is locked due to a billing
  issue": the billing account that owns the repository, not the code. Public
  repositories on a healthy Free organization do not hit this; see the
  Phase 26D report for the diagnosis history ($0 owed on the original
  account).
- "The job was not acquired by Runner of type hosted" on macOS jobs: GitHub
  Mac runner capacity. Rerun the failed jobs; nothing needs fixing in the
  repository.
- Packaging download 404 for a fixture release: expected on PRs by design
  since Phase 27 (no version is passed). A real release passes its tag.
- `paths` XDG test failures on macOS/Windows: fixed in `e1d78f0` by gating
  the assertions to the platforms that read XDG directories.
- Windows demo focus-test panics: fixed in `a917dd9` by waiting for the
  staged-file inspection thread instead of assuming three settle frames.
