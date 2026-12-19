//! Review staged files before sending them, without leaving the chat's composer.

use egui::{Align, Frame, Layout, Margin, Rect, Sense, Stroke, Vec2, vec2};

use crate::app::{App, Pending, Staged};
use crate::model::Action;
use crate::theme::{self, Icon};

use super::focus::{Stop, TabStop};
use super::widgets;

const TILE: f32 = 56.0;

pub fn staged_video_key(id: crate::app::AttachmentId) -> String {
    format!("staged-preview-{id}")
}

/// Drops any temporary metadata or GPU poster texture associated with `id`.
pub fn forget(ctx: &egui::Context, id: crate::app::AttachmentId) {
    ctx.data_mut(|data| {
        data.remove::<StagedInspect>(egui::Id::unique(("attachment-review-inspect", id)));
        data.remove::<Option<egui::TextureHandle>>(egui::Id::unique((
            "attachment-review-poster-tex",
            id,
        )));
    });
}

/// Keep each chat and account's file selection independent.
fn selection_key(app: &App) -> egui::Id {
    egui::Id::unique(("attachment-review", &app.account().id, &app.open_chat))
}

/// Resolve the selected attachment by identity after additions and removals.
fn selected(app: &App, ctx: &egui::Context) -> usize {
    let id = ctx.data(|data| data.get_temp::<u64>(selection_key(app)));
    app.pending
        .iter()
        .position(|item| Some(item.id) == id)
        .unwrap_or(0)
}

/// Name a file without exposing its directory.
fn file_name(item: &Pending) -> String {
    match item {
        Pending::Picture { .. } => String::new(),
        Pending::File(path) | Pending::Document(path) => path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
    }
}

/// Cached background media inspection + video poster frame so previewing never reads full
/// videos on the UI thread.
#[derive(Clone)]
struct StagedInspect {
    path: std::path::PathBuf,
    documents: bool,
    state: std::sync::Arc<std::sync::OnceLock<StagedMeta>>,
}

#[derive(Clone)]
struct StagedMeta {
    size: u64,
    kind: StagedKind,
    is_static_picture: bool,
    can_toggle_doc: bool,
}

#[derive(Clone)]
enum StagedKind {
    Document {
        mime: String,
    },
    Image,
    Video {
        seconds: u32,
        playable: bool,
        poster: Option<std::sync::Arc<egui::ColorImage>>,
    },
    Unsupported {
        reason: String,
    },
}

fn inspect_staged_file(
    ctx: &egui::Context,
    id: crate::app::AttachmentId,
    path: &std::path::Path,
    documents: bool,
    locale: crate::i18n::Locale,
    // Already-known sniff result for this exact path, when the
    // caller sniffed off-thread (the picked-file flow) or
    // synchronously (tests). Building the meta from it directly
    // avoids a worker-thread round-trip whose completion timing
    // otherwise races the first frames that draw review controls.
    known_sniffed: Option<Option<crate::upload_limits::SniffedMedia>>,
) -> Option<StagedMeta> {
    if let Some(sniffed) = known_sniffed {
        return Some(build_staged_meta_with(path, documents, locale, sniffed));
    }
    let key = egui::Id::unique(("attachment-review-inspect", id));
    let current = ctx.data(|data| data.get_temp::<StagedInspect>(key));
    if let Some(current) =
        current.filter(|entry| entry.path == path && entry.documents == documents)
    {
        return current.state.get().cloned();
    }
    let state = std::sync::Arc::new(std::sync::OnceLock::new());
    let path_owned = path.to_owned();
    let worker_state = state.clone();
    let worker_ctx = ctx.clone();
    // Publish the slot only once thread startup succeeds so transient spawn
    // failures can retry on a later frame instead of sticking on `None`.
    if std::thread::Builder::new()
        .name("attachment-info".into())
        .spawn(move || {
            let meta = build_staged_meta(&path_owned, documents, locale);
            let _ = worker_state.set(meta);
            worker_ctx.request_repaint();
        })
        .is_ok()
    {
        ctx.data_mut(|data| {
            data.insert_temp(
                key,
                StagedInspect {
                    path: path.to_owned(),
                    documents,
                    state,
                },
            );
        });
    }
    None
}

fn build_staged_meta(
    path: &std::path::Path,
    documents: bool,
    locale: crate::i18n::Locale,
) -> StagedMeta {
    build_staged_meta_with(
        path,
        documents,
        locale,
        crate::upload_limits::sniff_media_file(path),
    )
}

fn build_staged_meta_with(
    path: &std::path::Path,
    documents: bool,
    locale: crate::i18n::Locale,
    sniffed: Option<crate::upload_limits::SniffedMedia>,
) -> StagedMeta {
    let size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let is_static_picture = matches!(
        sniffed,
        Some(crate::upload_limits::SniffedMedia::Image { .. })
    );
    let can_toggle_doc = sniffed
        .as_ref()
        .is_some_and(crate::upload_limits::SniffedMedia::is_photo_or_video);
    if documents {
        let mime = mime_guess2::from_path(path)
            .first_or_octet_stream()
            .to_string();
        return StagedMeta {
            size,
            kind: StagedKind::Document { mime },
            is_static_picture,
            can_toggle_doc,
        };
    }
    match sniffed {
        Some(crate::upload_limits::SniffedMedia::Image { .. })
        | Some(crate::upload_limits::SniffedMedia::Gif) => StagedMeta {
            size,
            kind: StagedKind::Image,
            is_static_picture,
            can_toggle_doc,
        },
        Some(crate::upload_limits::SniffedMedia::Video { seconds, h264, .. }) => {
            let poster = crate::animation::poster_from_file(path);
            let (seconds, playable, poster_image) = if let Some(p) = poster {
                let color = p.picture.map(|rgb| {
                    let size = [rgb.width() as usize, rgb.height() as usize];
                    egui::ColorImage::from_rgb(size, rgb.as_raw())
                });
                (
                    p.seconds.max(seconds),
                    p.h264,
                    color.map(std::sync::Arc::new),
                )
            } else {
                (seconds, h264, None)
            };
            StagedMeta {
                size,
                kind: StagedKind::Video {
                    seconds,
                    playable,
                    poster: poster_image,
                },
                is_static_picture: false,
                can_toggle_doc: true,
            }
        }
        Some(crate::upload_limits::SniffedMedia::InvalidMedia(reason)) => StagedMeta {
            size,
            kind: StagedKind::Unsupported {
                reason: crate::util::format_unsupported_media_error(locale, None, reason),
            },
            is_static_picture: false,
            can_toggle_doc: false,
        },
        Some(
            crate::upload_limits::SniffedMedia::Audio { mime }
            | crate::upload_limits::SniffedMedia::Document { mime },
        ) => StagedMeta {
            size,
            kind: StagedKind::Document { mime },
            is_static_picture: false,
            can_toggle_doc: false,
        },
        None => {
            let mime = mime_guess2::from_path(path)
                .first_or_octet_stream()
                .to_string();
            StagedMeta {
                size,
                kind: StagedKind::Document { mime },
                is_static_picture: false,
                can_toggle_doc: false,
            }
        }
    }
}

fn poster_texture(
    ui: &egui::Ui,
    id: crate::app::AttachmentId,
    poster: Option<&std::sync::Arc<egui::ColorImage>>,
) -> Option<egui::TextureHandle> {
    let key = egui::Id::unique(("attachment-review-poster-tex", id));
    if let Some(existing) = ui
        .ctx()
        .data(|data| data.get_temp::<Option<egui::TextureHandle>>(key))
        .flatten()
    {
        return Some(existing);
    }
    let image = poster?;
    let handle = ui.ctx().load_texture(
        format!("staged-video-poster-{id}"),
        std::sync::Arc::clone(image),
        egui::TextureOptions::LINEAR,
    );
    ui.ctx()
        .data_mut(|data| data.insert_temp(key, Some(handle.clone())));
    Some(handle)
}

/// Only static photos sent as photos may enter the cropper (GIFs animate inline).
fn editable(item: &Pending, meta: Option<&StagedMeta>) -> bool {
    match item {
        Pending::Picture { .. } => true,
        Pending::File(_) => meta.is_some_and(|meta| meta.is_static_picture),
        Pending::Document(_) => false,
    }
}

/// Reuses one bounded preview texture for a pasted picture or sniffed photo.
fn image(
    ui: &egui::Ui,
    staged: &mut Staged,
    locale: crate::i18n::Locale,
) -> Option<egui::Image<'static>> {
    match &mut staged.item {
        Pending::Picture {
            width,
            height,
            rgba,
            texture,
        } => {
            if texture.is_none()
                && let Some(image) = &staged.preview
            {
                *texture = Some(ui.ctx().load_texture(
                    format!("pending-picture-{}", staged.id),
                    std::sync::Arc::clone(image),
                    egui::TextureOptions::LINEAR,
                ));
            }
            if texture.is_none() {
                // Larger buffers are resized by the backend before the UI sees them.
                if *width > crate::backend::picture_edit::PREVIEW_SIDE
                    || *height > crate::backend::picture_edit::PREVIEW_SIDE
                {
                    return None;
                }
                *texture = Some(ui.ctx().load_texture(
                    format!("pending-picture-{}", staged.id),
                    egui::ColorImage::from_rgba_unmultiplied([*width, *height], rgba),
                    egui::TextureOptions::LINEAR,
                ));
            }
            let handle = texture.as_ref().expect("prepared above");
            Some(egui::Image::from_texture(handle))
        }
        Pending::File(path) => {
            let known = staged
                .sniffed
                .as_ref()
                .filter(|(known_path, _)| known_path == path)
                .map(|(_, result)| result.clone());
            let meta = inspect_staged_file(ui.ctx(), staged.id, path, false, locale, known);
            match meta.as_ref().map(|m| &m.kind) {
                Some(StagedKind::Image) => Some(widgets::file_image(ui, path)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Bottom file strip and Send. The composer consumes the click through its normal send path.
pub fn bar(app: &mut App, ui: &mut egui::Ui) -> bool {
    let palette = app.palette;
    let selection_key = selection_key(app);
    let selected = selected(app, ui.ctx());
    let locale = app.locale;
    let mut send = false;
    let mut remove = None;
    let mut add = false;
    egui::Panel::bottom("attachment-review-strip")
        .show_separator_line(false)
        .resizable(false)
        .exact_size(TILE + 12.0)
        .frame(
            Frame::new()
                .fill(palette.surface)
                // In line with the caption field above it.
                .inner_margin(Margin {
                    left: 8,
                    right: 8,
                    top: 2,
                    bottom: 10,
                }),
        )
        .show(ui, |ui| {
            // Rows as tall as a tile: a shorter centred row pushes tiles down
            // and off the bottom of the panel.
            let row = vec2(ui.available_width(), TILE);
            ui.allocate_ui_with_layout(row, Layout::left_to_right(Align::Center), |ui| {
                let width = (ui.available_width() - 60.0).max(0.0);
                ui.allocate_ui_with_layout(
                    vec2(width, TILE),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        egui::ScrollArea::horizontal()
                            .id_salt("pending-files")
                            .max_height(TILE)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.with_layout(Layout::left_to_right(Align::Min), |ui| {
                                    for (index, item) in app.pending.iter_mut().enumerate() {
                                        let (clicked, removed) = tile(
                                            ui,
                                            &palette,
                                            item,
                                            index,
                                            index == selected,
                                            locale,
                                        );
                                        if removed {
                                            remove = Some(index);
                                        } else if clicked {
                                            ui.ctx().data_mut(|data| {
                                                data.insert_temp(selection_key, item.id)
                                            });
                                        }
                                    }
                                    let button = add_tile(ui, &palette);
                                    button.widget_info(|| {
                                        egui::WidgetInfo::labeled(
                                            egui::Role::Button,
                                            true,
                                            crate::i18n::gettext(locale, "Add attachments"),
                                        )
                                    });
                                    add = button
                                        .on_hover_text(crate::i18n::gettext(
                                            locale,
                                            "Add attachments",
                                        ))
                                        .clicked();
                                });
                            });
                    },
                );
                send = theme::circle_button(
                    ui,
                    Icon::Send,
                    44.0,
                    palette.accent,
                    palette.accent_hover,
                    palette.on_accent,
                    crate::i18n::gettext(app.locale, "Send").as_ref(),
                )
                .tab_stop(Stop::Send)
                .clicked();
            });
        });
    if let Some(index) = remove {
        app.actions.push(Action::RemovePending(index));
    }
    if add {
        app.actions.push(Action::Attach { documents: false });
    }
    send
}

/// The tile after the files, the same size, that adds another.
fn add_tile(ui: &mut egui::Ui, palette: &theme::Palette) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(TILE), Sense::click());
    let response = response.tab_stop(Stop::ReviewAdd);
    theme::reveal_focus(&response);
    if ui.is_rect_visible(rect) {
        let hovered = response.hovered() || response.has_focus();
        ui.painter().rect(
            rect,
            6.0,
            if hovered {
                palette.surface_hover
            } else {
                egui::Color32::TRANSPARENT
            },
            Stroke::new(1.0, palette.secondary.gamma_multiply(0.5)),
            egui::StrokeKind::Inside,
        );
        theme::paint_icon(
            ui,
            Icon::Plus,
            Rect::from_center_size(rect.center(), Vec2::splat(22.0)),
            22.0,
            if hovered {
                palette.text
            } else {
                palette.secondary
            },
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A visible tile selects its file; its corner button removes only that file.
fn tile(
    ui: &mut egui::Ui,
    palette: &theme::Palette,
    item: &mut Staged,
    index: usize,
    selected: bool,
    locale: crate::i18n::Locale,
) -> (bool, bool) {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(TILE), Sense::click());
    let response = response.tab_stop(Stop::ReviewFile(index));
    theme::reveal_focus(&response);
    let name = file_name(&item.item);
    let label = if name.is_empty() {
        crate::i18n::gettext(locale, "Photo {}").replace("{}", &(index + 1).to_string())
    } else {
        format!(
            "{}: {name}",
            crate::i18n::gettext(locale, "Attachment {}").replace("{}", &(index + 1).to_string())
        )
    };
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, &label));
    if !ui.is_rect_visible(rect) {
        return (false, false);
    }
    ui.painter().rect_filled(rect, 6.0, palette.surface_hover);
    if let Some(image) = image(ui, item, locale) {
        image
            .fit_to_exact_size(rect.size() - Vec2::splat(8.0))
            .corner_radius(4.0)
            .paint_at(ui, rect.shrink(4.0));
    } else if let Pending::File(path) = &item.item {
        let known = item
            .sniffed
            .as_ref()
            .filter(|(known_path, _)| known_path == path)
            .map(|(_, result)| result.clone());
        let meta = inspect_staged_file(ui.ctx(), item.id, path, false, locale, known);
        match meta.as_ref().map(|meta| &meta.kind) {
            Some(StagedKind::Video { poster, .. }) => {
                if let Some(tex) = poster_texture(ui, item.id, poster.as_ref()) {
                    egui::Image::from_texture(&tex)
                        .fit_to_exact_size(rect.size() - Vec2::splat(8.0))
                        .corner_radius(4.0)
                        .paint_at(ui, rect.shrink(4.0));
                }
                theme::paint_icon(ui, Icon::Play, rect, 20.0, palette.text);
            }
            Some(StagedKind::Unsupported { .. }) => {
                theme::paint_icon(ui, Icon::CircleAlert, rect, 20.0, palette.warning);
            }
            Some(StagedKind::Document { .. } | StagedKind::Image) => {
                theme::paint_icon(ui, Icon::FileText, rect, 24.0, palette.secondary);
            }
            None => theme::paint_spinner(ui, rect, 18.0, palette.secondary),
        }
    } else {
        theme::paint_icon(ui, Icon::FileText, rect, 24.0, palette.secondary);
    }
    if selected {
        ui.painter().rect_stroke(
            rect,
            6.0,
            Stroke::new(2.0, palette.accent),
            egui::StrokeKind::Inside,
        );
    }
    let mut removed = false;
    if response.hovered() || response.has_focus() || selected {
        let close = Rect::from_min_size(rect.right_top() + vec2(-20.0, 0.0), Vec2::splat(20.0));
        let close_response = ui
            .interact(
                close,
                ui.scope_id().with(("unstage", item.id)),
                Sense::click(),
            )
            .tab_stop(Stop::ReviewRemove(index));
        close_response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::Role::Button,
                true,
                crate::i18n::gettext(locale, "Remove attachment"),
            )
        });
        ui.painter()
            .circle_filled(close.center(), 10.0, palette.overlay);
        theme::paint_icon(ui, Icon::X, close, 12.0, palette.text);
        removed = close_response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked();
    }
    let clicked = response.clicked();
    response
        .on_hover_text(label)
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    (clicked, removed)
}

/// Large selected file, below the chat header and above its existing caption field.
pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let palette = app.palette;
    let selected = selected(app, ui.ctx());
    let view_once = app.pending_view_once;
    let locale = app.locale;
    let selected_info = app.pending.get(selected).map(|item| {
        let is_doc = matches!(item.item, Pending::Document(_));
        let key = staged_video_key(item.id);
        let meta = match &item.item {
            Pending::File(path) | Pending::Document(path) => {
                let known = item
                    .sniffed
                    .as_ref()
                    .filter(|(known_path, _)| known_path == path)
                    .map(|(_, result)| result.clone());
                inspect_staged_file(ui.ctx(), item.id, path, is_doc, locale, known)
            }
            Pending::Picture { .. } => None,
        };
        (key, is_doc, meta)
    });
    let Some((video_key, is_doc, selected_meta)) = selected_info else {
        return;
    };
    let video_snapshot = app.video.status(&video_key);
    if video_snapshot
        .as_ref()
        .is_some_and(|s| s.state != crate::video::State::Paused)
    {
        app.video.saw(&video_key);
    }
    let Some(item) = app.pending.get_mut(selected) else {
        return;
    };
    let target = item.id;
    let can_edit = editable(&item.item, selected_meta.as_ref());
    let name = file_name(&item.item);
    let can_toggle_doc = match &item.item {
        Pending::File(_) => true,
        Pending::Document(_) => selected_meta
            .as_ref()
            .is_some_and(|meta| meta.can_toggle_doc),
        Pending::Picture { .. } => false,
    };
    let mut edit = false;
    let mut close = false;
    let mut toggle_doc: Option<bool> = None;
    let mut toggle_video: Option<std::path::PathBuf> = None;
    ui.painter()
        .rect_filled(ui.available_rect_before_wrap(), 0.0, palette.surface);
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if view_once {
            ui.add_space(12.0);
            theme::icon(ui, Icon::ViewOnce, 16.0, palette.accent);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(crate::i18n::gettext(
                        locale,
                        "View once: recipient can open once on phone; not kept in chat history.",
                    ))
                    .font(theme::medium(12.0))
                    .color(palette.accent),
                )
                .wrap(),
            );
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(8.0);
            close = theme::icon_button(
                ui,
                Icon::X,
                20.0,
                palette.secondary,
                palette.text,
                &crate::i18n::gettext(locale, "Discard attachments"),
            )
            .tab_stop(Stop::ReviewClose)
            .clicked();
            if can_edit {
                edit = theme::icon_button(
                    ui,
                    Icon::Pencil,
                    20.0,
                    palette.secondary,
                    palette.text,
                    &crate::i18n::gettext(locale, "Edit picture"),
                )
                .tab_stop(Stop::ReviewEdit)
                .clicked();
            }
            if can_toggle_doc {
                let (icon, tip) = if is_doc {
                    (
                        Icon::Image,
                        crate::i18n::gettext(locale, "Send as photo or video"),
                    )
                } else {
                    (
                        Icon::FileText,
                        crate::i18n::gettext(locale, "Send as document"),
                    )
                };
                if theme::icon_button(ui, icon, 20.0, palette.secondary, palette.text, &tip)
                    .clicked()
                {
                    toggle_doc = Some(!is_doc);
                }
            }
        });
    });
    let rect = ui.available_rect_before_wrap().shrink(20.0);
    if rect.is_positive() {
        if let Some(image) = image(ui, item, locale) {
            if let Ok(egui::load::TexturePoll::Ready { texture }) =
                image.load_for_size(ui.ctx(), rect.size())
            {
                let scale = (rect.width() / texture.size.x).min(rect.height() / texture.size.y);
                image.paint_at(
                    ui,
                    Rect::from_center_size(rect.center(), texture.size * scale),
                );
            } else {
                image.max_size(rect.size()).paint_at(ui, rect);
            }
        } else if matches!(item.item, Pending::Picture { .. }) {
            theme::paint_spinner(ui, rect, 24.0, palette.secondary);
        } else if let Pending::File(_) | Pending::Document(_) = &item.item {
            let meta_loaded = selected_meta.is_some();
            let meta = selected_meta;
            match meta {
                Some(StagedMeta {
                    size,
                    kind:
                        StagedKind::Video {
                            seconds,
                            playable,
                            poster,
                        },
                    ..
                }) => {
                    let active_status = video_snapshot
                        .as_ref()
                        .filter(|s| s.state != crate::video::State::Paused || s.frame.is_some());
                    let frame_tex = active_status
                        .and_then(|s| s.frame.clone())
                        .or_else(|| poster_texture(ui, target, poster.as_ref()));
                    let playing =
                        active_status.is_some_and(|s| s.state == crate::video::State::Playing);
                    let display_rect = if let Some(tex) = frame_tex {
                        let [tw, th] = tex.resolution();
                        let (tw, th) = (tw.max(1) as f32, th.max(1) as f32);
                        let scale = (rect.width() / tw).min(rect.height() / th);
                        let fitted = Rect::from_center_size(rect.center(), vec2(tw, th) * scale);
                        egui::Image::from_texture(&tex)
                            .corner_radius(8.0)
                            .paint_at(ui, fitted);
                        fitted
                    } else {
                        let box_size = vec2(rect.width().min(320.0), rect.height().min(200.0));
                        let box_rect = Rect::from_center_size(rect.center(), box_size);
                        ui.painter()
                            .rect_filled(box_rect, 8.0, palette.surface_hover);
                        box_rect
                    };
                    if playable {
                        let disc = Rect::from_center_size(display_rect.center(), Vec2::splat(52.0));
                        ui.painter().circle_filled(
                            disc.center(),
                            26.0,
                            egui::Color32::from_black_alpha(150),
                        );
                        let icon = if playing { Icon::Pause } else { Icon::Play };
                        theme::paint_icon(ui, icon, disc, 24.0, egui::Color32::WHITE);
                        let click = ui
                            .interact(
                                display_rect,
                                ui.scope_id().with(("staged-video-toggle", target)),
                                Sense::click(),
                            )
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(if playing {
                                crate::i18n::gettext(locale, "Pause video preview")
                            } else {
                                crate::i18n::gettext(locale, "Play video preview")
                            });
                        if click.clicked() {
                            toggle_video = Some(match &item.item {
                                Pending::File(path) | Pending::Document(path) => path.clone(),
                                Pending::Picture { .. } => unreachable!(),
                            });
                        }
                    }
                    let info = if seconds > 0 {
                        format!(
                            "{} · {}",
                            crate::util::duration(seconds),
                            crate::util::bytes(size)
                        )
                    } else {
                        crate::util::bytes(size)
                    };
                    let info_label = if playable {
                        info
                    } else {
                        format!(
                            "{info} · {}",
                            crate::i18n::gettext(locale, "Preview unavailable for this codec")
                        )
                    };
                    let galley = ui.painter().layout_no_wrap(
                        info_label,
                        theme::medium(12.0),
                        egui::Color32::WHITE,
                    );
                    let chip = Rect::from_min_size(
                        egui::pos2(
                            display_rect.left() + 10.0,
                            display_rect.bottom() - galley.size().y - 16.0,
                        ),
                        galley.size() + vec2(14.0, 6.0),
                    );
                    ui.painter()
                        .rect_filled(chip, 10.0, egui::Color32::from_black_alpha(165));
                    ui.painter().galley(
                        chip.left_top() + vec2(7.0, 3.0),
                        galley,
                        egui::Color32::WHITE,
                    );
                }
                Some(StagedMeta {
                    size,
                    kind: StagedKind::Unsupported { reason },
                    ..
                }) => {
                    let mut body = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(rect)
                            .layout(Layout::top_down(Align::Center)),
                    );
                    body.add_space((rect.height() / 2.0 - 70.0).max(0.0));
                    let (icon, _) = body.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                    theme::paint_icon(&body, Icon::CircleAlert, icon, 54.0, palette.warning);
                    body.add(
                        egui::Label::new(egui::RichText::new(name).color(palette.text)).wrap(),
                    );
                    body.label(
                        egui::RichText::new(crate::util::bytes(size)).color(palette.secondary),
                    );
                    body.add_space(4.0);
                    body.add(
                        egui::Label::new(egui::RichText::new(reason).color(palette.warning)).wrap(),
                    );
                }
                Some(StagedMeta {
                    size,
                    kind: StagedKind::Document { mime },
                    ..
                }) => {
                    let mut body = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(rect)
                            .layout(Layout::top_down(Align::Center)),
                    );
                    body.add_space((rect.height() / 2.0 - 65.0).max(0.0));
                    let (icon, _) = body.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                    theme::paint_icon(&body, Icon::FileText, icon, 54.0, palette.secondary);
                    body.add(
                        egui::Label::new(egui::RichText::new(name).color(palette.text)).wrap(),
                    );
                    let detail = format!("{} · {}", mime, crate::util::bytes(size));
                    body.label(egui::RichText::new(detail).color(palette.secondary));
                }
                Some(StagedMeta {
                    kind: StagedKind::Image,
                    ..
                })
                | None => {
                    let mut body = ui.new_child(
                        egui::UiBuilder::new()
                            .max_rect(rect)
                            .layout(Layout::top_down(Align::Center)),
                    );
                    body.add_space((rect.height() / 2.0 - 65.0).max(0.0));
                    if meta_loaded {
                        let (icon, _) = body.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                        theme::paint_icon(&body, Icon::FileText, icon, 54.0, palette.secondary);
                    } else {
                        let (spin, _) = body.allocate_exact_size(Vec2::splat(48.0), Sense::hover());
                        theme::paint_spinner(&body, spin, 24.0, palette.secondary);
                    }
                    body.add(
                        egui::Label::new(egui::RichText::new(name).color(palette.text)).wrap(),
                    );
                }
            }
        }
    }
    if edit {
        app.actions.push(Action::EditPicture(target));
    }
    if close {
        app.actions.push(Action::ClearPending);
    }
    if let Some(document) = toggle_doc {
        app.actions.push(Action::SetPendingDocument {
            id: target,
            document,
        });
    }
    if let Some(path) = toggle_video {
        app.actions
            .push(Action::ToggleStagedVideo { id: target, path });
    }
}
