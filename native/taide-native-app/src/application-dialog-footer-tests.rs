use std::collections::BTreeMap;

use eframe::egui;
use taide_native_ui::ui_dialog::{self, Alert, Size, Variant};
use taide_native_ui::ui_tokens::Tokens;

const LANGUAGES: [&str; 3] = ["en", "ja", "ko"];
const WINDOWS: [[f32; 2]; 4] = [
    [1400.0, 900.0],
    [900.0, 700.0],
    [640.0, 480.0],
    [420.0, 480.0],
];
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const SETTLE_FRAMES: usize = 20;
const CENTER_TOLERANCE: f32 = 1.0;
const CANCEL: &str = "common.cancel";
const TITLE: &str = "git.resolveConflictTitle";
const DIALOGS: [(Size, &str, &[&str]); 16] = [
    (
        Size::Default,
        CANCEL,
        &[
            "git.compareChanges",
            "git.acceptBothChanges",
            "git.acceptIncomingChange",
            "git.acceptCurrentChange",
        ],
    ),
    (
        Size::Default,
        CANCEL,
        &["tab.confirmCloseDirtyDiscard", "tab.confirmCloseDirtySave"],
    ),
    (Size::Default, CANCEL, &["explorer.delete"]),
    (Size::Default, CANCEL, &["git.discardConfirm"]),
    (Size::Default, CANCEL, &["git.commit"]),
    (Size::Default, CANCEL, &["snippetEditor.deleteFileButton"]),
    (
        Size::Default,
        CANCEL,
        &["snippetEditor.deleteSnippetButton"],
    ),
    (Size::Default, CANCEL, &["projectGroup.delete"]),
    (Size::Default, CANCEL, &["agent.hooksInstall"]),
    (Size::Default, CANCEL, &["themeEditor.deleteTheme"]),
    (Size::Default, CANCEL, &["app.openProject"]),
    (Size::Default, CANCEL, &["git.createTag"]),
    (
        Size::Small,
        "settings.syncConflictKeepLocal",
        &["settings.syncConflictPullRemote"],
    ),
    (Size::Small, CANCEL, &["settings.pluginUninstallButton"]),
    (Size::Small, CANCEL, &["common.confirm"]),
    (Size::Small, CANCEL, &["common.discardChanges"]),
];

fn catalog(language: &str) -> BTreeMap<String, String> {
    let path = format!(
        "{}/../../crates/taide-locale/resources/locales/{language}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

fn context(language: &str) -> egui::Context {
    let families = crate::editor_fonts::Families {
        terminal: crate::terminal_fonts::Requested::Default,
        editor: crate::terminal_fonts::Requested::Default,
        language: language.into(),
    };
    let context = egui::Context::default();
    context.set_fonts(crate::terminal_fonts::load(&families).unwrap().definitions);
    context
}

#[test]
fn 영어_충돌_알림에서_상자_오른쪽_밖으로_나간_단추를_눌러도_그_선택으로_닫힌다() {
    let catalog = catalog("en");
    let context = context("en");
    let (size, cancel, actions) = DIALOGS[0];
    let labels = actions
        .iter()
        .map(|key| (catalog[*key].as_str(), Variant::Outline))
        .collect::<Vec<_>>();
    let alert = Alert {
        title: &catalog[TITLE],
        description: &catalog[TITLE],
        cancel: &catalog[cancel],
        actions: &labels,
        size,
    };
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, WINDOWS[0].into());
    let mut time = 0.0;
    let mut frame = |events: Vec<egui::Event>| {
        time += FRAME_SECONDS;
        let mut shown = None;
        let mut output = context.run_ui(
            egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| {
                let tokens = Tokens::resolve(ui.ctx());
                let id = egui::Id::new("dialog-footer-press");
                shown = Some(ui_dialog::alert_retained(
                    ui.ctx(),
                    id,
                    &alert,
                    &tokens,
                    true,
                ));
            },
        );
        output.textures_delta.clear();
        shown.unwrap()
    };
    let mut shown = frame(Vec::new());
    for _ in 0..SETTLE_FRAMES {
        shown = frame(Vec::new());
    }
    let last = shown.actions.last().unwrap().rect;
    assert!(last.left() > shown.frame.right(), "{last:?}");
    let button = |pressed: bool| egui::Event::PointerButton {
        pos: last.center(),
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    frame(vec![egui::Event::PointerMoved(last.center())]);
    frame(vec![button(true)]);
    let shown = frame(vec![button(false)]);
    assert_eq!(
        shown.choice,
        Some(ui_dialog::AlertChoice::Action(actions.len() - 1))
    );
}

#[test]
fn 모든_알림_대화상자는_세_언어와_네_창_크기에서_창_가운데에_있고_모든_단추가_창_안에서_글을_다_보인다()
 {
    let mut failures = Vec::new();
    let mut overflowing = Vec::new();
    let mut time = 0.0;
    for language in LANGUAGES {
        let catalog = catalog(language);
        let context = context(language);
        for (index, (size, cancel, actions)) in DIALOGS.into_iter().enumerate() {
            let labels = actions
                .iter()
                .map(|key| (catalog[*key].as_str(), Variant::Outline))
                .collect::<Vec<_>>();
            let alert = Alert {
                title: &catalog[TITLE],
                description: &catalog[TITLE],
                cancel: &catalog[cancel],
                actions: &labels,
                size,
            };
            for window in WINDOWS {
                let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, window.into());
                let id = egui::Id::new(("dialog-footer", index, window.map(f32::to_bits)));
                let mut shown = None;
                let mut texts = Vec::new();
                for _ in 0..SETTLE_FRAMES {
                    time += FRAME_SECONDS;
                    let mut output = context.run_ui(
                        egui::RawInput {
                            screen_rect: Some(screen),
                            time: Some(time),
                            ..Default::default()
                        },
                        |ui| {
                            let tokens = Tokens::resolve(ui.ctx());
                            let context = ui.ctx();
                            shown = Some(ui_dialog::alert_retained(
                                context, id, &alert, &tokens, true,
                            ));
                        },
                    );
                    output.textures_delta.clear();
                    texts = output
                        .shapes
                        .into_iter()
                        .filter_map(|clipped| match clipped.shape {
                            egui::Shape::Text(text) => Some(text),
                            _ => None,
                        })
                        .collect();
                }
                let shown = shown.unwrap();
                let name = format!("{language} {:?} {window:?}", actions[0]);
                if (shown.frame.center() - screen.center()).length() > CENTER_TOLERANCE {
                    failures.push(format!("{name}: off center {:?}", shown.frame));
                }
                let labels =
                    std::iter::once(alert.cancel).chain(labels.iter().map(|label| label.0));
                for (button, label) in std::iter::once(&shown.cancel)
                    .chain(&shown.actions)
                    .zip(labels)
                {
                    if !screen.contains_rect(button.rect) {
                        failures.push(format!("{name}: outside {:?}", button.rect));
                    }
                    let is_whole = texts.iter().any(|text| {
                        let bounds = text.galley.rect.translate(text.pos.to_vec2());
                        text.galley.text() == label
                            && !text.galley.elided
                            && button.rect.contains_rect(bounds)
                    });
                    if !is_whole {
                        failures.push(format!("{name}: {label:?} is cut in {:?}", button.rect));
                    }
                    if !shown.frame.contains_rect(button.rect) {
                        overflowing.push((name.clone(), actions[0]));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    assert!(
        overflowing
            .iter()
            .all(|(_, first)| *first == "git.compareChanges"),
        "{overflowing:?}"
    );
}
