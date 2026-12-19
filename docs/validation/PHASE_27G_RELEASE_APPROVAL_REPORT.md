# Phase 27G Release Approval Report: First Independent whatsappRust Release

- **Repository:** `chandanpersonal01/whatsappRust`
- **Proposed release:** tag `v0.22.1`, title `whatsappRust 0.22.1`, from `integration/stable`
- **Status:** PREPARED, STOPPED FOR APPROVAL. No tag was created, no GitHub Release was published, and no external destination was enabled.

## 1. Final pre-release audit

| Item | Evidence | Result |
|---|---|---|
| Default branch HEAD | `f110669` on `origin/integration/stable` before this report's commit (docs-only), code identical to `7e7f5a9` | Verified |
| Default-branch push CI | Run `50460505759` at `7e7f5a9`: all 10 jobs passed, including Debian 12 (21m31s with the 90-minute limit) and both macOS jobs | Passed |
| `Cargo.toml` version | `version = "0.22.1"` | Matches tag |
| `Cargo.lock` version | package `whatsapprust` is `0.22.1` | Matches |
| Release notes | `packaging/release-notes/v0.22.1.md` rewritten for this release in Phase 27: whatsappRust title, download links only to this repository's assets, unsigned-build warning, no upstream install script, tap or AUR instructions. Remaining upstream links are historical references (base changelog and thanks), not download assets | Ready |
| Flatpak metainfo | Release `0.22.1` entry present with this repository's tag URL; date updated to the release preparation date in this commit | Ready |
| README | Short pointer document; only personal-profile link found, no stale download instructions | No change needed |
| Workflow configuration | `release.yml` inspected in full (see section 3); `native-packages.yaml` release repository is `chandanpersonal01/whatsappRust` | Verified |
| Existing tags/releases | None on this repository (checked via `gh release list` and `git ls-remote` tags) | No duplicate-version conflict |

## 2. Dry-run artifacts (run `50460507779`, downloaded and inspected locally)

| Artifact | Size | SHA-256 (from its `SHA256SUMS`, re-verified locally) |
|---|---|---|
| `whatsappRust-v0.22.1-x86_64-unknown-linux-gnu.tar.gz` | 40 MB | `b00e1c60d2e6c596249f7c52d1f8c60494d2da0ea4da7466d6b566dc3cf93c02` |
| `whatsappRust-v0.22.1-aarch64-unknown-linux-gnu.tar.gz` | 39 MB | `7d194819b7cffa0d457add07a69b4bf61e5b7785f3003d11bbbd0da17cbab40c` |
| `whatsappRust-v0.22.1-x86_64-pc-windows-msvc.zip` | 34 MB | `0f527ae304c06bbfc05e30e10db856f9713788ad5186ca7864446204693e9d6a` |
| `whatsappRust-v0.22.1-x86_64-pc-windows-msvc.msi` | 31 MB | `e49a5190112884588b4b8075cb1fba94abd769dce6846168026d5f8e39a2edf6` |
| `whatsappRust-v0.22.1-aarch64-pc-windows-msvc.zip` | 32 MB | `015a6b6b861c150e5ffe7d31789459bf6eba585762184b4de676ef79c7a59c9c` |
| `whatsappRust-v0.22.1-aarch64-pc-windows-msvc.msi` | 29 MB | `7bfa3a4c3497c80f893c0f4c6844176e387785c0b2e9fc2c85f4c75c185fa64e` |
| `whatsappRust-v0.22.1-macos-universal.dmg` | 74 MB | `831507a4e0f4c42c78269e48304458051634d6b57afa6f2855d259a68cc27373` |
| `whatsappRust-v0.22.1-x86_64.flatpak` | 29 MB | No checksum file in the flatpak job; covered by the signed release manifest in a real release |

Inspection performed: every `SHA256SUMS` re-verified OK; Linux tarball contents listed and the x86_64 binary executed (`whatsappRust 0.22.1`); Windows zip contents listed (exe plus docs); DMG contents listed with `7z` (app bundle, universal binary, Info.plist, icon, sounds). License and third-party notices are inside the Linux and Windows archives and beside the macOS app in the DMG input.

**Not advertised anywhere in the notes, because they will not be attached:** AppImage, DEB, RPM, Homebrew and AUR packages. The packaging job builds native packages as workflow artifacts with `publish: false`; they are deliberately not release assets yet.

## 3. Release safety verification

- **Dry-run vs release:** `workflow_dispatch` (dry run) skips the publish and packaging jobs entirely, so it cannot create a release or publish anything. A `v*` tag push is the only path that reaches the publish job, which additionally requires the tag commit to be reachable from the actual default branch (`github.event.repository.default_branch`) and the tag to equal `Cargo.toml`'s version.
- **Publish target:** the publish job uses `softprops/action-gh-release` with no cross-repository configuration, so it publishes only to `chandanpersonal01/whatsappRust`. Its permissions are `contents: write` on that job only, inside the `release-signing` environment. Build jobs hold only read plus attestation permissions.
- **External publishing:** the packaging reusable workflow receives `publish: false` explicitly from `release.yml`, and its own default is now false. AUR, Homebrew, COPR and hosted apt/dnf/pacman destinations stay disabled; their backlash paths in `native-packages.yaml` still name upstream infrastructure and must be repointed and credentialed by the fork before any enablement.
- **Signing honesty:** Windows code signing runs only if the `windows-signing` environment provides the Azure profile; macOS notarization only with the complete Apple secret set. The fork has neither, so the first release will be **unsigned** (SmartScreen and Gatekeeper first-run warnings), and the notes say so. No identity was invented.
- **Updater:** remains disabled in code (`UPDATES_ENABLED = false`) until a fork-signed release feed exists. The publish job's update-manifest signing step will fail safe without its secret; that is a release-day check for the maintainer, listed below.

## 4. Exact commands for the actual release (NOT executed)

```sh
# On a clean checkout of the default branch, after this report merges/pushes:
git checkout integration/stable
git pull --ff-only origin integration/stable

# The tag must point at a commit already on integration/stable (the
# release-source job enforces this against the real default branch):
git tag v0.22.1
git push origin v0.22.1
```

Pushing `v0.22.1` triggers the real release workflow, unlike the dispatch dry run: version gate, all platform builds, MSI and DMG packaging, Flatpak bundle, attestations, signed update manifest, GitHub Release creation titled `whatsappRust 0.22.1` with `packaging/release-notes/v0.22.1.md` as its body and every `dist/` file as an asset, then the packaging job in validation-only mode (`publish: false`). No command in this phase creates the tag.

## 5. Pre-release checklist

- [x] Default branch green (full matrix, run `50460505759`)
- [x] Versions agree (`Cargo.toml`, `Cargo.lock`, metainfo, notes)
- [x] Dry-run artifacts generated, downloaded and checksum-verified
- [x] Release notes rewritten and links audited to this repository only
- [x] Publishing surfaces verified off (publish flag, job gating, permissions)
- [x] Application ID and installer upgrade identities unchanged
- [ ] Maintainer approval to create and push tag `v0.22.1`
- [ ] After tagging: verify every asset link and the signed checksum file on the published release page before announcing

## 6. Remaining risks

- First release is unsigned; users will see SmartScreen and Gatekeeper warnings. The notes document the right-click-open workaround for macOS.
- macOS hosted-runner capacity can delay the tag run's Mac jobs; rerun failed jobs if GitHub cannot acquire a runner.
- The publish job's update-manifest signing needs the `ZAPFAST_UPDATE_SIGNING_KEY` secret in the `release-signing` environment to produce the signed manifest the (currently disabled) updater would need. Without the secret a real tag run fails at that step by design; set the secret first, or expect to fix it before tagging.
- AppImage, DEB, RPM, Arch and Homebrew distributions lag this release by design until fork destinations exist.
