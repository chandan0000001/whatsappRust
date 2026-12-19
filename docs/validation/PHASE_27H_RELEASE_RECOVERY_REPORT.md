# Phase 27H Release Recovery Report

- **Repository:** `chandanpersonal01/whatsappRust`
- **Tag:** `v0.22.1` at `500e8b7`, untouched (not deleted, moved or recreated)
- **Fix commit:** `9b7ad51` on `integration/stable`
- **Status:** STOPPED FOR MAINTAINER APPROVAL. No tag, release or external publishing was created in this phase.

## 1. Exact failures being recovered

### Tag release run 50468707139 (macOS)

The macOS job built both architectures, lipo-merged the universal binary, bundled the app and produced the DMG, then failed at `Verify the notarized release app` with exit code 65. The log is precise: `whatsappRust-v0.22.1-macos-universal.dmg does not have a ticket stapled to it`, from `xcrun stapler validate`, the first command in `packaging/macos/verify.sh`. Every `APPLE_*` secret was empty in that job, so there was nothing to sign or notarize with. The next verify.sh checks (Gatekeeper assessment and entitlement assertions) would also have failed on an ad-hoc signed bundle. Linux, Windows and Flatpak jobs in that run passed; publish and packaging jobs were skipped; no GitHub Release was created (`gh release view v0.22.1` returns not found) and the five successful jobs' artifacts remain attached to the run.

### Docs run 50468706971

The shared publisher's `Set up Pages` step (`actions/configure-pages`) failed with `HttpError: Not Found - GET /repos/.../pages`, because GitHub Pages was never enabled on this repository (confirmed: Pages API returns 404). Build, IndexNow and deploy jobs were skipped or never reached.

## 2. Fixes (commit `9b7ad51`)

**macOS signed/unsigned modes.** `release.yml` now selects the mode by credential presence, never silently:

- Complete Apple credential set present: signed mode, full `verify.sh` (staple ticket, strict codesign, Gatekeeper, both architectures, entitlements and plist), and the publish job can only run after it passes.
- Anything less: unsigned mode via new `packaging/macos/verify-unsigned.sh` (DMG `hdiutil verify`, readonly mount, bundle and executable presence, `lipo -verify_arch x86_64 arm64`, strict ad-hoc codesign verification, plist identity/executable/version and microphone/camera description checks), with a loud `::warning::` annotation that the artifact is NOT notarized. `SHA256SUMS` is now written in both modes.

**Docs workflow.** `docs.yml` gains a `pages-check` job that queries the Pages API first. If Pages is enabled, the shared publisher runs unchanged. If not, a `docs-build-only` job performs the identical content build (same Ruby setup, same `jekyll-vitepress build` command, empty base path) and uploads `docs/_site` and the IndexNow plan as artifacts, with a clear warning, instead of failing. Documentation validation is retained in both branches. The push trigger also gained `integration/stable`, the actual default branch.

## 3. Recovery validation (non-publishing path)

The tag run itself was **not** rerun, because a green rerun would now publish. Instead, a dispatch dry run on `integration/stable` at the fixed code was used (run `50473835542`, success):

- `tag is on the default branch` passed (dry-run mode).
- macOS universal app passed in unsigned mode, including the new structural verification and `SHA256SUMS` (annotation confirms unsigned mode was selected).
- All four platform builds and the Flatpak bundle passed.
- `GitHub release` and `packaging` jobs were skipped, exactly as designed.

Artifacts from that run were downloaded and verified locally: every `SHA256SUMS` re-checks OK (Linux x86_64 and ARM64 tarballs; Windows x64 and ARM64 zip and MSI; macOS DMG sha256 `831507a4...27373` from dry run 3, re-verified again here), the DMG contains `whatsappRust.app` with the universal binary, `Info.plist`, `.icns` and both notification sounds, and the Flatpak bundle is correctly named. Docs run `50473789936` passed with the build-only fallback (`docs-site` and `indexnow` artifacts uploaded, shared deploy job skipped, warning annotation present).

One subsequent default-branch push CI run (`50473789499` at `9b7ad51`, no Rust code changes from the passing dispatch `50440686093`) failed its macOS all-features test step while its Nix macOS job was still running; its log becomes available only when that run completes and is being monitored. This is reported as an open flaky-test investigation, not as a pass.

## 4. Tag and publishing audit

- `v0.22.1` exists at `500e8b7`, an ancestor of `integration/stable` (`f110669` and fixes sit on top). It was not moved.
- No GitHub Release exists for it, and no external package publishing occurred (packaging job was skipped in the tag run and is `publish: false` by configuration).
- A future maintainer-approved rerun of the tag workflow would now take the unsigned path on macOS and would then create the release in this repository only. That step was deliberately not executed in this phase.

## 5. Remaining limitations and approvals

- Signed/notarized macOS releases still require the full Apple credential set in repository secrets; until then every macOS artifact is honestly labelled unsigned.
- GitHub Pages remains disabled; enabling it in repository settings switches docs back to the shared publisher automatically via the new check.
- Approvals still required: (1) accept the macOS push-CI flake investigation outcome when its log lands, (2) approve any rerun of the tag workflow (which would publish), (3) approve any actual release tagging beyond the existing `v0.22.1`.

### Addendum: macOS push-CI failure resolved

The default-branch push CI run `50473789499` at `9b7ad51` (no Rust code
changes from the passing dispatch runs) failed only its macOS
all-features step: `screen_capture_encodes_annex_b_handles_resize_and_keeps_line_monotonic`
panicked at `src/calls.rs` expecting the very next AU after a resolution
change to decode at 640x360. Root cause: the capture thread can
legitimately emit one more old-size frame before picking up the resized
slot, which happens under load on the macOS runner. The test now keeps
receiving frames (bounded) until the resized picture arrives, checking
monotonic timestamps throughout. A fresh full-matrix dispatch at that fix
is the verification vehicle; its result must be confirmed from the run
page, not assumed.
