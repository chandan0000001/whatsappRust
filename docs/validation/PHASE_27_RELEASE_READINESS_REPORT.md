# Phase 27 Release Readiness Report: First Personal whatsappRust Release

- **Repository:** `chandanpersonal01/whatsappRust`
- **Release identity prepared:** product `whatsappRust`, tag `v0.22.1`, title `whatsappRust 0.22.1`
- **Status:** READY TO MERGE PENDING MAINTAINER APPROVAL. No merge, tag, release or publishing has been executed in this phase.

## A. PR #1 validation status

PR #1 (`fix/security-and-data-integrity` into `integration/stable`) is open and mergeable. Checks by run generation:

| Generation | CI (Linux PR subset) | Packaging | Flatpak | Policy |
|---|---|---|---|---|
| `e1d78f0` push (50419342xxx) | in progress at last check | passed (incl. Windows installer 1m19s) | passed (15m11s on previous generation) | passed |
| `f059a4a` push (50418996xxx) | passed (43m41s) | passed | passed | passed |

Skipped jobs in PR runs are workflow design, not failures: Debian 12 compile, Windows ARM64 compile and the macOS/Windows test matrix only run on non-PR events (default-branch pushes and manual dispatch). Their evidence is in the dispatch runs below.

Full-matrix dispatch run `50354379467` at `a917dd9` (attempt 1): passed quality, advisories, Debian 12, Windows ARM64, Ubuntu tests, **Windows tests (41m23s, with the paths and focus-trace fixes)**, Nix x86_64-linux and Nix aarch64-linux. The macOS test and Nix aarch64-darwin jobs failed without starting ("job was not acquired by Runner of type hosted", macOS capacity). The failed-jobs rerun of those two jobs (attempt 2) hit the same runner-acquisition failure, again without executing. A fresh full dispatch at current HEAD (`50419806117`) was started to obtain a clean macOS execution; its result is pending at writing time and must be confirmed from the run page before merging if a clean Mac pass is required.

**Merge recommendation:** mergeable now on code evidence (all executed jobs pass; the only unexecuted jobs are blocked by GitHub Mac runner capacity, and their last completed execution failed solely on the paths test fixed in `e1d78f0`). If the maintainer requires a green macOS run before merging, wait for run `50419806117` to acquire runners and pass.

## B. Release workflow behaviour (inspected in `.github/workflows/release.yml`)

| Mode | Trigger | Builds and artifacts | Checksums | GitHub Release | External publishing |
|---|---|---|---|---|---|
| Dry run | `workflow_dispatch` with `version` input | Same Linux, Windows, macOS and Flatpak builds; uploaded as Actions artifacts only | Per-job `SHA256SUMS` | **Skipped** (publish job gated off) | **Skipped** (packaging job requires a tag ref, and passes `publish: false` regardless) |
| Artifact generation (tag run) | Push of `v*` tag | Same builds | Signed manifest in publish job (`checksums.txt` flow) | Created by publish job from the merged artifacts | Packages built by the packaging job but not attached or published (`publish: false`) |
| Tag-triggered release | Push of `v*` tag on a commit reachable from the default branch | As above | As above | Draft if the tag contains `-`, otherwise latest | Disabled until fork-owned destinations and credentials exist |

Safety properties verified in the file: the publish and packaging jobs cannot run on dispatch; the release-source job enforces the default-branch ancestor gate for every tag push using `github.event.repository.default_branch` (no hardcoded branch); the build jobs fail unless the tag equals `Cargo.toml`'s version; the only `contents: write` job is publish, and it writes only to this repository (`softprops/action-gh-release` defaults to `github.repository`, verified `chandanpersonal01/whatsappRust`). Nothing in the workflow references `crmne/zapfast` as a publishing target; the only crmne references are upstream tooling actions (native-packages attest and sign actions) and the upstream base links in notes.

## C. Version verification

- `Cargo.toml`: `version = "0.22.1"`; `Cargo.lock` package `whatsapprust` is `0.22.1`. They agree.
- Flatpak metainfo already lists release `0.22.1` with this repository's tag URL.
- Proposed tag `v0.22.1` does not exist on this repository (no tags at all), so there is no duplicate-version conflict. Reusing the upstream version number is intentional for the first independent release built from that base; the notes file now says so explicitly.
- `packaging/release-notes/v0.22.1.md` was rewritten for this release: correct product name and download links to this repository's assets only, no upstream install script, tap or AUR instructions, unsigned-build warning, updater-disabled note, and retained upstream feature and credit lists. A stable tag without this file would fail the publish job by design; the file is ready.

## D. Artifact readiness (claimed only where evidence exists)

| Artifact | Evidence | Status |
|---|---|---|
| Linux x86_64 and ARM64 tarballs | Release build job design plus CI Linux builds passing; exact release archives are produced only by a dry run or tag run | **Not yet generated.** Generate via dry run after merge |
| Windows MSI (x64 and ARM64) | Packaging workflow's Windows installer job passed on `windows-latest` twice (MSI build plus install/update/uninstall test) | **Mechanism verified**; release MSIs not yet generated |
| Windows portable zip | Produced by the same build job as the verified MSI, not yet executed in release shape | Pending dry run |
| macOS universal DMG | macOS builds executed in run `50233625839` (all but the now-fixed paths test); bundle and DMG steps are the same scripts, but no DMG has been produced or inspected yet | **Pending dry run**, also runner-capacity dependent |
| Flatpak bundle | Flatpak workflow source build passed repeatedly; release bundle uses the same manifest with the built binary | Mechanism verified; release bundle pending dry run |
| AppImage, DEB, RPM, Arch, Homebrew | Built by the packaging job from published assets with `publish: false` | Built as workflow artifacts only after a real release exists; not attached to the GitHub Release and not published. Do not link them in release notes (current notes do not) |
| SHA-256 checksums | Dry-run `SHA256SUMS` implemented; real releases keep the signed manifest flow | Pending first dry run |

No artifact is claimed to exist in this report beyond the job evidence above.

## E. Exact commands for the maintainer (not executed here)

After reviewing this report and giving explicit approval, in order:

```sh
# 1. Merge PR #1 (in the GitHub UI, or: gh pr merge 1 --repo chandanpersonal01/whatsappRust --merge)
# 2. Dry run on the default branch (creates no release):
gh workflow run release.yml --repo chandanpersonal01/whatsappRust --ref integration/stable -f version=0.22.1
# 3. Download one artifact set from that run's page and verify:
#    sha256sum -c SHA256SUMS
# 4. Only after inspecting the dry-run artifacts, tag the release on the
#    default branch tip (the release-source gate requires the tagged
#    commit to already be reachable from integration/stable):
git checkout integration/stable && git pull
git tag v0.22.1
git push origin v0.22.1
```

Step 4 is the point of no return for a public release and must remain a separate explicit maintainer action. The tag run creates the GitHub Release `whatsappRust 0.22.1` in this repository with the assets listed in the notes, attests them, and runs packaging with publishing disabled.

## F. Limitations and remaining approvals

- macOS clean execution pending GitHub runner capacity (see A). Unsigned Windows and macOS builds require user-side SmartScreen/Gatekeeper acceptance; the notes say so.
- No fork signing identities, Homebrew tap, AUR packages, hosted apt/dnf/pacman repositories or Flatpakbase submission exist yet. All external publishing remains disabled by configuration.
- The built-in updater stays disabled (`UPDATES_ENABLED = false`) until a fork-signed release feed exists.
- Approvals still required from the maintainer: (1) merge PR #1, (2) run the dry run and inspect artifacts, (3) create and push the `v0.22.1` tag. This phase executed none of the three.

## 12. Final execution results (2026-12-19)

- **PR #1 merged** into `integration/stable` as merge commit `bf7e438` after
  maintainer approval, verified on the remote (owner
  `chandanpersonal01`, state MERGED). The fix branch was not deleted.
- **Default-branch push CI:** run `50452642322` (at `83e1159`) passed the
  full matrix in 55m47s. The merge-commit push run `50446587875` was
  cancelled by GitHub's concurrency rule when the next push superseded it,
  not by a code failure. The `7e7f5a9` push run `50460505759` was still in
  progress at writing time and is not claimed as passed.
- **Release dry run 1** (`50446654217`): all builds and packaging passed;
  all four platform jobs failed only at the new `SHA256SUMS` step
  (`ls` exits 2 under `pipefail` when a glob type is absent). Fixed in
  `83e1159` by using `find` with explicit name tests.
- **Release dry run 2** (`50452664000`): Linux x2, Windows x2 and Flatpak
  passed with checksum files; macOS failed at `hdiutil verify` with
  "Resource temporarily unavailable" immediately after DMG creation.
  Fixed in `7e7f5a9` by retrying DMG verification three times with backoff.
- **Release dry run 3** (`50460507779`, success): every job passed
  (`tag is on the default branch`, macOS universal app, all four platform
  builds, Flatpak bundle). The `GitHub release` and `packaging` jobs were
  **skipped**, exactly as designed: no release was created and nothing was
  published externally.
- **Artifacts downloaded and inspected locally from dry run 3:**
  `SHA256SUMS` re-verified with `sha256sum -c` for Linux x86_64, Linux
  ARM64, Windows x64, Windows ARM64 and the macOS DMG, all OK. The Linux
  x86_64 binary extracted from its tarball prints `whatsappRust 0.22.1`.
  The DMG (74 MB, sha256
  `831507a4e0f4c42c78269e48304458051634d6b57afa6f2855d259a68cc27373`)
  contains `whatsappRust.app` with the 136 MB universal binary,
  `Info.plist`, `whatsappRust.icns` and both notification sounds, listed
  with `7z`. Flatpak artifact is the correctly named
  `whatsappRust-v0.22.1-x86_64.flatpak` bundle.
- **Not done, by instruction:** no tag was created, no GitHub Release was
  published, and no external package destination was enabled. The exact
  maintainer commands in section E remain the gate for the real release.
