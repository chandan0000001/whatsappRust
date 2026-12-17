# Phase 26B Completion Report — Application Reliability, UI/Media Polish & Remaining Review Findings

- **Branch:** `fix/security-and-data-integrity`
- **Base / Recovery Preservation:** `integration/stable` (`b8c2c58`), preserved untouched at `backup/phase25-integration-stable` (`b8c2c58`)
- **Final Rust Implementation Revision:** `35f398d`
- **Scope Completed:** All seven Phase 26B categories from [UPSTREAM_REVIEW_TRACKER.md](UPSTREAM_REVIEW_TRACKER.md) Section 3 (`26B-UI-01`, `26B-MEDIA-01`, `26B-CONV-01`, `26B-CALL-01`, `26B-SCRN-01`, `26B-STATUS-01`, `26B-BRAND-01`), without modifying `backup/phase25-integration-stable`, pushing to remotes, or executing Phase 26C/26D packaging tasks.

---

## 1. Fixes Implemented by Category

### `26B-UI-01` — Chat Appearance & Settings Integrity (`e6ab04a`)
- Switched `ChatBackground` in [src/chat_theme.rs](../../src/chat_theme.rs) to internally tagged serde (`tag = "kind", content = "value"`) so `Solid([u8; 3])`, `Image(PathBuf)`, `Pattern`, and `Theme` round-trip cleanly through JSON settings.
- Changed `ChatAppearance::{density, background}` to `Option<ChatDensity>` and `Option<ChatBackground>` (`None` = unset / inherit from `All chats`) with `effective_density()` / `effective_background()`, fixed per-chat `editing()` in [src/ui/chat_appearance.rs](../../src/ui/chat_appearance.rs) to preserve stored overrides cleanly with explicit per-field `Reset` controls, and localized appearance labels.
- Added lenient deserialization (`deserialize_chat_appearance_lenient`, `deserialize_chat_overrides_lenient`) plus legacy `wallpaper_image` migration when `chat_appearance` is absent in [src/settings.rs](../../src/settings.rs).
- Scoped per-chat custom image import/removal via `wallpaper::{import_for_chat, remove_for_chat}`, `Action::{PickChatWallpaperImage, RemoveChatWallpaperImage}`, `Command::{PickWallpaperImage, RemoveWallpaperImage}`, and `Event::WallpaperImagePicked { chat, result }` in [src/wallpaper.rs](../../src/wallpaper.rs), [src/model.rs](../../src/model.rs), [src/backend.rs](../../src/backend.rs), [src/backend/worker.rs](../../src/backend/worker.rs), and [src/app.rs](../../src/app.rs) so editing one chat never mutates global account defaults.
- Fixed `App::global_chat_palette()` in [src/app.rs](../../src/app.rs) and [src/ui/settings.rs](../../src/ui/settings.rs) so Paper (light theme) resolves the light wallpaper palette slot even when the application palette is dark.
- Confirmed `doodles_allowed` on `ChatBackground::Solid` intentionally preserves the Phase 24B behaviour verified by existing unit tests (`global_wallpaper_preview_uses_global_appearance_not_open_chat`).

### `26B-MEDIA-01` — Attachment Handling & Media Reliability (`647ea66`, `35f398d`)
- Moved attachment content sniffing and file classification off the UI thread (`Command::PickFiles` -> `PickedClassified`, `App::queue_media_inspections` / `drain_media_inspections`), and prevented failed background thread spawns from caching empty failures in [src/ui/attachment_preview.rs](../../src/ui/attachment_preview.rs).
- Keyed `Staged::sniffed` by `PathBuf` (`Option<(PathBuf, Option<SniffedMedia>)>`) in [src/app.rs](../../src/app.rs) so replacing a staged item path immediately invalidates stale sniff results.
- Recorded `app.video.saw(&video_key)` on active staged video preview rendering and set `video_chat` / `video_status` ownership in `Action::ToggleStagedVideo`, while clearing previews and playback state across all removed attachments in `Action::SendPending`.
- Expanded MP4 `ftyp` inspection in [src/upload_limits.rs](../../src/upload_limits.rs) to accept compatible ISO BMFF brands (such as `iso6` with compatible `isom`, keeping QuickTime `qt  ` excluded), routed audio-only `.m4a`/MP4 containers as `SniffedMedia::Audio`, preserved the stricter 16 MiB inline limit for `.gif` files unless sniffed as another image/video format (`is_gif_path_or_magic`), and enforced `UploadLimit::InlineGif` explicitly inside `Worker::send_local_gif`.
- Added post-encode cancellation checks (`check_active`), removed the 5 s frame delay cap in [src/backend/local_gif.rs](../../src/backend/local_gif.rs), and fixed `UploadTaskError::from_local_gif` so `LocalGifError::OutputTooLarge` emits the dedicated non-retryable converted-GIF error message instead of reopening missing paths.

### `26B-CONV-01` — Conversation & Animation Correctness (`2a85fea`)
- Marked provisional `Refusal::QuoteUnavailable` and `Refusal::UnsupportedViewOnce` failures non-retryable across `send_sticker`, `send_gif`, and `send_local_gif` in [src/backend/worker.rs](../../src/backend/worker.rs).
- Guarded shared video auto-download and click/double-click fallback branches in [src/ui/conversation.rs](../../src/ui/conversation.rs) with `!view.is_provisional(&message.id)`.
- Added `failed_delivery_hint` in [src/ui/conversation.rs](../../src/ui/conversation.rs) so retryable provisional failures surface an actionable Retry hint while non-retryable / ordinary failed messages retain the non-retry notice.
- Added release generation tracking to `animation::Inbox` in [src/animation.rs](../../src/animation.rs) so late worker decodes finishing after `animation::release` are dropped cleanly.
- Removed the `0.15 s` lower clamp in `interaction_motion::sample_autoplay` ([src/interaction_motion.rs](../../src/interaction_motion.rs)) so sub-150 ms animated loops stop after one loop.
- Switched demo tour outgoing ID generation in [src/demo/tour/session.rs](../../src/demo/tour/session.rs) to a monotonic maximum sequence so provisional in-place replacement cannot collide with subsequent tour messages.

### `26B-CALL-01` — Call Interface & Screen-Sharing Decoder Cleanup (`39182b8`)
- Added `controls_height` and responsive `controls` layout in [src/ui/call.rs](../../src/ui/call.rs) to measure and stack the `Switch to voice` button cleanly above circular controls on narrow viewports so `Hang up` is not clipped, and updated the camera control tooltip to `Switch to camera` when screen sharing is active.
- Extended `src/ui/call.rs` unit tests to verify rendered AccessKit labels (`Share screen` Linux visibility on group video calls only, `Switch to camera`, and unclipped narrow-window `Switch to voice` + `Hang up` bounds).
- Synchronized `pipe.set_screen_share_senders(roster.screen_sharing.clone())` in [src/calls.rs](../../src/calls.rs) whenever group roster updates drop participants (`CallAction::GroupUpdate`, `CallEvent::GroupUpdated`) or when a participant's video stops (`CallEvent::PeerVideoStateChanged`).

### `26B-SCRN-01` — Linux PipeWire `MemFd` Offset Mapping (`39182b8`)
- Updated `DataType::MemFd` handling and `map_memfd_slice` in [src/screen/linux.rs](../../src/screen/linux.rs) to read `spa_data.mapoffset`, align `mapoffset + chunk_offset` down to `_SC_PAGESIZE` for `libc::mmap`, validate `fstat` backing bounds to prevent overreads/SIGBUS, and slice the exact frame bytes.

### `26B-STATUS-01` — Status Reupload, Sticker Cooldown, Contact Merge & Cache Retries (`5c2ca98`)
- Extracted `classify_reupload_result` in [src/backend/worker.rs](../../src/backend/worker.rs) so `MediaReuploadError::Timeout`, `GeneralError`, and transient failures stay retryable instead of being reported as permanent `"No longer available on WhatsApp's servers"` (reserved for `NotFound`, `DecryptionError`, and HTTP 404/410 rejections).
- Separated `favorite_sticker_noref:{hash}` (15-minute cooldown cleared automatically when download references arrive) from the 7-day `favorite_sticker_gone:{hash}` cooldown (server 403/404/410) in [src/backend/worker/stickers.rs](../../src/backend/worker/stickers.rs).
- Selected `(full_name, first_name)` atomically from the same winning record during LID/PN merges in `Archive::put_lid` ([src/archive.rs](../../src/archive.rs)) and `Worker::learn_lid` ([src/backend/worker.rs](../../src/backend/worker.rs)).
- Pruned resolved or permanently failed IDs from `status_videos_asked` on `Event::Statuses`, cleared stale `image_cache` textures on `Action::RetryStatusMedia`, and refetched missing cached status files cleanly in [src/app.rs](../../src/app.rs).

### `26B-BRAND-01` — Branding Paths, Logging, Dialogs & Documentation Hygiene (`e02c23e`)
- Updated [build.rs](../../build.rs) via `emit_git_ref_watch` so missing `refs/remotes/upstream/main` watches its nearest existing git ancestor directory cleanly.
- Fixed the Omarchy hook target directory in [contrib/omarchy/whatsappRust-theme](../../contrib/omarchy/whatsappRust-theme), [docs/IDENTITY.md](../../docs/IDENTITY.md), and [src/theme.rs](../../src/theme.rs) to lowercase `whatsapprust/themes`, matching Linux XDG `ProjectDirs` paths.
- Updated `default_log_filter` in [src/main.rs](../../src/main.rs) from `zapfast=...` to `whatsapprust=...` so default info and `--verbose` debug logs record application diagnostics cleanly.
- Added `ZAPFAST_GIPHY_KEY` build-time fallback between `WHATSAPPRUST_GIPHY_KEY` and `FASTSAPP_GIPHY_KEY` in [src/settings.rs](../../src/settings.rs).
- Updated [src/ui/about.rs](../../src/ui/about.rs) so the Upstream row displays `(ZapFast)` without attributing the fork's `VERSION`, wrapped `about::dialog` in a vertical `ScrollArea` for `400x300` minimum windows, and replaced the source-grep test with a headless UI rendering test asserting no `Action::OpenUrl` without a click.
- Clarified legacy linked-device names (`ZapFast` / `FastsApp`) in `confirm_start_over` ([src/ui/dialogs.rs](../../src/ui/dialogs.rs)).
- Updated [scripts/minimized-soak.py](../../scripts/minimized-soak.py) to save child stdout to `soak2-stdout.log` and exit with status `1` on D-Bus/KWin or unexpected child failures.
- Replaced remaining workspace `file:///home/chandan/...`, machine-local artifact paths, unquoted `RUSTDOCFLAGS`, and machine-specific directory commands across `docs/validation/`.

---

## 2. Verification Results (After Final Code Commit `35f398d`)

| Check | Outcome | Details |
|---|---|---|
| `cargo fmt --all --check` | **PASSED** | Exit `0` |
| `cargo clippy --locked --all-targets --all-features -- -D warnings` | **PASSED** | Exit `0`, zero warnings across all targets/features |
| `cargo test --locked --all-targets --all-features` | **PASSED** | **3,078 passed, 0 failed, 36 ignored** (`src/lib.rs`: 3,045 passed / 36 ignored; `src/main.rs`: 23 passed; `tests/macos_menu_labels.rs`: 1; `tests/packaging_macos.rs`: 2; `tests/presence.rs`: 2; `tests/translation_sources.rs`: 3; `tests/update_flags.rs`: 2; `macos_menu.rs` & `aec_replay.rs`: 0 tests) |
| `cargo build --release --locked` (non-demo) | **PASSED** | `target/release/whatsappRust` (`87,405,504` bytes) |
| `python3 .github/scripts/check-review-evidence.py` | **PASSED** | Exit `0` |

## 3. Environment Limitations & Deferred Work

- Hardware-dependent live PipeWire/portal screen capture and multi-client manual testing were not executed interactively in this verification pass (`map_memfd_slice` is covered by temp-file mmap unit tests; live call media remains for maintainer interactive testing).
- All Section 1 fork CI/packaging findings (`PR-POLICY-01`, `CI-NIX-01`, `CI-WIN-01`, `CI-USER-01`, `CI-MAC-01`, `CI-PKG-01`) remain intentionally deferred to Phase **26C**.
