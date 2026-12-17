# Phase 26A — Upstream Review Recovery, Security and Data Integrity Report

## 1. Repository & PR Status

- **Recovery branch:** `fix/security-and-data-integrity` (branched from `integration/stable` `b8c2c58`)
- **Preserved recovery refs:** `backup/phase25-integration-stable` (`b8c2c58`), `backup/phase24d-validated` (`5ad5a0a`), `upstream-pr/fix-active-call-return-navigation`
- **Original upstream base:** `1926cd8` | **Pinned `whatsapp-rust`:** `8d17998` | **Version:** `whatsappRust 0.22.1`
- **Upstream PR `crmne/zapfast#1523`:** Checked via `gh pr view 1523` — currently `CLOSED` (closed at `2026-12-17T14:13:55Z` with a comment explaining that the full fork integration branch was submitted by mistake).
- **Complete deduplicated tracker:** [UPSTREAM_REVIEW_TRACKER.md](UPSTREAM_REVIEW_TRACKER.md)

Note: Earlier validation commits ran before closing docs were written; all CI, lint, test, and release-build results reported below reflect verification after the final source edit (`f9d2a7b`).

---

## 2. Implemented Security, Concurrency & Data Integrity Fixes

### 2.1 Video-call upgrade consent race conditions (`f99b1c9`)

- **Problem:** `Action::AcceptVideoUpgrade` and `DeclineVideoUpgrade` did not carry the call generation or incoming offer identity (`IncomingVideoOffer`), allowing a worker to apply an old click to a newly arrived replacement request. Additional state-machine edge cases existed when camera startup failed, when engine upgrades succeeded close to the UI timeout, after resuming a camera from downgrade, and on history recording (`carried_video`) after downgrade.
- **Fix:**
  - Added monotonic `offer_id` to `calls::IncomingVideoOffer` (`src/calls.rs`) and bound `AcceptVideoUpgrade` and `DeclineVideoUpgrade` across `src/model.rs`, `src/ui/call.rs`, `src/app/calls.rs`, `src/backend.rs`, and `src/backend/worker/calls.rs` to exact `account`, `call_generation`, and `offer_id`.
  - Preserved unanswered offers if local camera initialization fails (`3aa2485`), promoted active engine upgrades instead of timing them out (`601bfc2`), cleared `voice_downgraded` on successful camera resume (`8531ce7`), and tracked `ever_carried_video` separately for call history (`8888a30`).
- **Verification:** `calls::screen_share_tests::accept_video_upgrade_rejects_stale_offer_and_generation_without_mutating_state`, `calls::screen_share_tests::voice_video_upgrade_rejection_timeout_decline_and_downgrade_preserve_voice_call`, and `ui::call::tests::incoming_video_upgrade_actions_carry_call_generation_and_offer_id`.

### 2.2 Cross-account media fencing & View-Once file ownership (`cbcb548`)

- **Problem:** Background asynchronous sends (`send_local_gif`, stickers, GIPHY GIFs, staged uploads) forwarded `Command::Outbound` with `turn: None`, skipping session generation fencing across logout/unlink/account switches. Shared deterministic edit filenames under `edited/` also risked premature deletion during View-Once temp cleanup, and non-provisional archive failures dropped files silently without UI feedback.
- **Fix:**
  - Added `session_generation` (`self.privacy_generation`) across `Command::Outbound`, `Command::ProvisionalStage`, `Command::ProvisionalFailed`, and `Command::StickerMade` in `src/backend.rs`, `src/backend/worker.rs`, `src/backend/worker/stickers.rs`, and `src/backend/worker/blocking.rs`. Stale completions are rejected before archive writes or network transmission.
  - Added `picture_edit::write_unique` (`src/backend/picture_edit.rs`) used by `ApplyPictureEdit` so View-Once temp cleanup never deletes another draft's cropped file.
  - Emitted errors and removed orphaned attempt cache files when `Worker::outbound` rejects a non-provisional attachment at archive persistence.
- **Verification:** `stale_session_media`, `blocked_sticker_completion`, `backend::tests::an_attachment_staged`, `picture_edit::tests::unique_edits_do_not_collide`, and `non_provisional_outbound_archive_failure_reports_error_and_removes_cache_file`.

### 2.3 Pending-send cancellation & unlinked account cleanup (`becfdb3`, `e9269e1`)

- **Problem:** `CancelProvisional` previously only registered flags consulted during local GIF conversion; stickers, GIPHY GIFs, and post-conversion `Outbound` dispatches could still archive and transmit. Read-only group rejections left provisional bubbles active, mixed strips could consume drafts on full provisional capacity, `local_gif::convert_bytes_to_mp4` bypassed shared weighted permits, `ChatCleared` left newer provisional rows behind, and unlinking an account left `provisional_sends` & `InteractionMotion` records consuming slots after relink.
- **Fix:**
  - Replaced `local_gif_cancellations` with `Worker::provisional_cancellations` checked at every asynchronous boundary (`send_sticker`, `send_gif`, `send_local_gif`, `ProvisionalStage`, `ProvisionalFailed`, and `Worker::outbound`).
  - Emitted matching `ProvisionalFailed` on read-only chat rejections, preflighted `App::count_provisional_local_gifs` / `admit_provisional_count` before consuming mixed drafts, cleaned up provisional rows across `ChatCleared`, and routed byte-backed GIF conversions through `local_gif::convert_bytes_to_mp4_admitted`.
  - Added `InteractionMotion::clear_account` (`src/interaction_motion.rs`) and cleared `provisional_sends` plus in-flight worker cancellation state when `LinkStatus::LoggedOut` occurs (`src/app.rs`), preserving sibling accounts.
- **Verification:** `cancel_provisional_prevents_outbound_archive_and_send`, `read_only_chat_fails_provisional`, `mixed_strip_checks_provisional_capacity_before_consuming_draft`, `chat_cleared_removes_newer_provisional_rows_and_resets_paging`, `logout_clears_provisional_sends`, and `interaction_motion::tests`.

### 2.4 History paging integrity across eviction (`ef8bb02`)

- **Problem:** Delayed history page replies arriving after conversation eviction could populate partial windows with missing internal gaps; cursor row deletion skipped same-second messages in SQLite paging; `LoadNewer` failures left `loading_newer` stuck; back trims advanced `gap_after` past existing gaps; `first_row_top` tracked oldest resident rows instead of visible viewport rows; and event-driven trims evicted selected messages.
- **Fix:**
  - Added monotonic per-chat `conversation_generations` on `Account` (`src/account.rs`) and tagged `LoadChat`, `LoadNewer`, `LoadUntil`, `HistoryPage`, `HistoryPageFailed`, `NewerMessages`, `NewerMessagesFailed`, `HistoryUnavailable`, and `WithheldPage` in `src/backend.rs`, `src/backend/worker.rs`, `src/app.rs`, and `src/demo.rs`.
  - Added `Archive::cursor_order_key` fallback in `src/archive.rs`, reset `has_newer` / `gap_after` / `loading_newer` on `ChatCleared`, preserved earlier `gap_after` across back trims, separated `visible_top` from `first_row_top` in `src/ui/conversation.rs`, and passed `protected_message_ids` to event-driven trims.
- **Verification:** `delayed_history_reply_after_eviction_is_ignored`, `newer_messages_failed_releases_loading_flag`, `messages_after_and_before_survive`, `event_driven_trim`, `back_trim_preserves`, and `mid_history_live_tail`.

### 2.5 Upstream sync helper hardening (`6a3db77`)

- **Problem:** `scripts/upstream-sync.sh` stored state under worktree-local `--git-dir`, failed `mv` when removing the final key, suffered `pipefail` `SIGPIPE` truncation on `grep -q` and `git log | head`, returned exit `0` on conflicted `prepare`, and used `--force` during `abort` on dirty worktrees.
- **Fix:** Switched `state_file()` to `--git-common-dir`, fixed empty `state_del()`, removed pipe producers from `grep`/`git log`, made `cmd_prepare` return `5` on conflicts, made `cmd_validate` reject unresolved merges or dirty trees, made `cmd_abort` refuse dirty worktrees unless `--discard` is passed, updated `UPSTREAM.md`, and hardened `scripts/test-upstream-sync.sh` to create upstream commits after cloning.
- **Verification:** `bash scripts/test-upstream-sync.sh` passed all assertions cleanly.

### 2.6 Profile isolation, desktop launcher fallback & screen-share teardown (`f9d2a7b`)

- **Problem:** Isolated test profiles (`scripts/run-test-profile.sh`) still probed/bound fixed legacy TCP port `47120`; `opener::linux::open_detached` returned `Ok(())` without waiting for early exit, skipping fallback launchers and handing over video playback prematurely; `screen::linux` dropped the D-Bus `Connection` after portal setup, called `zbus::blocking` from Tokio in `PipeWireHandle::stop`, lacked timeouts/cancellation on D-Bus portal method calls, and mapped portal response `2` to `PermissionDenied`; `Call::stop_screen_share` awaited signaling before stopping capture and draining `FrameLine`; `handle_call_update` cleared `call_local_frame` during active screen sharing; Auto `proc_ms` included idle condvar wait; RGB->I420 chroma scaling sampled neighbor pixels when downscaling; and four Linux `/proc` measurement tests failed non-Linux compilation.
- **Fix:**
  - Added `paths::is_isolated_profile` (`src/paths.rs`) and `single_instance::{acquire,send}_with_legacy` (`src/single_instance.rs`, `src/main.rs`) to keep isolated profiles off port `47120`.
  - Routed `opener::linux::open_detached` through `open_with_timeout` / `run_commands` (`src/opener.rs`) and moved `Action::OpenFile` and `Action::OpenFolder` off the UI thread (`src/app.rs`), handing over video playback only after launcher verification succeeds.
  - Retained `conn: Connection` across `OpenedPortal`, `PipeWireHandle`, and `watch_portal_closed_async` (`src/screen/linux.rs`), replaced `zbus::blocking` with async teardown + `ScreenSource::signal_stop` + `tokio::task::spawn_blocking` join for stale worker completions (`src/screen.rs`, `src/backend/worker/calls.rs`), added 15 s cancel-aware `select!` timeouts on portal calls, and mapped response code `2` to `ScreenError::Portal`.
  - Reordered `Call::stop_screen_share` (`src/calls.rs`) to stop capture, revoke ownership, and drain `FrameLine` before awaiting `handle.stop_screen_share()`, checked `screen_running()` / `source.is_ended()` before signaling `start_screen_share`, preserved `call_local_frame` while `screen_sharing` is true (`src/app/calls.rs`), measured conversion (`scratch.last_convert_duration`) + encode time without frame waits, fixed `chroma_src_x1`, added bounded test receives, and gated all 4 Linux `/proc` measurement tests with `#[cfg(target_os = "linux")]`.
- **Verification:** `paths::tests::isolated_profile_detection_catches_test_env_and_xdg_overrides`, `single_instance::tests::non_legacy_mode_keeps_isolated_profile_off_legacy_port`, `opener::tests::failing_first_launcher_falls_back_to_next_launcher`, `app::tests::external_open_outcomes_defer_video_handover_until_launcher_succeeds`, `screen::linux::tests`, `backend::worker::calls::tests` (28 passed), and `calls::screen_share_tests`.

---

## 3. Verification Summary

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Passed (exit `0`) |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | Passed (`0` errors, `0` warnings) |
| `cargo test --locked --all-targets --all-features` | Passed: `3,060` passed, `0` failed, `36` ignored (`3,028` lib + `22` main + `1` macos_menu_labels + `2` packaging_macos + `2` presence + `3` translation_sources + `2` update_flags) |
| `bash scripts/test-upstream-sync.sh` | Passed (`ALL upstream-sync tests passed`) |
| `python3 .github/scripts/check-dependency-sources.py` | Passed (exit `0`) |
| `python3 .github/scripts/check-review-evidence.py` | Passed (exit `0`) |
| `cargo build --release --locked` (non-demo) | Passed (exit `0`, `87,313,856` bytes; 1 unused-code warning on test-only `src/backend/picture_edit.rs:83` `write`) |
| `bash scripts/run-test-profile.sh --dry-run` | Passed (`whatsappRust 0.22.1`, rev `f9d2a7b`, isolated profile intact) |

No automated run accessed private accounts, initiated live calls, captured the desktop, or modified global KDE/Qt/system settings.

---

## 4. Remaining Deferred Work

- **Phase 26B:** UI/media polish & minor findings (appearance serde/override/scope polish, off-UI-thread attachment metadata sniffing, minor status/local_gif/call-row fixes, and relative doc/contributing cleanup) tracked in [UPSTREAM_REVIEW_TRACKER.md](UPSTREAM_REVIEW_TRACKER.md#3-deferred-to-phase-26b--ui-polish-media-edge-cases-logging--doc-hygiene).
- **Phase 26C:** CI packaging, Windows WiX GUIDs/payload names, macOS bundle/DMG workflow alignment, Flatpak/Arch/Homebrew/RPM fixes, `flake.nix` + `nix/home-manager.nix` updates, and upstream-PR `assets/i18n/POTFILES` hygiene tracked in [UPSTREAM_REVIEW_TRACKER.md](UPSTREAM_REVIEW_TRACKER.md#1-pr-scope--ci-workflow-failures).

---

## 5. Maintainer Launch Command

```sh
scripts/run-test-profile.sh
```

Target binary: `target/release/whatsappRust` (`87,313,856` bytes, no live `whatsappRust` process active during build/verification). Profile root `~/.local/share/whatsappRust-test-profile/default` was preserved untouched.
