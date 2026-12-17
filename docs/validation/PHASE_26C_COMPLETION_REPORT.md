# Phase 26C Completion Report: Cross-Platform Compatibility, Packaging and CI Recovery

- **Branch:** `fix/security-and-data-integrity`
- **Base:** Phase 26B head `b7c1532` (Phase 26B completion report present and read before starting; tree was clean)
- **Commits:** `920d095` (Nix/Home Manager), `1d5cedb` (user installer), `a5fba54` (Windows), `ee88740` (macOS), `dd74819` (cross-platform packaging), `a9be35f` (POTFILES policy), `5217a73` (audit leftovers), plus this report's commit
- **Restrictions honoured:** local commits only on the existing recovery branch; nothing pushed to `origin` or `upstream`; no releases, installers published, or pull requests created; Phase 26A/26B history untouched; no backup reference modified. Phase 26D not started.

## 1. Findings by item, with old and corrected paths

### CI-NIX-01: Nix and Home Manager (`920d095`)

`flake.nix` built a package named `zapfast` and wrapped `$out/bin/zapfast`, but `Cargo.toml` builds the `whatsappRust` binary, so the Linux `wrapProgram`, the macOS bundle move, and `meta.mainProgram` all named a file that is never produced.

| Old | Corrected |
|---|---|
| `pname = "zapfast"`, output var `zapfast` | `pname = "whatsappRust"`, var `whatsappRust` (`packages.zapfast` kept as alias) |
| `wrapProgram $out/bin/zapfast` | `$out/bin/whatsappRust` |
| `packaging/applications/zapfast.desktop` to `$out/share/applications/zapfast.desktop` | `packaging/applications/io.github.chandan0000001.whatsappRust.desktop` to the same app-id name under `share/applications/` |
| `packaging/icons/zapfast.svg` | `packaging/icons/whatsappRust.svg` (matches `Icon=whatsappRust`) |
| `contrib/omarchy/zapfast.json.tpl`, `zapfast-theme` to `share/zapfast/omarchy/` | `whatsappRust.json.tpl`, `whatsappRust-theme` to `share/whatsappRust/omarchy/` |
| `$out/Applications/ZapFast.app`, `Contents/MacOS/zapfast`, `zapfast.icns` | `whatsappRust.app`, `Contents/MacOS/whatsappRust`, `whatsappRust.icns` (matches `Info.plist` `CFBundleIconFile`) |
| `meta.homepage = "https://zapfast.rocks"`, `mainProgram = "zapfast"` | repository URL from `Cargo.toml`, `mainProgram = "whatsappRust"` |
| `homeManagerModules.zapfast` only | `whatsapprust` primary, `default` and `zapfast` aliases to the same module |

`nix/home-manager.nix`:

| Old | Corrected |
|---|---|
| `options.programs.zapfast` | `options.programs.whatsapprust`, with `lib.mkRenamedOptionModule` aliasing `programs.zapfast` so existing configurations keep working |
| Config dir `${xdg.configHome}/zapfast` (Linux), `~/Library/Application Support/me.paolino.zapfast` (macOS), citing `ProjectDirs::from("me", "paolino", "zapfast")` | `${xdg.configHome}/whatsapprust`, `~/Library/Application Support/io.github.chandan0000001.whatsappRust`, matching `ProjectDirs::from("io", "github.chandan0000001", "whatsappRust")` in `src/paths.rs`. The Linux lowercasing was verified empirically with the `directories` crate (config, state and cache all resolve under `whatsapprust`) |
| Generated `zapfast-settings.json`, `ZapFast:` warnings | `whatsapprust-settings.json`, `whatsappRust:` warnings; activation logic unchanged |

Retained intentionally: `ZAPFAST_TEST_RTL_FONT` in the devShell/package env (the test suite reads that name; renaming it is a code change outside 26C).

**Verification: NOT executed.** No `nix` binary exists in this environment, so flake evaluation, package build and Home Manager evaluation are unverified. Static check only: no remaining `zapfast` references except the two documented aliases.

### CI-WIN-01: Windows installer (`a5fba54`)

| Finding | Old | Corrected |
|---|---|---|
| Duplicate WiX GUIDs (WiX error 369) | All six components (`Program`, `Documents`, `WhatsAppLinks`, `InnoTakeover`, `StartMenuShortcut`, `DesktopShortcut`) shared `{80790444-EE64-476E-8B15-11A551054820}`, which is also the UpgradeCode | Restored the unique stable per-component GUIDs upstream used for the same components: `{9068E83C-D2FA-4BF5-BD2B-996F56B1677C}`, `{728DB1BA-A36D-4FDB-AEF6-A172F22FEECB}`, `{F42D2645-37D0-47BC-B6E7-CB056BA40EF9}`, `{3C068BE2-C306-4ECD-BE60-510E137D8AB2}`, `{077A8562-A258-4D3E-9952-2C20FA0ED066}`, `{2035F90C-2AC1-4A8B-8978-49E37F53C499}`. No MSI was ever built with the duplicated GUID, so no migration concern |
| UpgradeCode / Inno AppId | `{80790444-EE64-476E-8B15-11A551054820}` for both, in `whatsappRust.wxs` and `whatsappRust.iss` | Kept. This is the fork's own identity, minted so a whatsappRust package never replaces an upstream ZapFast install (see `src/identity.rs` independence). Reverting to upstream's `{AC7FEAEC-...}`/`{F2512314-...}` would collide with upstream |
| `test-installer.ps1` stale IDs | `$innoKey` used upstream `{F2512314-384A-4002-9933-AB840FD01639}`; `Entries` queried `RelatedProducts({AC7FEAEC-54FA-4A71-95A5-532EE484B6A9})` | Both now `{80790444-EE64-476E-8B15-11A551054820}` |
| Staging names | `packaging.yml` and `release.yml` copied `zapfast.exe` and `packaging\windows\zapfast-installer.txt`; expected `zapfast-v0.0.1-*.msi` | `whatsappRust.exe`, `packaging\windows\whatsapprust-installer.txt`, `whatsappRust-v0.0.1-x86_64-pc-windows-msvc.msi` (matches `native-packages.yaml` output names) |
| Internal property | `ZAPFASTRUNNING` | `WHATSAPPRUNNING` (both uses, same file) |

User-data behaviour is unchanged: files still install per-user under `%LOCALAPPDATA%\Programs\whatsappRust`, takeover still keys off the Inno registry entry, and chats/settings/session live outside the program folder.

**Verification: NOT executed.** No WiX, PowerShell or Windows exists here; the installer build and `test-installer.ps1` install/upgrade/uninstall run are unverified. Checked instead: `.wxs` is well-formed XML, the six component GUIDs are distinct, and the test script GUIDs match the `.wxs`/`.iss` GUIDs textually.

### CI-USER-01: Linux user installer (`1d5cedb`)

| Old | Corrected |
|---|---|
| `install-user.sh` read `$here/applications/whatsappRust.desktop` (does not exist) and installed it as `whatsappRust.desktop` | Reads `packaging/applications/io.github.chandan0000001.whatsappRust.desktop`, installs under that app-id name; `Exec=` rewriting (quoted, escaped full path) unchanged |
| `test-install-user.sh` expected `share/applications/whatsappRust.desktop` | Expects the app-id entry name in both checks |

**Verification: PASSED.** `bash packaging/test-install-user.sh` passes all prefix cases (space, `%`, backslash, explicit prefix over `XDG_DATA_HOME`, relative prefix), and `desktop-file-validate` accepts both the source entry and each installed entry.

### CI-MAC-01: macOS build and release (`ee88740`)

| Old | Corrected |
|---|---|
| `ci.yml` ran `target/debug/zapfast`, screenshots `zapfast-content.png` / `zapfast-window.png` / `zapfast-*.png` | `target/debug/whatsappRust`, `whatsappRust-*.png` |
| `release.yml` lipo inputs `release/zapfast`, output `universal/zapfast` | `release/whatsappRust`, `universal/whatsappRust` |
| `bundle.sh universal/zapfast dist/macos-input/ZapFast.app` | `bundle.sh universal/whatsappRust dist/macos-input/whatsappRust.app` (what `bundle.sh`, `Info.plist` and `verify.sh` already expect) |
| `verify.sh "dist/zapfast-${GITHUB_REF_NAME}-macos-universal.dmg"` | `dist/whatsappRust-${GITHUB_REF_NAME}-macos-universal.dmg` (matches `native-packages.yaml` macOS output) |

Already correct and left alone: `packaging/macos/Info.plist` (bundle id `io.github.chandan0000001.whatsappRust`, executable and icon `whatsappRust`), `bundle.sh`, `verify.sh`, `dmg.rb`, `autostart.plist`, entitlements.

**Verification: NOT executed.** No macOS runner here. Checked instead: `bash -n` on `bundle.sh`/`verify.sh`, and `plistlib` parses `Info.plist`, `autostart.plist` and `entitlements.plist`. Bundle build, DMG creation and notarization verification are unverified.

### CI-PKG-01: Cross-platform packaging (`dd74819`, `5217a73`)

| Area | Old | Corrected |
|---|---|---|
| Release tarball staging (`release.yml`) | Dir `zapfast-<tag>-<target>`, Linux binary `zapfast`, `packaging/zapfast-portable.txt`, `packaging/applications/zapfast.desktop`, `packaging/icons/zapfast.svg`, `contrib/omarchy/zapfast.*` | `whatsappRust-<tag>-<target>`, `whatsappRust`, `packaging/whatsapprust-portable.txt`, app-id desktop file, `whatsappRust.svg`, `whatsappRust.*`. This is the layout `native-packages.yaml` contents and the Arch `-bin` recipe consume |
| Release identity | Title `ZapFast <tag>`, prerelease note "Prerelease build of ZapFast" | `whatsappRust <tag>` |
| Flatpak release job | Unpacked `zapfast-<tag>-...tar.gz`, manifest `rocks.zapfast.ZapFast.bundle.yml`, bundle `zapfast-<tag>-x86_64.flatpak` | `whatsappRust-...`, `io.github.chandan0000001.whatsappRust.bundle.yml`, `whatsappRust-<tag>-x86_64.flatpak` |
| Flatpak CI (`flatpak.yml`) | `rocks.zapfast.ZapFast.yml`, `zapfast-test-x86_64.flatpak`, `/tmp/zapfast-flathub` | app-id manifest, `whatsappRust-test-x86_64.flatpak`, `/tmp/whatsappRust-flathub` |
| `native-packages.yaml` release repo | `repository: crmne/whatsappRust` | `chandan0000001/whatsappRust` (the `Cargo.toml` repository; verified with `git ls-remote`) |
| `native-packages.yaml` contents | Desktop src `packaging/applications/whatsappRust.desktop`, dst `/usr/share/applications/whatsappRust.desktop` | App-id desktop src and dst |
| Homebrew token | Tap destination `Casks/whatsappRust.rb`, cask token `"whatsappRust"` | `Casks/whatsapprust.rb`, `cask "whatsapprust"` (Homebrew tokens are lowercase); `app "whatsappRust.app"` unchanged |
| AppImage check (`packaging.yml`) | Glob `zapfast-*-$ARCH.AppImage`, `--version` grep `(zapfast\|fastsapp)` | Glob `whatsappRust-*-$ARCH.AppImage`, grep `(whatsappRust\|zapfast\|fastsapp)` (clap prints `whatsappRust`; legacy names kept as alternates) |
| Arch recipes (all three `PKGBUILD.in`) | Installed `packaging/applications/whatsappRust.desktop` as `whatsappRust.desktop` | App-id desktop source and destination; icon stays `whatsappRust.svg` to match `Icon=` |
| RPM spec | `%post -f packaging/rpm/copr-bridge.sh` on Fedora, plus Fedora-only `Requires(post)` and release `0.1` branch | Bridge removed entirely. The script and its test were deleted in the fork, and a fork with no COPR and no `pkgs.plenty.is` build has nothing to bridge to; restoring upstream's script would point fork users at upstream's `zapfast` repository. Single `Release: 1` |
| Metainfo | Screenshot `raw.githubusercontent.com/crmne/whatsappRust/...`; help URL `https://github.com/chandan0000001/whatsappRust/getting-started/` | Screenshot on `chandan0000001/whatsappRust` (file verified present on `origin/main`); help URL removed (no fork help site is published: `docs/CNAME` is upstream's `zapfast.rocks`, and the old path 404s) |
| `PACKAGING.md` | Referenced `zapfast.wxs`, `zapfast.iss`, `zapfast.desktop`, `zapfast.exe`, `rocks.zapfast.ZapFast.yml`, `packaging/rpm/zapfast.spec`, and a full COPR-bridge section built on the deleted `copr-bridge.sh`/`test-copr-bridge.sh` | Paths corrected to the fork's files; bridge section replaced with a short note that the fork has none and why |

**Verification:**

- Flatpak: **partially verified.** Both manifests parse as YAML with id `io.github.chandan0000001.whatsappRust` and command `whatsappRust`; `flathub.sh` already targeted the app-id manifest. `flatpak-builder` is not installed, so no manifest build ran.
- Arch: **syntax only.** `bash -n` passes on all three `PKGBUILD.in` templates and `whatsappRust.install`. `makepkg` dry-run was not run (templates contain `@VERSION@`/`@SHA256@` placeholders and need network sources).
- RPM: **reference check only.** No `rpmbuild` here. Verified textually: no `%post -f` remains, and every source path the spec installs (`target/release/whatsappRust`, app-id desktop, icon, Omarchy files) exists.
- Homebrew: **NOT executed.** No `ruby`/`brew` here. Checked textually: token is lowercase and matches the tap destination filename; app name matches the macOS bundle name.
- Metainfo: well-formed XML; homepage, bugtracker and release URLs all point at the verified fork repository.

Deliberately not changed, with reasons:

- The `apt`/`dnf`/`pacman` (`pkgs.plenty.is`) blocks, the Homebrew tap URL (`crmne/homebrew-tap`), the AUR URLs, and the Windows signing publisher in `native-packages.yaml` are upstream maintainer infrastructure. `git ls-remote` on 2026-12-17 shows `chandan0000001/homebrew-tap` and `aur.archlinux.org/whatsappRust.git` do not exist yet, so pointing them at the fork would invent repositories. Publishing stays gated (`PUBLISH_HOSTED`, `PUBLISH_AUR`, `PUBLISH_HOMEBREW` variables and secrets, none configured for the fork). Before enabling any of them the fork needs its own tap/AUR repos and must repoint these URLs. Signing as PlentyLabs similarly only happens if the fork configures the upstream Azure environment, which it cannot do with upstream's identity.
- `packaging/winget/crmne.ZapFast.*` templates keep the upstream publisher identifier: winget publisher registration is an external, verified process, and the fork cannot submit under `crmne.ZapFast`. Only the MSI asset names in `manifests.py` were aligned (`5217a73`). Winget submission remains blocked on registering a fork publisher.

### PR-POLICY-01: Translation catalog hygiene (`a9be35f`)

Verified: `src/ui/about.rs` and `src/ui/chat_appearance.rs` are absent from `upstream/main`, both call `gettext`, and the fork legitimately lists them in `assets/i18n/POTFILES` (58 entries, all files present). Removing them from the fork would break `tests/translation_sources.rs`, which requires every translating source to be listed. So the fork entries stay, and `UPSTREAM.md` now documents that `upstream-pr/*` branches must drop those two lines, leave `assets/i18n/` untouched, and show an empty `git diff upstream/main...HEAD -- assets/i18n/` before any upstream PR (the failure mode from PR #1523).

**Verification: partial.** The POTFILES contents were checked directly in Python (all 58 listed files exist, both fork sources listed). `cargo test --test translation_sources` could not build in this environment: no `libclang`, `clang`, `mise` or `mbx` is installed, and bindgen fails before any test runs. This is an environment gap, not a test failure; rerun it where the toolchain exists.

## 2. Cross-platform consistency audit (`5217a73` plus classification)

Every `zapfast`/`ZapFast` match under `flake.nix`, `nix/`, `packaging/`, `.github/`, `native-packages.yaml`, `PACKAGING.md` and `contrib/` was classified:

**Genuine defects, fixed:**

- `packaging/windows/whatsappRust.wxs`, `.github/workflows/packaging.yml`, `.github/workflows/release.yml`: wrong executable, bundle, DMG, MSI and AppImage names (sections above).
- `.github/ISSUE_TEMPLATE/bug.yml`: sent fork users to upstream log paths. Now names the real ones from `src/paths.rs` (`state/whatsappRust.log` under the `io.github.chandan0000001.whatsappRust` ProjectDirs): `~/.local/state/whatsapprust/whatsappRust.log` (Linux), `~/Library/Application Support/io.github.chandan0000001.whatsappRust/whatsappRust.log` (macOS), `%LOCALAPPDATA%\io.github.chandan0000001\whatsappRust\data\whatsappRust.log` (Windows fallback path).
- `packaging/winget/manifests.py`: looked up `zapfast-*.msi` asset names; now `whatsappRust-*.msi`.
- `packaging/arch/whatsappRust.install`: helper renamed `print_zapfast_post_install` to `print_whatsapprust_post_install`; one stale comment in `packaging.yml`.

**Historical documentation, kept:** `packaging/release-notes/v0.15.0.md` through `v0.22.1.md` (past upstream releases), the upstream-history paragraphs of `PACKAGING.md` (0.13.0 rename, `v0.13.1` packaging fixture), and the `docs/validation/` reports.

**Upstream compatibility requirements, kept:** configured secret names (`ZAPFAST_GIPHY_KEY`, `ZAPFAST_UPDATE_SIGNING_KEY`; the app reads the first as a legacy fallback added in 26B), marker-file contents `zapfast-installer-v1` and `zapfast-portable-v1` (no fork code reads the contents; filenames were already renamed), upstream `pkgs.plenty.is`/tap/AUR/signing destinations (see CI-PKG-01 above), `.github/triage.yml`, `.github/scripts/update-translations.sh` (`--domain zapfast` matches `zapfast.pot`), issue-template links to upstream docs, and `packaging/UPDATE_SIGNING.md` (describes upstream's signing key; the fork updater is disabled, `UPDATES_ENABLED = false`).

**Intentional aliases, kept:** `packages.zapfast` and `homeManagerModules.zapfast` in the flake, the `programs.zapfast` Home Manager option rename, legacy `--version` grep alternates, `fastsapp` provides/conflicts in package metadata, and the Inno takeover handling for pre-rename installs.

## 3. Verification summary

| Check | Result |
|---|---|
| `bash packaging/test-install-user.sh` (install, Exec escaping, relative prefix) | **Passed**, including `desktop-file-validate` on installed entries |
| `desktop-file-validate` on the source app-id entry | **Passed** |
| YAML parse: all four workflows, `native-packages.yaml`, both Flatpak manifests, bug template | **Passed** |
| XML parse: metainfo, `.wxs` | **Passed** |
| plist parse: `Info.plist`, `autostart.plist`, `entitlements.plist` | **Passed** |
| `bash -n`: install scripts, macOS scripts, Arch install + all PKGBUILD templates | **Passed** |
| WiX component GUID uniqueness (6 distinct), UpgradeCode unchanged | **Passed** (textual) |
| Homebrew token lowercase and matching tap filename | **Passed** (textual) |
| Every packaging path referenced by workflows/flake/spec exists on disk | **Passed** (generated paths such as `packaging/flatpak/built` and per-tag release notes excluded) |
| POTFILES: all 58 entries exist; both fork-only sources listed | **Passed** (Python check) |
| `cargo test --test translation_sources` | **Blocked**: no `libclang`/`clang`/`mise`/`mbx` in this environment; bindgen fails at build time |
| Nix flake eval/build, Home Manager eval | **Not run**: no `nix` binary |
| WiX build, PowerShell installer test, install/upgrade/uninstall | **Not run**: no Windows/WiX/PowerShell |
| macOS bundle build, DMG creation/verification | **Not run**: no macOS runner |
| Flatpak manifest build | **Not run**: no `flatpak-builder` |
| `makepkg` dry-run, `rpmbuild` spec check | **Not run**: placeholders/network sources; no `rpmbuild` |
| Homebrew `brew audit`/`ruby -c` | **Not run**: no `ruby`/`brew` |
| GitHub Actions execution | **Not run**: workflows validate as YAML only; they run on the remote runners |

## 4. Remaining risks and limitations

- Windows, macOS, Nix, Flatpak, RPM, Arch and Homebrew builds are corrected but **unverified on their real platforms**. First tag/push CI on this branch is the real test; expect possible follow-up fixes in `msi.rb` staging order or the Nix sandbox (for example `remove-references-to` or vendored OpenSSL handling) that cannot be seen from Linux.
- Fork publishing destinations do not exist yet (Homebrew tap, AUR packages, hosted apt/dnf/pacman repositories, winget publisher, Windows signing identity). The configuration still points at upstream's, gated off. Enabling any of them requires creating the fork-owned destination first and repointing `native-packages.yaml` in the same change.
- The fork's Home Manager module now defaults to `programs.whatsapprust`; the old `programs.zapfast` spelling still works through the rename alias, but the generated settings file name changed (`whatsapprust-settings.json` is only the store copy name; the target is still `whatsapprust/settings.json` under the config dir, which is the path the app reads).
- Issue-tracker and docs links in `.github/ISSUE_TEMPLATE/config.yml`, `.github/triage.yml` and `PACKAGING.md` still point at upstream's site and repository because the fork publishes no docs site of its own. Revisit if the fork publishes one.
- Marker-file contents (`zapfast-installer-v1`, `zapfast-portable-v1`) were left unchanged because nothing in the fork reads them and the updater is disabled. If self-update is ever enabled for the fork, recheck what the updater expects before shipping.
