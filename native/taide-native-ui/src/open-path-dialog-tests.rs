use super::*;

const SCREEN: [f32; 2] = [800.0, 600.0];

fn locale() -> ResolvedLocale {
    ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        warnings: Vec::new(),
        messages: serde_json::from_str(include_str!(
            "../../../crates/taide-locale/resources/locales/en.json"
        ))
        .unwrap(),
    }
}

fn frame(
    context: &egui::Context,
    dialog: &mut OpenPathDialog,
    time: f64,
    events: Vec<egui::Event>,
) -> (Option<String>, egui::FullOutput) {
    let locale = locale();
    let mut result = None;
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SCREEN[0], SCREEN[1]),
            )),
            time: Some(time),
            events,
            ..Default::default()
        },
        |ui| result = dialog.show(ui.ctx(), &locale),
    );
    output.textures_delta.clear();
    (result, output)
}

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

#[test]
fn 경로_열기는_입력을_비우고_trim과_enter와_대기중_중복과_실패유지_성공닫힘을_지킨다() {
    let context = egui::Context::default();
    let mut dialog = OpenPathDialog::default();
    assert!(frame(&context, &mut dialog, 0.0, Vec::new()).0.is_none());
    dialog.open();
    let _ = frame(&context, &mut dialog, 0.05, Vec::new());
    let (_, output) = frame(&context, &mut dialog, 0.1, Vec::new());
    let texts = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(texts.iter().any(|text| text == "Open Project by Path"));
    assert!(
        texts
            .iter()
            .any(|text| text == "/path/to/project or ~/project")
    );
    assert!(context.memory(|memory| memory.has_focus(egui::Id::new(INPUT_ID))));
    assert!(
        frame(&context, &mut dialog, 0.2, vec![key(egui::Key::Enter)])
            .0
            .is_none(),
        "empty path does not confirm"
    );
    let _ = frame(&context, &mut dialog, 0.25, Vec::new());
    assert!(context.memory(|memory| memory.has_focus(egui::Id::new(INPUT_ID))));
    let (_, _) = frame(
        &context,
        &mut dialog,
        0.3,
        vec![egui::Event::Text("  ~/한글 project  ".into())],
    );
    let (result, _) = frame(&context, &mut dialog, 0.4, vec![key(egui::Key::Enter)]);
    assert_eq!(result.as_deref(), Some("~/한글 project"));
    let _ = frame(&context, &mut dialog, 0.5, Vec::new());
    assert!(context.memory(|memory| memory.has_focus(egui::Id::new(INPUT_ID))));
    assert!(
        frame(&context, &mut dialog, 0.6, vec![key(egui::Key::Enter)])
            .0
            .is_none(),
        "pending open is not submitted twice"
    );
    dialog.finish(false);
    assert!(dialog.is_open());
    assert_eq!(dialog.path, "  ~/한글 project  ");
    dialog.finish(true);
    assert!(!dialog.is_open());
    dialog.open();
    assert!(dialog.path.is_empty());
    let _ = frame(&context, &mut dialog, 1.0, Vec::new());
    let _ = frame(&context, &mut dialog, 1.1, vec![key(egui::Key::Escape)]);
    assert!(!dialog.is_open());
}

fn click(at: egui::Pos2) -> Vec<egui::Event> {
    let mut events = vec![egui::Event::PointerMoved(at)];
    events.extend([true, false].map(|pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }));
    events
}

fn node_rect(output: &egui::FullOutput, label: &str) -> Option<egui::Rect> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some(label))
        .and_then(|(_, node)| node.bounds())
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
}

const SETTLE_SECONDS: f64 = 0.3;
const OUTSIDE: egui::Pos2 = egui::pos2(4.0, 590.0);

#[test]
fn 경로_열기는_공용_대화상자로_x와_바깥_클릭과_취소로_닫히고_dialog_역할을_단다() {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut dialog = OpenPathDialog::default();
    let mut time = 0.0;
    let mut settle = |dialog: &mut OpenPathDialog, events| {
        time += SETTLE_SECONDS;
        let _ = frame(&context, dialog, time, events);
        time += SETTLE_SECONDS;
        frame(&context, dialog, time, Vec::new()).1
    };
    for close in ["Close", "Cancel", ""] {
        dialog.open();
        let output = settle(&mut dialog, Vec::new());
        assert!(
            output
                .platform_output
                .accesskit_update
                .as_ref()
                .unwrap()
                .nodes
                .iter()
                .any(|(_, node)| node.role() == egui::accesskit::Role::Dialog)
        );
        let at = if close.is_empty() {
            OUTSIDE
        } else {
            node_rect(&output, close)
                .unwrap_or_else(|| panic!("{close}"))
                .center()
        };
        settle(&mut dialog, click(at));
        assert!(!dialog.is_open(), "{close:?} closes the dialog");
    }
}

#[test]
fn 경로_열기_대화상자의_버튼은_원본_items_center_justify_center처럼_내용이_상자_가운데이고_나란한_버튼은_가운데와_높이가_같다()
 {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut dialog = OpenPathDialog::default();
    dialog.open();
    let _ = frame(&context, &mut dialog, SETTLE_SECONDS, Vec::new());
    let (_, output) = frame(&context, &mut dialog, SETTLE_SECONDS * 2.0, Vec::new());
    let buttons = crate::button_audit::buttons(
        &output,
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(SCREEN[0], SCREEN[1])),
    );
    let locale = locale();
    let missing = ["common.cancel", "app.openProject"]
        .into_iter()
        .map(|key| crate::presentation::message(&locale, key, &[]))
        .filter(|label| {
            !buttons
                .iter()
                .any(|button| button.label == *label && button.block().is_some())
        })
        .collect::<Vec<_>>();
    let findings = crate::button_audit::findings(&buttons, |_| true);
    assert!(
        missing.is_empty() && findings.is_empty(),
        "unmeasured {missing:?} in {buttons:#?}: {findings:#?}"
    );
}
