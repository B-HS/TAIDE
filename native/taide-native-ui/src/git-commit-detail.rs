use crate::commands::ShellIntent;
use crate::intents::git::Intent;
use egui::{self, FontId, Rect, Sense, Stroke, Ui, pos2, vec2};
use taide_model::error::{AppError, AppResult};
use taide_model::git::{CommitFile, GitChangeKind, LogEntry};
use taide_model::layout::TabKind;

use crate::git_graph::short_hash;
use crate::git_scm::{CountBadge, Icon, Line, PaintGitIcon, View};
use crate::ui_focus;
use crate::ui_tokens::RADIUS_SM;

const MARGIN_TOP: f32 = 4.0;
const BORDER_WIDTH: f32 = 1.0;
const PADDING_TOP: f32 = 4.0;
const PADDING_X: f32 = 8.0;
const GAP: f32 = 6.0;
const TITLE_PADDING_Y: f32 = 4.0;
const CLOSE_SIZE: f32 = 20.0;
const CLOSE_ICON_SIZE: f32 = 14.0;
const TITLE_HEIGHT: f32 = 2.0 * TITLE_PADDING_Y + CLOSE_SIZE;
const ROW_HEIGHT: f32 = 24.0;
const NOTICE_HEIGHT: f32 = 28.0;
const TEXT_SIZE: f32 = 12.0;
const HASH_TEXT_SIZE: f32 = 10.0;
const LETTER_WIDTH: f32 = 12.0;
const DETAIL_ID: &str = "git-commit-detail";

/// The detail panel's natural height: top margin and border, title row, files header, the loading
/// or failure line, then one row per file.
pub fn height(files: Option<Result<&[CommitFile], &AppError>>) -> f32 {
    let (notice, rows) = match files {
        None | Some(Err(_)) => (NOTICE_HEIGHT, 0),
        Some(Ok(files)) => (0.0, files.len()),
    };
    MARGIN_TOP
        + BORDER_WIDTH
        + PADDING_TOP
        + TITLE_HEIGHT
        + ROW_HEIGHT
        + notice
        + rows as f32 * ROW_HEIGHT
}

/// `buildCommitFileDiffOpenTabInput`: the commit diff tab of one changed file, absolute paths, a
/// rename compared against its old path, titled `"{file name} @ {short hash}"`.
pub fn file_tab(commit: &LogEntry, file: &CommitFile) -> (TabKind, String) {
    let before_path = match file.kind {
        GitChangeKind::Renamed => file
            .orig_abs_path
            .clone()
            .unwrap_or_else(|| file.abs_path.clone()),
        _ => file.abs_path.clone(),
    };
    let name = file.path.rsplit('/').next().unwrap_or(&file.path);
    (
        TabKind::Diff {
            path: file.abs_path.clone(),
            staged: false,
            compare_with: None,
            rev: Some(commit.id.clone()),
            parent_rev: commit.parents.first().cloned(),
            before_path: Some(before_path),
        },
        format!("{name} @ {}", short_hash(&commit.id)),
    )
}

/// `CommitDetailPanel`: summary, short hash and close button, the changed files header with its
/// count, then the loading or failure line or the files with their status letters. Scrolls on
/// its own once taller than `rect`.
pub fn show(
    ui: &mut Ui,
    rect: Rect,
    view: &View<'_>,
    commit: &LogEntry,
    icons: &mut dyn PaintGitIcon,
    intents: &mut Vec<ShellIntent>,
) -> AppResult<()> {
    let appearance = view.appearance;
    let files = view.graph.commit_files;
    let id = view.mounted_id(DETAIL_ID).with(&commit.id);
    let mut panel = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    crate::ui_scroll::show(
        &mut panel,
        id.with("scroll"),
        crate::ui_scroll::Orientation::Vertical,
        egui::ScrollArea::vertical().auto_shrink([false, false]),
        |ui| -> AppResult<()> {
            let (content, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), height(files)), Sense::hover());
            let x = content.x_range();
            let border = content.top() + MARGIN_TOP;
            let surface = Rect::from_x_y_ranges(x, border..=content.bottom());
            ui.painter().rect_filled(surface, 0.0, appearance.panel);
            ui.painter().hline(
                x,
                border + BORDER_WIDTH / 2.0,
                Stroke::new(BORDER_WIDTH, appearance.border),
            );
            let title = Rect::from_x_y_ranges(
                x,
                border + BORDER_WIDTH + PADDING_TOP
                    ..=border + BORDER_WIDTH + PADDING_TOP + TITLE_HEIGHT,
            );
            let close = Rect::from_center_size(
                pos2(
                    title.right() - PADDING_X - CLOSE_SIZE / 2.0,
                    title.center().y,
                ),
                vec2(CLOSE_SIZE, CLOSE_SIZE),
            );
            let hash = Line::fixed(
                ui,
                short_hash(&commit.id).to_owned(),
                FontId::monospace(HASH_TEXT_SIZE),
                appearance.muted,
            );
            let left = title.left() + PADDING_X;
            let summary = Line::truncated(
                ui,
                commit.summary.clone(),
                FontId::new(TEXT_SIZE, crate::font_families::medium(ui)),
                appearance.foreground,
                close.left() - GAP - hash.width - GAP - left,
            );
            let hash_left = left + summary.width + GAP;
            summary.paint(ui, left, title.center().y, appearance.foreground);
            hash.paint(ui, hash_left, title.center().y, appearance.muted);
            let label = view.text("common.close");
            let closed = ui.interact(close, id.with("close"), Sense::click());
            closed
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &label));
            view.tooltips.show(
                &closed,
                &label,
                egui::RectAlign::BOTTOM,
                view.tooltip_appearance,
            );
            if closed.hovered() {
                ui.painter().rect_filled(close, RADIUS_SM, appearance.hover);
            }
            view.paint_focus(ui, &closed, close);
            icons.paint_git_icon(
                ui,
                Rect::from_center_size(close.center(), vec2(CLOSE_ICON_SIZE, CLOSE_ICON_SIZE)),
                Icon::X,
                appearance.foreground,
                0.0,
            )?;
            if closed.clicked() {
                intents.push(ShellIntent::Git(Intent::SelectCommit {
                    project: view.project.clone(),
                    slot: view.slot.clone(),
                    commit: None,
                }));
            }
            let header = Rect::from_x_y_ranges(x, title.bottom()..=title.bottom() + ROW_HEIGHT);
            let count = files.and_then(Result::ok).map_or(0, <[CommitFile]>::len);
            let badge = CountBadge::new(ui, count, appearance.header);
            let heading = crate::git_scm::heading(
                ui,
                &view.text("git.changedFiles"),
                appearance.header,
                header.right() - PADDING_X - badge.width - GAP - (header.left() + PADDING_X),
            );
            let heading_left = header.left() + PADDING_X;
            let badge_left = heading_left + heading.width + GAP;
            heading.paint(ui, heading_left, header.center().y, appearance.header);
            badge.paint(ui, badge_left, header.center().y, appearance);
            let mut top = header.bottom();
            let notice = match files {
                Some(Err(_)) => Some((view.text("editor.diffLoadFailed"), appearance.error)),
                None => Some((view.text("common.loading"), appearance.muted)),
                Some(Ok(_)) => None,
            };
            if let Some((text, color)) = notice {
                Line::fixed(ui, text, FontId::proportional(TEXT_SIZE), color).paint(
                    ui,
                    x.min + PADDING_X,
                    top + NOTICE_HEIGHT / 2.0,
                    color,
                );
                top += NOTICE_HEIGHT;
            }
            for file in files.and_then(Result::ok).unwrap_or_default() {
                let row = Rect::from_x_y_ranges(x, top..=top + ROW_HEIGHT);
                let response = ui.interact(row, id.with(("file", &file.path)), Sense::click());
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &file.path)
                });
                if response.hovered() {
                    ui.painter().rect_filled(row, 0.0, appearance.hover);
                }
                let right = row.right() - PADDING_X;
                crate::git_scm::status_letter(
                    ui,
                    pos2(right - LETTER_WIDTH / 2.0, row.center().y),
                    file.kind,
                    appearance,
                );
                Line::truncated(
                    ui,
                    file.path.clone(),
                    FontId::proportional(TEXT_SIZE),
                    appearance.foreground,
                    right - LETTER_WIDTH - GAP - (row.left() + PADDING_X),
                )
                .paint(
                    ui,
                    row.left() + PADDING_X,
                    row.center().y,
                    appearance.foreground,
                );
                ui_focus::paint_outline(ui, &response, row, 0.0, appearance.focus_border);
                if response.clicked() {
                    let (kind, title) = file_tab(commit, file);
                    intents.push(ShellIntent::Git(Intent::OpenCommitFile {
                        project: view.project.clone(),
                        kind,
                        title,
                    }));
                }
                top += ROW_HEIGHT;
            }
            Ok(())
        },
    )
    .inner
}
