# Phase 27 Completion Report: CI/CD Pipeline, Cross-Platform Automation and Controlled Release Engineering

- **Repository:** `chandanpersonal01/whatsappRust` (transferred from `chandan0000001/whatsappRust` in Phase 26D; application identifier `io.github.chandan0000001.whatsappRust` unchanged)
- **Branch:** `fix/security-and-data-integrity`, PR #1 into `integration/stable` (the actual default branch)
- **Commits:** `8ddd007` (workflow hardening and release dry-run), `c6d9dcb` (canonical repo URLs), `c7ba960` (PACKAGING.md), plus this report's commit. All pushed to PR #1 with maintainer approval. No tag, release, merge, or upstream push was made.

## 1. Preflight state (verified, not assumed)

- Clean tree on `fix/security-and-data-integrity` at Phase 26D head `cb60990` before Phase 27 work; origin is the organization repository; upstream remote is read-only (`no_push`).
- No tags and no GitHub Releases existed on the organization repository.
- CI #17 (dispatch run `50354379467`, full matrix at `a917dd9`): all jobs passed except the two macOS jobs, which were never assigned a runner ("not acquired by Runner of type hosted", macOS capacity). A failed-jobs rerun of just those two jobs was already queued/running and was not cancelled or duplicated.
- Packaging #15, Flatpak #15 and Policy #15 (PR runs at `f059a4a`) had passed; Packaging #14 was the fixture-download failure fixed in Phase 27.

## 2. 27A: CI workflow hardening (`8ddd007`)

- `ci.yml` push trigger: `[main]` changed to `[main, integration/stable]`. Pushes to the actual default branch now run the existing full matrix (the matrix conditions already key off the event not being `pull_request`). PRs remain Linux-only by design (runner budget), with documentation-only path filtering unchanged and the required `policy` check still reporting via `policy.yml`.
- No quality checks were removed: format, clippy `--all-targets --all-features`, rustdoc, advisory audit, default and all-feature test suites, and the `mbx` wrapper remain exactly as shipped.

## 3. 27B: Packaging automation (`8ddd007`, earlier `f059a4a`)

- `packaging.yml` push trigger: `[main, master]` changed to `[main, master, integration/stable]`.
- Publishing safety: `workflow_call.publish` default changed from `true` to `false`; the dispatch input already defaulted to false; `release.yml` now passes `publish: false` explicitly to the reusable packaging workflow. No AUR, Homebrew, COPR or hosted-repository publishing can occur from a release until the fork owns verified destinations and credentials (the `native-packages.yaml` destinations still name upstream infrastructure and stay gated off by the repository variables and secrets, none of which the fork has).
- PR runs no longer download a published-release fixture: upstream v0.13.1 assets are named `zapfast-*` and can never match this fork's `whatsappRust-*` asset names (the 404 in run 50354100500). PR and push runs with no explicit version now validate configuration only, while the Windows installer job (real MSI build and install/update/uninstall test on `windows-latest`), the user installer test, and configuration validation still run. The installation and AppImage jobs are gated on an explicit version because they consume the packages artifact.

## 4. 27C: Controlled release pipeline (`8ddd007`)

- **Release-source gate:** the hardcoded `origin/main` ancestor check now fetches and checks against the repository's actual default branch from GitHub metadata (`github.event.repository.default_branch`, `integration/stable` today), for both the fetch ref and the error message. Dry runs (below) skip only this gate, explicitly and loudly; tag pushes can never skip it.
- **Version validation:** the build jobs' existing check that the tag equals `Cargo.toml`'s version now reads a single normalized `RELEASE_TAG` (dispatch input with or without `v` prefix, or the pushed tag name). Stable releases still require committed notes at `packaging/release-notes/vX.Y.Z.md`; prereleases keep the short placeholder path.
- **Artifacts:** unchanged mechanisms, verified names. Linux tarballs and Windows zip/MSI use `whatsappRust-${RELEASE_TAG}-<target>`; the macOS DMG is `whatsappRust-${RELEASE_TAG}-macos-universal.dmg`; the Flatpak bundle is renamed to the release tag by a shell step after the builder runs. The publish job's signed update manifest and the per-package attestations are preserved untouched.
- **Checksums:** dry runs write per-job `SHA256SUMS` over each job's archives and upload them with the artifacts (Linux and Windows with `sha256sum`, macOS with `shasum -a 256`). Real releases keep the existing signed `checksums.txt` flow in the publish job.
- **Signing:** unchanged and honest. Windows signing only happens when the `windows-signing` environment provides the Azure profile variables; the macOS packaging only signs and notarizes with the complete Apple secret set. The fork currently has neither, so builds are unsigned and must be reported as such. No identities were invented and no credential is required for a dry run.

## 5. 27D: Safe release dry-run (`8ddd007`)

`release.yml` now also triggers on `workflow_dispatch` with a required `version` input (matching `Cargo.toml`, `v` prefix optional):

```sh
gh workflow run release.yml --repo chandanpersonal01/whatsappRust --ref fix/security-and-data-integrity -f version=0.22.1
```

A dry run executes the same Linux, Windows and macOS builds, MSI and Flatpak packaging, attestations and artifact uploads, writes `SHA256SUMS`, and verifies the macOS bundle structurally (`hdiutil verify` plus plist checks in the bundle script) instead of the notarization check. The publish and packaging jobs are skipped on dispatch, so no GitHub Release can be created and nothing is published. The actual release remains a separate tag push.

**Execution status:** the dry run could not be dispatched from this branch yet. GitHub only allows `workflow_dispatch` when the workflow file exists **on the default branch**, and the new dispatch mode reaches `integration/stable` only when PR #1 merges (a maintainer decision; Phase 27 did not merge it). The workflow YAML and the `RELEASE_TAG` normalization were validated locally (YAML parse, `git diff --check`, `cargo fmt --check`); actual dry-run artifacts and checksums are therefore **pending**, not claimed.

## 6. 27E: Repository identity and Actions security (`c6d9dcb`)

- Canonical URLs updated to `chandanpersonal01/whatsappRust` in `Cargo.toml`, `src/identity.rs` (repository constants), the About-screen and app tests that pin them, `flake.nix` homepage, all three Arch recipes, the Flatpak generator and metainfo (homepage, bugtracker, screenshot, release URLs), Homebrew formula, RPM spec, Windows installer and MSI ARP URLs, `UPSTREAM.md` and `docs/IDENTITY.md`. Historical validation reports keep their original text. The application identifier `io.github.chandan0000001.whatsappRust` was deliberately not changed anywhere.
- Token permissions audited: top-level `contents: read` in `ci.yml`, `release.yml`, `packaging.yml` and `flatpak.yml`; write permissions exist only where required (release build attestations `id-token`/`attestations`, publish job `contents: write`, packaging reusable-call job). Ordinary CI jobs stay read-only. Secret inheritance into the packaging reusable workflow is unchanged and now inert because publishing is off. Third-party actions keep their existing major or SHA pins; no pin was churned in this phase. Concurrency groups remain from upstream.

## 7. 27F: Documentation (`c7ba960`, this report)

`PACKAGING.md` gained a fork CI/CD section: PR checks, default-branch and manual matrix procedures with exact `gh` commands, packaging safety and the fixture explanation, dry-run procedure with checksum verification, the real release sequence, signing honesty, and troubleshooting (billing-lock annotation history, macOS runner capacity, fixture 404, the fixed paths and focus-trace test failures).

## 8. Final validation

Local: `git diff --check` passed; `cargo fmt --all --check` passed;
`python3 .github/scripts/check-review-evidence.py` passed;
`bash packaging/test-install-user.sh` passed; all modified workflow and
`native-packages.yaml` files parse as YAML; `actionlint` is not available in
this environment. Local YAML parsing is not claimed as remote success.

Remote (push approved by the maintainer, PR #1 runs at `f059a4a` and the
Phase 27 commits): Policy, Flatpak and Packaging (including the Windows
installer job) passed on the previous push; the new PR runs from the Phase 27
push (`50418996035` CI, `50418997166` Packaging, `50418996023` Flatpak,
`50418995971` Policy) and the still-queued macOS rerun of run `50354379467`
were in progress at writing time and are reported in the chat summary, not
invented here. The documentation-only report commit is covered by the
workflow path filters (`docs/**`, `**.md`), while `policy.yml` still reports
separately, which was verified on the previous docs push (Policy passed).

## 9. Remaining limitations and maintainer actions

1. **Merge PR #1 when ready.** That alone makes the manual full matrix run
   from the default branch and unlocks `workflow_dispatch` for the release
   dry-run (GitHub requires the workflow on the default branch).
2. **Run the release dry-run once after merging**, with
   `-f version=<Cargo.toml version>`, then verify artifacts and
   `SHA256SUMS` from the run page. No release is created by it.
3. **Signing and publishing remain unowned:** create fork-owned Azure
   signing and Apple developer credentials and fork Homebrew/AUR/hosted
   destinations before ever setting `publish: true`, changing
   `release.repository`, or tagging a release. Until then every build is
   unsigned and every publishing path fails safe.
4. A real release also needs its notes file, metainfo release entry and docs
   version updates committed on the default branch before tagging, per
   `PACKAGING.md`.
5. macOS hosted-runner capacity is outside the repository's control; queued
   Mac jobs eventually run or are rerun with
   `gh run rerun <id> --repo chandanpersonal01/whatsappRust --failed`.
