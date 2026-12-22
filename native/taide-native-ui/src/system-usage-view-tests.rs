use egui::{FontFamily, Pos2, Shape};
use taide_model::paths::AppPaths;
use taide_runtime::{AppState, theme_actions};

use super::*;
use crate::font_families::{MEDIUM_FAMILY, SEMIBOLD_FAMILY};

const SCREEN: egui::Vec2 = vec2(1400.0, 900.0);
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const OPEN_SECONDS: f64 = 1.0;
const TOLERANCE: f32 = 0.51;
const ORIGINAL_LINE: f32 = 15.0;
const ORIGINAL_ROW: f32 = 24.0;
const ORIGINAL_DIALOG_GAP: f32 = 16.0;
const ORIGINAL_GROUP_GAP: f32 = 12.0;
const ORIGINAL_HEADING_GAP: f32 = 4.0;
const ORIGINAL_ROW_INSET: f32 = 12.0;
const ORIGINAL_HEADING_INSET: f32 = 4.0;
const ORIGINAL_TRACKING: f32 = 0.25;
const ORIGINAL_RADIUS: f32 = 4.0;

fn process(pid: u32, kind: SystemUsageProcessKind, label: &str) -> SystemUsageProcess {
    SystemUsageProcess {
        pid,
        kind,
        label: label.into(),
        cpu_percent: Some(0.0),
        memory_bytes: 77.0 * BYTES_PER_MEBIBYTE,
    }
}

struct Detail {
    context: egui::Context,
    locale: ResolvedLocale,
    appearance: Appearance,
    processes: Vec<SystemUsageProcess>,
    time: f64,
}

impl Detail {
    fn new() -> Self {
        let state = AppState::new(AppPaths::new(std::env::temp_dir().join(format!(
            "taide-system-usage-view-{}",
            taide_model::ids::ProjectId::new()
        ))));
        let theme = theme_actions::theme_get(&state, "taide-dark".into()).unwrap();
        let context = egui::Context::default();
        let mut fonts = egui::FontDefinitions::default();
        for name in [MEDIUM_FAMILY, SEMIBOLD_FAMILY] {
            fonts.families.insert(
                FontFamily::Name(name.into()),
                fonts.families[&FontFamily::Proportional].clone(),
            );
        }
        context.set_fonts(fonts);
        Tokens::new(&theme).unwrap().store(&context);
        Self {
            context,
            locale: ResolvedLocale {
                id: "en".into(),
                name: "English".into(),
                messages: serde_json::from_str(include_str!(
                    "../../../crates/taide-locale/resources/locales/en.json"
                ))
                .unwrap(),
                warnings: Vec::new(),
            },
            appearance: Appearance::new(&theme).unwrap(),
            processes: vec![
                process(1, SystemUsageProcessKind::App, "TAIDE"),
                process(2, SystemUsageProcessKind::Lsp, "vtsls"),
                process(3, SystemUsageProcessKind::Other, "node"),
                process(4, SystemUsageProcessKind::Other, "zsh"),
            ],
            time: 0.0,
        }
    }

    fn frame(&mut self, seconds: f64, events: Vec<egui::Event>) -> egui::FullOutput {
        self.time += seconds;
        let Self {
            context,
            locale,
            appearance,
            processes,
            time,
        } = self;
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                time: Some(*time),
                events,
                ..Default::default()
            },
            |ui| {
                show_detail(ui.ctx(), locale, appearance, processes);
            },
        );
        output.textures_delta.clear();
        output
    }

    fn settled(&mut self) -> egui::FullOutput {
        self.frame(FRAME_SECONDS, Vec::new());
        self.frame(OPEN_SECONDS, Vec::new());
        self.frame(OPEN_SECONDS, Vec::new())
    }

    fn text(&self, key: &str) -> String {
        message(&self.locale, key, &[])
    }
}

fn line(output: &egui::FullOutput, needle: &str) -> (Rect, egui::TextFormat) {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Text(text) if text.galley.text() == needle => Some((
                text.galley.rect.translate(text.pos.to_vec2()),
                text.galley.job.sections[0].format.clone(),
            )),
            _ => None,
        })
        .unwrap_or_else(|| panic!("missing text {needle}"))
}

fn assert_near(name: &str, actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() <= TOLERANCE,
        "{name}: {actual} instead of {expected}"
    );
}

#[test]
fn 프로세스_이름과_머리글은_원본처럼_왼쪽_정렬이고_묶음_제목과_행은_원본_줄_높이와_간격에_놓인다() {
    let mut detail = Detail::new();
    let output = detail.settled();
    let title = line(&output, &detail.text("window.systemUsageDetailTitle")).0;
    let left = title.left();
    let mut top = title.bottom() + ORIGINAL_DIALOG_GAP;
    let (header, _) = line(
        &output,
        &detail
            .text("window.systemUsageProcessColumn")
            .to_uppercase(),
    );
    assert_near("header left", header.left(), left + ORIGINAL_ROW_INSET);
    assert_near(
        "header center",
        header.center().y,
        top + ORIGINAL_LINE / 2.0,
    );
    for key in [
        "window.systemUsageCpuColumn",
        "window.systemUsageMemoryColumn",
    ] {
        let (rect, _) = line(&output, &detail.text(key).to_uppercase());
        assert_near(key, rect.center().y, header.center().y);
    }
    top += ORIGINAL_LINE + ORIGINAL_DIALOG_GAP;
    for (kind, names) in [
        ("window.systemUsageKindApp", vec!["TAIDE"]),
        ("window.systemUsageKindLsp", vec!["vtsls"]),
        ("window.systemUsageKindOther", vec!["node", "zsh"]),
    ] {
        let (heading, _) = line(&output, &detail.text(kind).to_uppercase());
        assert_near(kind, heading.left(), left + ORIGINAL_HEADING_INSET);
        assert_near(kind, heading.center().y, top + ORIGINAL_LINE / 2.0);
        top += ORIGINAL_LINE + ORIGINAL_HEADING_GAP;
        for name in names {
            let (row, _) = line(&output, name);
            assert_near(name, row.left(), left + ORIGINAL_ROW_INSET);
            assert_near(name, row.center().y, top + ORIGINAL_ROW / 2.0);
            top += ORIGINAL_ROW;
        }
        top += ORIGINAL_GROUP_GAP;
    }
    let findings = crate::button_audit::line_box_findings(&output, detail.context.content_rect());
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn 묶음_제목은_원본_semibold이고_머리글과_함께_tracking_wide_자간이다() {
    let mut detail = Detail::new();
    let output = detail.settled();
    let semibold = FontFamily::Name(SEMIBOLD_FAMILY.into());
    for (key, family) in [
        ("window.systemUsageKindApp", &semibold),
        ("window.systemUsageKindLsp", &semibold),
        ("window.systemUsageProcessColumn", &FontFamily::Proportional),
        ("window.systemUsageCpuColumn", &FontFamily::Proportional),
        ("window.systemUsageMemoryColumn", &FontFamily::Proportional),
    ] {
        let (_, format) = line(&output, &detail.text(key).to_uppercase());
        assert_eq!(&format.font_id.family, family, "{key}");
        assert_eq!(format.extra_letter_spacing, ORIGINAL_TRACKING, "{key}");
        assert_eq!(format.color, detail.appearance.muted, "{key}");
    }
}

#[test]
fn 사용량_행의_hover_배경은_원본_rounded_sm처럼_4px로_둥글다() {
    let mut detail = Detail::new();
    let output = detail.settled();
    let row = line(&output, "vtsls").0;
    let output = detail.frame(FRAME_SECONDS, vec![egui::Event::PointerMoved(row.center())]);
    let hover = detail.appearance.hover;
    let highlight = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Rect(rect) if rect.fill == hover && rect.rect.contains(row.center()) => {
                Some(rect.clone())
            }
            _ => None,
        })
        .expect("the hovered row");
    assert_eq!(
        highlight.corner_radius,
        egui::CornerRadius::from(ORIGINAL_RADIUS)
    );
    assert_near("py-1 text-xs", highlight.rect.height(), ORIGINAL_ROW);
}
