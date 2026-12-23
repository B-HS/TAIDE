use super::*;
use crate::modal::FocusReturn;
use crate::ui_dialog::{self, Alert, Size, Variant};
use crate::ui_menu;
use crate::ui_tokens::Tokens;

const SCREEN: egui::Vec2 = egui::vec2(800.0, 600.0);
const TRIGGER: Rect = Rect::from_min_max(egui::pos2(20.0, 20.0), egui::pos2(60.0, 40.0));
const NEXT: Rect = Rect::from_min_max(egui::pos2(20.0, 60.0), egui::pos2(60.0, 80.0));
const ROW: Rect = Rect::from_min_max(egui::pos2(20.0, 300.0), egui::pos2(220.0, 320.0));
const AWAY: Pos2 = egui::pos2(700.0, 40.0);
const LABEL: &str = "Synthetic trigger tooltip";
const ITEM: &str = "Synthetic item";
const FRAME_SECONDS: f64 = 1.0 / 60.0;
const SETTLE_FRAMES: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Closed {
    MenuByEscape,
    MenuByItem,
    AlertByEscape,
    PaletteByEscape,
}

struct Scene {
    context: Context,
    provider: Provider,
    time: f64,
    trigger: Id,
    item: Option<Rect>,
    palette: FocusReturn,
    is_alert_shown: bool,
}

impl Scene {
    fn new() -> Self {
        let context = Context::default();
        context.set_os(egui::os::OperatingSystem::Mac);
        crate::ui_focus::install(&context);
        Self {
            context,
            provider: Provider::default(),
            time: 0.0,
            trigger: Id::new("restored-focus-trigger"),
            item: None,
            palette: FocusReturn::default(),
            is_alert_shown: false,
        }
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += FRAME_SECONDS;
        let context = self.context.clone();
        let appearance = Appearance {
            background: Color32::BLACK,
            border: Color32::GRAY,
            foreground: Color32::WHITE,
        };
        let tokens = Tokens::resolve(&context);
        let mut output = context.run_ui(
            egui::RawInput {
                time: Some(self.time),
                focused: true,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                events,
                ..Default::default()
            },
            |ui| {
                self.provider.begin_frame(ui.ctx());
                let trigger = ui.interact(TRIGGER, self.trigger, egui::Sense::click());
                if trigger.clicked() {
                    trigger.request_focus();
                }
                self.provider
                    .show(&trigger, LABEL, egui::RectAlign::BOTTOM, &appearance);
                ui.interact(NEXT, Id::new("restored-focus-next"), egui::Sense::click());
                let row = ui.interact(ROW, Id::new("restored-focus-row"), egui::Sense::click());
                self.item = ui_menu::context_menu(&row, |ui, menu| {
                    menu.item(ui, ui_menu::Item::new(ITEM)).rect
                })
                .map(|shown| shown.inner);
                if self.is_alert_shown {
                    let alert = Alert {
                        title: LABEL,
                        description: LABEL,
                        cancel: ITEM,
                        actions: &[(LABEL, Variant::Default)],
                        size: Size::Default,
                    };
                    let shown = ui_dialog::alert_retained(
                        ui.ctx(),
                        Id::new("restored-focus-alert"),
                        &alert,
                        &tokens,
                        true,
                    );
                    self.is_alert_shown = shown.choice.is_none();
                }
                self.palette.settle(ui.ctx());
                self.provider.finish_frame(ui.ctx());
            },
        );
        output.textures_delta.clear();
    }

    fn settle(&mut self) {
        for _ in 0..SETTLE_FRAMES {
            self.frame(Vec::new());
        }
    }

    fn press(&mut self, at: Pos2, button: egui::PointerButton) {
        self.frame(vec![Event::PointerMoved(at)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos: at,
                button,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
    }

    fn key(&mut self, key: egui::Key, modifiers: egui::Modifiers) {
        for pressed in [true, false] {
            self.frame(vec![Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers,
            }]);
        }
    }

    fn open_and_close(&mut self, closed: Closed) {
        match closed {
            Closed::MenuByEscape | Closed::MenuByItem => {
                self.press(ROW.center(), egui::PointerButton::Secondary);
                self.settle();
                let item = self.item.expect("the menu is open");
                if closed == Closed::MenuByItem {
                    self.press(item.center(), egui::PointerButton::Primary);
                } else {
                    self.key(egui::Key::Escape, egui::Modifiers::NONE);
                }
            }
            Closed::AlertByEscape => {
                self.is_alert_shown = true;
                self.settle();
                self.key(egui::Key::Escape, egui::Modifiers::NONE);
                assert!(!self.is_alert_shown);
            }
            Closed::PaletteByEscape => {
                self.palette.capture(&self.context);
                self.context
                    .memory_mut(|memory| memory.request_focus(Id::new("restored-focus-next")));
                self.settle();
                self.palette.release(&self.context, true);
            }
        }
    }

    fn open_trigger(&self) -> Option<Id> {
        self.provider
            .inspection_open_trigger(ViewportId::ROOT)
            .flatten()
    }

    fn focused(&self) -> Option<Id> {
        self.context.memory(|memory| memory.focused())
    }
}

#[test]
fn 메뉴와_대화상자와_팔레트가_닫히며_돌려준_초점은_마우스로_누른_단추의_tooltip을_열지_않고_tab으로_옮긴_초점은_연다()
 {
    let mut failures = Vec::new();
    for closed in [
        Closed::MenuByEscape,
        Closed::MenuByItem,
        Closed::AlertByEscape,
        Closed::PaletteByEscape,
    ] {
        let mut scene = Scene::new();
        scene.frame(Vec::new());
        scene.press(TRIGGER.center(), egui::PointerButton::Primary);
        scene.frame(vec![Event::PointerMoved(AWAY)]);
        scene.settle();
        assert_eq!(
            (scene.focused(), scene.open_trigger()),
            (Some(scene.trigger), None)
        );

        scene.open_and_close(closed);
        scene.frame(vec![Event::PointerMoved(AWAY)]);
        let mut opened = 0;
        for _ in 0..SETTLE_FRAMES {
            scene.frame(Vec::new());
            opened += usize::from(scene.open_trigger().is_some());
        }
        if opened > 0 {
            failures.push(format!(
                "{closed:?}: the tooltip is open for {opened} frames"
            ));
        }
        assert_eq!(scene.focused(), Some(scene.trigger), "{closed:?}");

        scene.key(egui::Key::Tab, egui::Modifiers::NONE);
        scene.settle();
        assert_ne!(scene.focused(), Some(scene.trigger), "{closed:?}");
        scene.key(egui::Key::Tab, egui::Modifiers::SHIFT);
        scene.settle();
        assert_eq!(scene.focused(), Some(scene.trigger), "{closed:?}");
        if scene.open_trigger() != Some(scene.trigger) {
            failures.push(format!("{closed:?}: Tab does not open the tooltip"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
