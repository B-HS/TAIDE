use super::*;

const SCREEN: Vec2 = Vec2::new(300.0, 200.0);
const WIDGET: Rect = Rect::from_min_max(Pos2::new(50.0, 40.0), Pos2::new(250.0, 160.0));
const COLOR: Color32 = Color32::from_rgb(200, 100, 50);
const TICK: f64 = 0.05;

struct Scene {
    context: Context,
    time: f64,
    is_shown: bool,
    repaint: Duration,
}

impl Scene {
    fn new() -> Self {
        Self {
            context: Context::default(),
            time: 0.0,
            is_shown: true,
            repaint: Duration::MAX,
        }
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> [f32; 2] {
        self.time += TICK;
        let mut output = self.context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                time: Some(self.time),
                events,
                ..Default::default()
            },
            |ui| {
                if self.is_shown {
                    let corner = Corner {
                        above: false,
                        left: false,
                    };
                    let widget = Id::new("widget");
                    edges(ui, widget, WIDGET, corner, Sense::DRAG, Some(COLOR));
                }
            },
        );
        output.textures_delta.clear();
        self.repaint = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        let opacity = |is_side: bool| {
            output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    egui::Shape::Rect(rect) if (rect.rect.width() == SIZE) == is_side => {
                        Some(f32::from(rect.fill.r()) / f32::from(COLOR.r()))
                    }
                    _ => None,
                })
                .unwrap_or(0.0)
        };
        [opacity(true), opacity(false)]
    }

    fn after(&mut self, seconds: f64) -> [f32; 2] {
        let mut opacity = [0.0; 2];
        for _ in 0..(seconds / TICK).round() as usize {
            opacity = self.frame(Vec::new());
        }
        opacity
    }
}

fn moved(position: Pos2) -> Vec<egui::Event> {
    vec![egui::Event::PointerMoved(position)]
}

fn button(position: Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(position),
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

#[test]
fn hover_색은_300ms_뒤에_100ms_동안_ease_out으로_나타나고_떠나면_같은_시간에_사라진다() {
    let mut scene = Scene::new();
    scene.after(TICK * 2.0);
    assert_eq!(scene.frame(moved(WIDGET.right_center())), [0.0, 0.0]);
    assert_eq!(scene.after(TICK * 2.0), [0.0, 0.0]);
    assert!(
        scene.repaint > Duration::from_millis(150) && scene.repaint <= Duration::from_millis(200),
        "{:?}",
        scene.repaint
    );
    assert_eq!(scene.after(0.15), [0.0, 0.0]);
    scene.after(TICK * 2.0);
    let [middle, _] = scene.frame(Vec::new());
    assert!(middle > 0.5, "ease-out is past half at half time: {middle}");
    assert_eq!(scene.after(TICK * 2.0), [1.0, 0.0]);
    scene.frame(moved(WIDGET.center()));
    let [fading, _] = scene.frame(Vec::new());
    assert!(fading > 0.0 && fading < 0.5, "{fading}");
    assert_eq!(scene.after(TICK * 2.0), [0.0, 0.0]);
    assert!(
        scene.repaint > Duration::from_secs(1),
        "{:?}",
        scene.repaint
    );
}

#[test]
fn 색은_4px_sash_위에서만_나타나고_egui가_넓혀_잡는_자리에서는_커서만_바뀐다() {
    let mut scene = Scene::new();
    scene.after(TICK * 2.0);
    let beside = WIDGET.right_center() + Vec2::new(SIZE, 0.0);
    scene.frame(moved(beside));
    assert_eq!(scene.after(1.0), [0.0, 0.0]);
    let side = scene
        .context
        .read_response(edge_id(Id::new("widget"), (true, false)))
        .unwrap();
    assert!(side.hovered());
}

#[test]
fn 모서리는_두_변을_함께_물들이고_옆_변에서_모서리로_옮기면_옆_변은_다시_300ms를_센다() {
    let mut scene = Scene::new();
    scene.after(TICK * 2.0);
    let corner = WIDGET.right_bottom();
    scene.frame(moved(corner));
    assert_eq!(scene.after(0.5), [1.0, 1.0]);
    scene.frame(moved(WIDGET.right_center()));
    assert_eq!(scene.after(0.2), [0.0, 0.0]);
    assert_eq!(scene.after(0.3), [1.0, 0.0]);
    scene.frame(moved(corner));
    assert_eq!(scene.after(0.2), [0.0, 0.0]);
    assert_eq!(scene.after(0.3), [1.0, 1.0]);
    scene.frame(moved(WIDGET.center_bottom()));
    assert_eq!(scene.after(0.2), [0.0, 1.0]);
    scene.frame(moved(corner));
    assert_eq!(scene.after(0.1), [0.0, 1.0]);
}

#[test]
fn 누르는_동안은_지연_없이_물들고_끄는_중에_돌아온_자리에서_놓으면_색이_남는다() {
    let mut scene = Scene::new();
    scene.after(TICK * 2.0);
    let side = WIDGET.right_center();
    scene.frame(button(side, true));
    assert_eq!(scene.after(TICK * 2.0), [1.0, 0.0]);
    scene.frame(moved(WIDGET.center()));
    assert_eq!(scene.after(0.2), [1.0, 0.0]);
    scene.frame(moved(side));
    scene.frame(button(side, false));
    assert_eq!(scene.after(TICK), [1.0, 0.0]);
    scene.frame(moved(WIDGET.center()));
    assert_eq!(scene.after(0.2), [0.0, 0.0]);
    scene.frame(button(side, true));
    scene.frame(moved(WIDGET.center()));
    scene.frame(button(WIDGET.center(), false));
    assert_eq!(scene.after(0.2), [0.0, 0.0]);
}

#[test]
fn 사라졌다_다시_나타난_위젯은_포인터가_그대로여도_색과_지연을_처음부터_센다() {
    let mut scene = Scene::new();
    scene.after(TICK * 2.0);
    scene.frame(moved(WIDGET.right_center()));
    assert_eq!(scene.after(0.5), [1.0, 0.0]);
    scene.is_shown = false;
    scene.after(TICK * 3.0);
    scene.is_shown = true;
    assert_eq!(scene.after(0.25), [0.0, 0.0]);
    assert_eq!(scene.after(0.3), [1.0, 0.0]);
}
