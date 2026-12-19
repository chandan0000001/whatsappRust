# Phase 26D Completion Report: Final Validation, GitHub Publication and Focused Upstream Contributions

- **Branch:** `fix/security-and-data-integrity`
- **HEAD at audit start:** `5820dbc` (Phase 26C completion commit), working tree clean
- **Publication status:** Pushed to origin on maintainer instruction after the initial hold (section 9). Hosted CI was then triggered; all jobs are blocked by a GitHub account billing lock (section 9).

## 1. Repository and Git integrity audit

Verified directly, not assumed:

- Current branch is `fix/security-and-data-integrity`; `git status` clean at audit start.
- `backup/phase25-integration-stable` is `b8c2c58`, identical to `integration/stable`, unchanged.
- Ancestry confirmed with `git merge-base --is-ancestor`:
  - Phase 26B implementation revision `35f398d` is an ancestor of `b7c1532` (the 26B fmt-only commit on top of it). They are different commits: `35f398d` is the last substantive 26B code commit and `1717985`/`b7c1532` are its documentation and formatting follow-ups. The 26B report's "final Rust implementation revision `35f398d`" is accurate.
  - `b7c1532` (26C base) is an ancestor of `5820dbc` (26C head), which is an ancestor of current HEAD. The 26C chain is `920d095`, `1d5cedb`, `a5fba54`, `ee88740`, `dd74819`, `a9be35f`, `5217a73`, `5820dbc`, in order, with no unrelated commits interleaved.
  - 26A implementation commits (`6a3db77` through `f99b1c9`, `8c8ce30`) and 26B commits (`e6ab04a` through `35f398d`) are all present in linear history below `b7c1532`.
  - No merge commits in the recovery range. `git log upstream/main..HEAD` is 97 commits (fork identity/features plus 26A/26B/26C), which is exactly why the full branch must never go upstream (PR #1523 lesson).
- Remotes: `origin` is `git@github.com:chandan0000001/whatsappRust.git` (push allowed), `upstream` is `https://github.com/crmne/zapfast.git` with pushurl `no_push`.

## 2. Final validation results

Evidence read first: `SECURITY_AND_DATA_INTEGRITY_REPORT.md` (26A), `PHASE_26B_COMPLETION_REPORT.md`, `PHASE_26C_COMPLETION_REPORT.md`, `UPSTREAM_REVIEW_TRACKER.md`, `INTERACTIVE_TESTING_REPORT.md` (maintainer checklist document; its account-dependent items remain maintainer-pending by design).

| Check | Result in this environment |
|---|---|
| `cargo fmt --all --check` | **Passed** (exit 0, no diff) |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | **Blocked**: bindgen cannot find `libclang` (see below). Not a pass |
| `cargo test --locked --all-targets --all-features` | **Blocked**: same libclang failure at build time, before any test runs. Not a pass |
| `cargo build --release --locked` | **Blocked**: same libclang failure cannot rebuild here. The prebuilt `target/release/whatsappRust` (built 2026-12-17 in the maintainer environment, version `whatsappRust 0.22.1`) was used for smoke testing |
| `bash packaging/test-install-user.sh` | **Passed** |
| `desktop-file-validate` on the app-id desktop entry | **Passed** |
| `python3 .github/scripts/check-review-evidence.py` | **Passed** |
| `python3 .github/scripts/check-dependency-sources.py` | **Passed** (no violations reported) |

### The missing libclang investigation

`cargo test` fails in bindgen with: `Unable to find libclang: "couldn't find any valid shared libraries matching: ['libclang.so', ...]"`. Root cause on this Arch machine: the `llvm` package (23.1.7) is installed but Arch splits `libclang` into the separate `clang` package, which is not installed (`pacman -Q clang` finds nothing, no `libclang.so*` anywhere under `/usr/lib`). `mise`/`mbx` are also absent, and `sudo` requires a password in this session, so the package cannot be installed non-interactively. Fix for the maintainer: `sudo pacman -S clang` (or install the `mise` toolchain), then rerun clippy, test (including `translation_sources`, blocked the same way in 26C), and release build. Note the 26B report records all of these passing on 2026-12-17 in an environment that had the toolchain; 26C changed no Rust code, and 26D changed none either, so those results still describe the same Rust sources (`35f398d` plus formatting).

## 3. Linux smoke test (isolated profile)

Fresh profile `phase26d-smoke` under `~/.local/share/whatsappRust-test-profile/phase26d-smoke` (the existing maintainer `default` test profile was not touched, and the daily profile was never accessed: `~/.local/state/whatsapprust` and `~/.config/whatsapprust` do not exist before or after).

| Item | Result |
|---|---|
| Application launches | **Passed**: stayed alive for the full 15 s first run and 10 s second run (killed by `timeout`, exit 124, no early exit) |
| Profile isolation | **Passed**: config/state/cache/runtime all created only inside the smoke profile; daily dirs still absent afterwards |
| Settings persist after restart | **Passed**: first run wrote `config/whatsapprust/settings.json` (48 keys, version 1) plus `accounts.json`; second run started normally and the file still parses with the same 48 keys |
| Log identity | **Passed**: log is `state/whatsapprust/whatsappRust.log` and its lines carry the `whatsapprust::` target (for example `whatsapprust::backend::worker`), confirming the 26B-BRAND-01 log-filter fix in the shipped binary |
| Crash or deadlock | **None observed** in 25 s across two runs; no panic lines in the log |
| Chat history, media, GIF/stickers, call and screen-share controls | **Not tested**: needs a linked account and interactive use, and the release binary has no `demo` feature. Use `docs/validation/LIVE_ACCOUNT_CHECKLIST.md` with `scripts/run-test-profile.sh` for the maintainer pass; do not link an account from automation |

## 4. Cross-platform validation matrix

Static validation was done in 26C and repeated where cheap in 26D. Real platform builds remain for CI runners.

| Platform | Already passed | Still unverified | Required to verify (exact command/workflow) | Expected result |
|---|---|---|---|---|
| Fedora/Linux | YAML/spec reference checks (26C); desktop entry validates | RPM build and install | `rpmbuild -bs` plus install in a Fedora container, or the `packaging` workflow installation job | Package installs, binary at `whatsapprust`, app-id desktop entry present |
| Nix | Textual path/alias audit (26C) | Flake eval, package build, Home Manager eval | `nix flake check --no-build` and `nix build .#default` (the `nix` job in `ci.yml`); Home Manager: evaluate a config with `programs.whatsapprust.enable = true` | Build produces `bin/whatsappRust`; Darwin build produces `whatsappRust.app` |
| Windows | WiX XML well-formed, 6 unique GUIDs, staging names aligned (26C) | WiX build, installer install/upgrade/uninstall test | `windows-installer` job in `packaging.yml` on a `windows-latest` runner (`pwsh packaging/windows/test-installer.ps1`) | MSI builds; test passes installs, takeover, update, uninstall cases |
| macOS | Plists parse, `bash -n` scripts, workflow names aligned (26C) | Bundle build, universal binary, DMG and notarization verify | The `test` job macOS smoke test in `ci.yml` (push to `main` runs it, PRs are Linux-only) and the `macos` job in `release.yml` at tag time | `target/debug/whatsappRust` demo screenshot produced; DMG passes `verify.sh` |
| Flatpak | Manifests parse, app-id/command correct (26C/26D) | Manifest build from source and bundle build | `flatpak.yml` workflow (push/PR) builds from source; release `flatpak` job builds the bundle | `whatsappRust-test-x86_64.flatpak` and release bundle build |
| Arch | `bash -n` on all PKGBUILD templates (26C) | `makepkg` build (needs substituted templates and network sources) | Generate recipes after a release exists (`native-packages stage`), then `makepkg -f` in a clean Arch container | Package builds and installs `/usr/bin/whatsappRust` |
| RPM | Spec references exist, no dangling bridge (26C) | Source RPM build | As Fedora row above | Binary and app-id desktop install cleanly |
| Homebrew | Token lowercase, tap path consistent (26C) | Formula syntax and download | `brew audit`/`brew install --cask whatsapprust` on a Mac with a published DMG (tap does not exist yet, see section 5 risks) | Cask installs `whatsappRust.app` |

GitHub Actions can run the Windows, macOS, Nix and Flatpak rows once this branch is pushed and either opened as a PR against the fork's own `main` or allowed to trigger `push`/`pull_request` workflows. No publishing job needs enabling for validation: `packaging.yml` PR runs never publish, and `release.yml` only runs on tags.

## 5. GitHub origin publication

Preflight done in 26D: `git fetch origin` and `git fetch upstream` completed; `git ls-remote origin refs/heads/fix/security-and-data-integrity` is empty, so **the recovery branch does not exist on origin**. There is no divergence to resolve and no force-push would ever be needed. `upstream/main` is still `1926cd8` after fetching.

**Proposed command (awaiting maintainer approval, not yet run):**

```sh
git push origin fix/security-and-data-integrity
```

Destination: `git@github.com:chandan0000001/whatsappRust.git`, new branch `fix/security-and-data-integrity` at `5820dbc` plus the 26D documentation commits. This creates no release, enables no publishing, and does not touch `main`, `integration/stable`, or upstream. After approval and a successful push, a natural follow-up is a fork-internal pull request from `fix/security-and-data-integrity` into the fork's integration line, which would also trigger the Linux PR CI described in section 4.

## 6. Focused upstream contribution candidates

Guardrails applied: no fork branding, package identities, fork docs, publishing destinations, personal credits, or recovery reports; `assets/i18n/` untouched on any candidate branch (see `UPSTREAM.md`).

**Already prepared (verified in 26D):** `upstream-pr/fix-active-call-return-navigation` at `6f88ff9` sits directly on current `upstream/main` (`1926cd8`), one commit, three files (`src/app/calls.rs`, `src/demo.rs`, `src/ui/call.rs`, +347/−41). It already exists on origin. Suggested PR description when the maintainer approves submission: returning to the Chats list during an active call lost the way back to the call screen; the fix keeps active-call navigation reachable from the chat view and adds demo coverage. It needs a fresh test run (blocked here by libclang) before submission.

**Candidates confirmed absent upstream** (searched `upstream/main` for `offer_id`, `session_generation`, `provisional_cancellations`: no matches), ranked by independence:

1. **Bind video-upgrade approval to the original offer (26A-CALL-01/02, `f99b1c9`).** Bug: Accept on a voice-to-video upgrade carried no generation or offer identity, so a replacement offer could be silently accepted with camera activation. Fix: monotonic `offer_id` bound through action, model and worker, with stale-offer regression tests. Cherry-pick simulation (`git merge-tree --merge-base=<parent> upstream/main f99b1c9`) **conflicts** in `src/app.rs` and `src/app/calls.rs`, so this needs manual patch reproduction, not a cherry-pick.
2. **Reject media completions from stale account sessions (26A-XACCT-01, `cbcb548`).** Background media tasks bypassed session fencing across logout/relink. Simulation conflicts in `src/backend.rs` and `src/backend/worker.rs`; manual reproduction needed.
3. **Honor provisional cancellation before transmission (26A-CANCEL-01, `becfdb3`).** Cancelled stickers/GIFs could still be archived and sent. Simulation conflicts in `src/app.rs`, `src/backend/local_gif.rs`, `src/backend/worker.rs`; manual reproduction needed. Candidates 2 and 3 overlap in the same worker functions and should be prepared as one careful pass, or sequentially with tests between.
4. **Call-control wrapping, screen-share sender cleanup, memfd `mapoffset` (26B-CALL-01/SCRN-01, `39182b8`).** Three smaller independent fixes in one fork commit; simulation conflicts in `src/calls.rs`, `src/screen/linux.rs`, `src/ui/call.rs`. The memfd change is the most self-contained and could go first on its own.

Next step for each candidate, when the maintainer approves preparing it: create `upstream-pr/<topic>` from `upstream/main`, reproduce the minimal patch by hand (preserving upstream `zapfast` strings), run `cargo test` for the named regression tests where the toolchain exists, inspect the full diff against upstream, and only then discuss opening a focused draft PR. No upstream PR has been created in 26D, and none will be without explicit maintainer approval.

## 7. Remaining maintainer actions

1. Approve (or decline) the exact push in section 5.
2. Install `clang` (or the `mise` toolchain) locally, then rerun: `cargo clippy --locked --all-targets --all-features -- -D warnings`, `cargo test --locked --all-targets --all-features`, `cargo build --release --locked`.
3. Run the account-dependent checklist in `docs/validation/LIVE_ACCOUNT_CHECKLIST.md` under `scripts/run-test-profile.sh` (history load, media, GIF/stickers, calls, screen sharing).
4. After pushing, let the fork's CI run the Windows/macOS/Nix/Flatpak rows in section 4 (open a fork-internal PR if PR-triggered Linux CI plus `workflow_dispatch` runs are preferred over waiting for `main`).
5. Decide which upstream candidates in section 6 to prepare first, and approve any actual upstream PR submission separately.
6. Before ever enabling fork publishing: create fork-owned Homebrew tap and AUR repositories (they do not exist yet), repoint `native-packages.yaml` destinations, and set up fork signing; until then the upstream destinations in that file stay gated off.

## 8. Exact unverified tests and risks

- Rust clippy, full test suite (including `tests/translation_sources.rs` and `tests/packaging_macos.rs`), and release rebuild: blocked by missing `libclang` in this environment (section 2). The same Rust sources passed all of these in the maintainer environment at 26B (`35f398d`).
- Nix, Windows, macOS, Flatpak, Arch, RPM and Homebrew platform builds: corrected in 26C, still unverified until runners execute them (section 4).
- Live account behaviour (linking, history sync, calls): not exercised by automation in 26D by design.
- Risk if the maintainer pushes and tags without CI: a tag would run the full release pipeline (including signing/publishing gates) for the first time on the fork; do not tag until section 4 rows have passed on runners.
- Risk in upstream preparation: all simulated cherry-picks conflict, so upstream candidates must be reproduced patch-by-patch and retested; a blind cherry-pick would drag fork identity strings into upstream files.

## 9. Addendum: hosted-runner CI attempt (2026-12-17)

Acting on the maintainer instruction to handle cross-platform verification through GitHub Actions hosted runners (the maintainer has no Windows or macOS hardware; Arch Linux is the verified local platform):

1. **Origin push executed**: `git push origin fix/security-and-data-integrity` created the branch on `chandan0000001/whatsappRust` (new branch, no force, no release, nothing to upstream).
2. **Workflow dispatch initially unavailable**: `gh workflow run` returned 404 ("workflow not found on the default branch") because this fork had zero registered workflows and zero runs before today. Dispatch to `crmne/zapfast` without `--repo` correctly failed with 403 and touched nothing upstream.
3. **Fork-internal PR opened to register and trigger CI**: PR #1 (`fix/security-and-data-integrity` into `integration/stable`, https://github.com/chandan0000001/whatsappRust/pull/1). This registered the workflows (CI, Flatpak, Packaging, Policy now show active) and triggered four pull_request runs.
4. **All jobs blocked by account billing lock.** Every job failed in 3-9 seconds without starting, with the identical annotation: "The job was not started because your account is locked due to a billing issue."

| Workflow | Run | URL | Jobs attempted | Result |
|---|---|---|---|---|
| CI | 50108618252 | https://github.com/chandan0000001/whatsappRust/actions/runs/50108618252 | quality, test (ubuntu-latest), Nix package (x86_64-linux), Dependency advisories | Blocked (billing lock) |
| Packaging | 50108619507 | https://github.com/chandan0000001/whatsappRust/actions/runs/50108619507 | Windows installer, User installer, packaging/configuration | Blocked (billing lock) |
| Flatpak | 50108618125 | https://github.com/chandan0000001/whatsappRust/actions/runs/50108618125 | source build job | Blocked (billing lock) |
| Policy | 50108618149 | https://github.com/chandan0000001/whatsappRust/actions/runs/50108618149 | policy check | Blocked (billing lock) |

No existing workflow files were changed for this; the shipped `ci.yml`, `packaging.yml` and `flatpak.yml` already contained the Windows, macOS, Nix and Flatpak jobs. Note the CI matrix logic: pull_request runs are Linux-only by design (runner budget), so after the billing lock is cleared the full Windows/macOS matrix needs either a push to the fork's `main` or a `workflow_dispatch` on the recovery branch (dispatch should work now that workflows are registered):

```sh
gh workflow run ci.yml --repo chandan0000001/whatsappRust --ref fix/security-and-data-integrity
gh workflow run flatpak.yml --repo chandan0000001/whatsappRust --ref fix/security-and-data-integrity
gh workflow run packaging.yml --repo chandan0000001/whatsappRust --ref fix/security-and-data-integrity -f publish=false -f version=""
# or simply rerun the PR runs after billing is fixed:
gh run rerun 50108618252 --repo chandan0000001/whatsappRust
```

The `release.yml` workflow (tags only, signing and publishing) was deliberately not triggered. No paid external CI was used. No artifacts were produced because no job started.

### Verification classification after this attempt

- **Verified on Arch Linux** (maintainer environment, plus 26D smoke test): application runs, isolated profile, settings persistence, packaging scripts pass.
- **Build verified on Windows/macOS**: NO. No Windows or macOS job has run yet (blocked, above). Compilation success must not be claimed.
- **Packaging verified on Windows/macOS**: NO. WiX/MSI, bundle and DMG remain unverified until the blocked jobs run.
- **Runtime verified on Windows/macOS**: NO, and compilation alone would not establish it. GUI launch, camera, microphone, D-Bus and screen-sharing on those platforms remain unverified until interactive testing exists there; hosted runners can at most cover the demo smoke steps already encoded in `ci.yml`.

### Required maintainer action to unblock

Resolve the GitHub account billing lock for `chandan0000001` (GitHub Settings, Billing and plans: outstanding balance or payment method). This cannot be done from the repository or by an agent. Immediately after clearing it, rerun the four runs above or dispatch `ci.yml` as shown, then update this section with job results, runner images and artifact names.

## 10. Addendum: Azure dropped, AppVeyor and Cirrus CI prepared (2026-12-17)

The maintainer attempted the Azure free-account signup and stopped at its payment-information step: Microsoft requires a Visa or Mastercard to create the account. The maintainer has no credit card, so Azure Pipelines is dropped as an option. No card details were entered anywhere, and no prepaid or borrowed card should be used for this.

Next providers prepared in the repository instead, both free for open-source projects and both signing up with GitHub only (no card expected; if either ever asks for a card, stop and report it):

- `appveyor.yml` (Windows): Visual Studio 2022 image, installs the pinned Rust 1.98.0 toolchain from `rust-toolchain.toml`, runs `cargo fmt --check` and `cargo build --release --locked`, then builds the MSI directly with WiX 5 (`wix build packaging/windows/whatsappRust.wxs ...`) and uploads the exe and MSI as build artifacts. AppVeyor's published limit is a 60-minute quota per job on all plans with 1 concurrent job on the free plan, so the full cargo test suite is intentionally not in the first configuration; it can be added once caching makes it fit. Full clippy and tests remain with the GitHub workflows once that billing lock clears.
- `.cirrus.yml` (macOS): Cirrus CI macOS instance, same Rust toolchain, `cargo fmt --check`, release build, then `packaging/macos/bundle.sh` and structural checks on the produced `whatsappRust.app` (executable, icon, `lipo -info`, and `Info.plist` bundle id, executable name and microphone description via `plistlib`). Ad-hoc signature only, as `bundle.sh` already does without a Developer ID; no notarization credentials exist or are invented.

Both files parse as YAML. Neither has run anywhere yet: they need the maintainer to sign in at `appveyor.com` and `cirrus-ci.com` with GitHub and enable this repository, after which the first runs will confirm or correct details such as exact image availability. Until those runs pass, Windows and macOS build and packaging remain **unverified**, and runtime on those platforms remains unverified regardless of compilation.

## 11. Addendum: ownership transferred, real CI results (2026-12-18)

The repository was transferred from `chandan0000001/whatsappRust` to the
`chandanpersonal01` organization (created by the maintainer from the original
account; transfer accepted there, PR #1 and all branches migrated, verified
via API: owner `chandanpersonal01`, public). Billing evidence from the
original account showed $0 owed and no paid subscriptions, so the earlier
"account locked due to a billing issue" annotation was not a debt. Under the
organization, jobs execute normally.

Fixes sent to PR #1 (`fix/security-and-data-integrity`, commits `e1d78f0`,
`a917dd9`, `f059a4a`):

- `paths` test: XDG assertions gated to `cfg(all(unix, not(target_os =
  "macos")))`, matching `is_isolated_profile_from`. This one test was the
  only failure on macOS and Nix-Darwin, and one of three on Windows.
- Windows `focus_trace` cropper tests: `focus_stop` now waits (bounded,
  120 frames) until the staged-file inspection thread has drawn the Edit
  control, instead of assuming 3 settle frames suffice on a slow runner.
- Packaging PR fixture: the shared packaging workflow downloaded upstream's
  v0.13.1 assets (`zapfast-*`), which can never match this fork's
  `whatsappRust-*` asset names (404). PR and push runs now pass no version
  (configuration validation only; Windows installer and user installer jobs
  still run for real), installation/AppImage jobs are gated on an explicit
  version, and `release.repository` is the fork owner
  `chandanpersonal01/whatsappRust` for future real releases.
- Removed dead AppVeyor, Cirrus and GitLab configs (AppVeyor: four runs died
  at its hard 60-minute quota mid-compile; Cirrus: unreachable from India;
  GitLab: credit-card identity verification, which the maintainer cannot
  provide).

Verified results (GitHub hosted runners, organization owner):

| Run | Jobs | Result |
|---|---|---|
| PR CI 50355912459 | quality, advisories, ubuntu tests, Nix x86_64-linux | **All passed** |
| PR Packaging 50355913709 | Windows installer (WiX MSI build plus install/update/uninstall test), user installer, configuration | **All passed** |
| PR Flatpak 50355912465 | source manifest build | **Passed** |
| PR Policy 50355912460 | policy check | **Passed** |
| Dispatch CI 50354379467 (`a917dd9`) | quality, advisories, Debian 12 compile, Windows ARM64 compile, Ubuntu tests, **Windows tests (41m23s, paths and focus fixes included)**, Nix x86_64-linux, Nix aarch64-linux | **All passed** |
| Dispatch CI 50354379467 | macOS tests, Nix aarch64-darwin | **Not executed**: "job was not acquired by Runner of type hosted" (macOS runner capacity). Their previous completed runs (50233625839) failed only the now-fixed paths test; a failed-jobs rerun was started to obtain clean macOS execution. |

Classification after this addendum: Linux build and tests verified on hosted
Ubuntu, Debian 12, Nix Linux (x86_64 and aarch64) and Flatpak. Windows build
verified (tests, ARM64 compile, MSI packaging and installer behaviour on
`windows-latest`). macOS execution verified in run 50233625839 except the
paths test fixed since; clean macOS pass pending the rerun above. Runtime on
Windows and macOS (GUI, camera, microphone, D-Bus, screen sharing) remains
unverified by compilation alone.

