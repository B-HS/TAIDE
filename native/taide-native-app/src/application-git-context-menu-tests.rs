use eframe::egui;
use taide_model::ids::PaneId;
use taide_model::layout::PaneNode;

use super::base_tests::{Workspace, frame, nodes, settle, show_git, text, text_shapes, until};
use super::fixture;
use crate::application::NativeApplication;
use crate::application::auxiliary_window_tests::file_tab;
use crate::application::project_rail_tests::{isolated_state, launch};

const SECOND: &str = "test(fixture): second";
const FIRST: &str = "test(fixture): initial";
const ORIGINAL: &str = "one\n";
const EDITED: &str = "one\ntwo\n";
const CHANGE_ALL: &str = "Change All Occurrences";
const ANCHOR_SLACK: f32 = 12.0;
const LABEL_TOLERANCE: f32 = 1.0;
const BLANK_BELOW_ROW: f32 = 48.0;
const FILLER_RIGHT_OF_TAB: f32 = 48.0;
const NEUTRAL_INSET: f32 = 40.0;
const SCREEN: egui::Vec2 = egui::vec2(1280.0, 800.0);

#[derive(Clone)]
struct Target {
    name: &'static str,
    position: egui::Pos2,
    probe: String,
    excluded: Vec<String>,
}

fn press(position: egui::Pos2, button: egui::PointerButton, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(position),
        egui::Event::PointerButton {
            pos: position,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn menu_items(output: &egui::FullOutput) -> Vec<(egui::Rect, String)> {
    output
        .platform_output
        .accesskit_update
        .iter()
        .flat_map(|update| update.nodes.iter())
        .filter(|(_, node)| node.role() == egui::accesskit::Role::MenuItem)
        .filter_map(|(_, node)| {
            let bounds = node.bounds()?;
            Some((
                egui::Rect::from_min_max(
                    egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                    egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
                ),
                node.label()?.to_owned(),
            ))
        })
        .collect()
}

fn shows(output: &egui::FullOutput, label: &str) -> bool {
    menu_items(output)
        .iter()
        .any(|(_, item)| item == label || item.starts_with(&format!("{label} ")))
}

fn is_anchored_at(output: &egui::FullOutput, position: egui::Pos2) -> bool {
    let Some(menu) = menu_items(output)
        .into_iter()
        .map(|(rect, _)| rect)
        .reduce(|menu, rect| menu.union(rect))
    else {
        return false;
    };
    [
        menu.left_top(),
        menu.right_top(),
        menu.left_bottom(),
        menu.right_bottom(),
    ]
    .into_iter()
    .any(|corner| (corner - position).length() <= ANCHOR_SLACK)
}

fn assert_items_without_icons(output: &egui::FullOutput, menu: &str) {
    let items = menu_items(output);
    assert!(items.len() > 1, "{menu}: {items:?}");
    let lefts: Vec<_> = items
        .iter()
        .map(|(row, label)| {
            let shape = text_shapes(output, label)
                .find(|shape| row.contains(shape.visual_bounding_rect().center()))
                .unwrap_or_else(|| panic!("{menu}: no label {label} in {row:?}"));
            assert!(
                (shape.pos.x - (row.left() + taide_native_ui::ui_menu::ITEM_PADDING.x)).abs()
                    <= LABEL_TOLERANCE,
                "{menu}: {label} starts at {} in {row:?}",
                shape.pos.x
            );
            let before_label = egui::Rect::from_x_y_ranges(row.left()..=shape.pos.x, row.y_range());
            assert!(
                !output.shapes.iter().any(|clipped| matches!(
                    &clipped.shape,
                    egui::Shape::Mesh(mesh) if before_label.contains_rect(mesh.calc_bounds())
                )),
                "{menu}: an icon before {label}"
            );
            shape.pos.x
        })
        .collect();
    assert!(
        lefts
            .iter()
            .all(|left| (left - lefts[0]).abs() <= f32::EPSILON),
        "{menu}: {lefts:?}"
    );
}

fn check(
    application: &mut NativeApplication,
    context: &egui::Context,
    target: &Target,
    neutral: egui::Pos2,
) {
    let secondary = egui::PointerButton::Secondary;
    frame(
        application,
        context,
        press(target.position, secondary, true),
    );
    let held = frame(application, context, Vec::new());
    assert!(
        shows(&held, &target.probe),
        "{}: the press did not open its menu: {:?}",
        target.name,
        menu_items(&held)
    );
    for excluded in &target.excluded {
        assert!(
            !shows(&held, excluded),
            "{}: the previous menu stayed",
            target.name
        );
    }
    assert!(
        is_anchored_at(&held, target.position),
        "{}: the menu is not at the press {:?}: {:?}",
        target.name,
        target.position,
        menu_items(&held)
    );
    frame(
        application,
        context,
        press(target.position, secondary, false),
    );
    let released = frame(application, context, Vec::new());
    assert!(
        shows(&released, &target.probe),
        "{}: the release closed it",
        target.name
    );
    let primary = egui::PointerButton::Primary;
    frame(application, context, press(neutral, primary, true));
    let outside = frame(application, context, Vec::new());
    assert!(
        menu_items(&outside).is_empty(),
        "{}: the press outside did not close the menu before the release: {:?}",
        target.name,
        menu_items(&outside)
    );
    frame(application, context, press(neutral, primary, false));
    frame(
        application,
        context,
        press(target.position, secondary, true),
    );
    frame(
        application,
        context,
        press(target.position, secondary, false),
    );
    let reopened = frame(application, context, Vec::new());
    assert!(
        shows(&reopened, &target.probe),
        "{}: not reopened",
        target.name
    );
}

fn target(name: &'static str, position: egui::Pos2, probe: &str, excluded: &[&str]) -> Target {
    Target {
        name,
        position,
        probe: probe.to_owned(),
        excluded: excluded.iter().map(|label| (*label).to_owned()).collect(),
    }
}

fn row_in_sidebar(
    output: &egui::FullOutput,
    label: &str,
    sidebar_right: f32,
) -> Option<egui::Rect> {
    nodes(output, label)
        .find(|(rect, node)| rect.right() <= sidebar_right && node.toggled().is_some())
        .map(|(rect, _)| rect)
        .or_else(|| {
            nodes(output, label)
                .find(|(rect, _)| rect.right() <= sidebar_right)
                .map(|(rect, _)| rect)
        })
}

#[test]
fn 실제_app_우클릭_메뉴는_macos에서_누를_때_그_자리에_열고_다른_대상_누름에_옮겨_열고_메뉴_밖_누름에_놓기_전에_닫는다()
 {
    let mut workspace = Workspace::new("context-menus", &["alpha"]);
    let (root, empty) = (workspace.roots[0].clone(), workspace.empty.clone());
    fixture::repository(&root, &empty, &[("a.txt", ORIGINAL), ("b.txt", ORIGINAL)]);
    std::fs::write(root.join("a.txt"), EDITED).unwrap();
    workspace.git(0, &["commit", "-am", SECOND]);
    std::fs::write(root.join("a.txt"), ORIGINAL).unwrap();
    std::fs::write(root.join("b.txt"), EDITED).unwrap();
    let state = workspace.state(isolated_state(workspace.data.clone()));
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&workspace.projects[0]).unwrap();
        let pane = PaneId::new();
        let tabs = vec![file_tab(&root.join("a.txt")), file_tab(&root.join("b.txt"))];
        let active = Some(tabs[0].id.clone());
        layout.root = PaneNode::Leaf {
            id: pane.clone(),
            tabs,
            active,
        };
        layout.focused_pane = pane;
    }
    let context = launch(&mut workspace.fixture, state);
    context.set_os(egui::os::OperatingSystem::Mac);
    let application = workspace.fixture.application.as_mut().unwrap();
    let [
        tab_probe,
        bar_probe,
        rail_probe,
        row_probe,
        blank_probe,
        change_probe,
        graph_probe,
    ] = [
        "tab.closeOthers",
        "tab.openWelcome",
        "project.close",
        "explorer.delete",
        "explorer.newFolder",
        "git.discard",
        "git.revert",
    ]
    .map(|key| text(application, key));
    let files = until(
        application,
        &context,
        "files view and editor text",
        |_, output| {
            nodes(output, "b.txt").count() >= 2
                && output.shapes.iter().any(|clipped| {
                    matches!(&clipped.shape, egui::Shape::Text(text)
                    if text.galley.text().trim_end() == ORIGINAL.trim_end()
                        && text.pos.x > SCREEN.x / 4.0)
                })
        },
    );
    let tab_bar_bottom = taide_native_ui::shell::TITLE_HEIGHT + taide_native_ui::shell::TAB_HEIGHT;
    let tab = nodes(&files, "a.txt")
        .find(|(rect, _)| rect.bottom() <= tab_bar_bottom + 1.0)
        .map(|(rect, _)| rect)
        .expect("a.txt tab");
    let second_tab = nodes(&files, "b.txt")
        .find(|(rect, _)| rect.bottom() <= tab_bar_bottom + 1.0)
        .map(|(rect, _)| rect)
        .expect("b.txt tab");
    let row = row_in_sidebar(&files, "b.txt", tab.left()).expect("b.txt explorer row");
    let rail = nodes(&files, "alpha")
        .find(|(rect, _)| rect.right() <= taide_native_ui::shell::PROJECT_RAIL_WIDTH)
        .map(|(rect, _)| rect)
        .expect("rail project");
    let blank = egui::pos2(row.center().x, row.bottom() + BLANK_BELOW_ROW);
    let neutral = egui::pos2(row.center().x, SCREEN.y - NEUTRAL_INSET * 2.0);
    let editor = egui::pos2((tab.left() + SCREEN.x) / 2.0, SCREEN.y / 4.0);
    let filler = egui::pos2(
        second_tab.right() + FILLER_RIGHT_OF_TAB,
        second_tab.center().y,
    );
    let targets = [
        target("editor", editor, CHANGE_ALL, &[]),
        target(
            "explorer blank",
            blank,
            &blank_probe,
            &[CHANGE_ALL, &row_probe],
        ),
        target("explorer row", row.center(), &row_probe, &[CHANGE_ALL]),
        target("rail project", rail.center(), &rail_probe, &[&row_probe]),
        target("tab bar", filler, &bar_probe, &[&rail_probe]),
        target("tab", tab.center(), &tab_probe, &[&bar_probe]),
    ];
    for target in &targets {
        check(application, &context, target, neutral);
    }
    frame(
        application,
        &context,
        press(neutral, egui::PointerButton::Primary, true),
    );
    frame(
        application,
        &context,
        press(neutral, egui::PointerButton::Primary, false),
    );
    settle(application, &context);

    show_git(application, &context);
    let git = until(application, &context, "git rows", |_, output| {
        row_in_sidebar(output, "b.txt", tab.left()).is_some()
            && nodes(output, SECOND).next().is_some()
            && nodes(output, FIRST).next().is_some()
    });
    let change = row_in_sidebar(&git, "b.txt", tab.left()).unwrap();
    let other_change = row_in_sidebar(&git, "a.txt", tab.left()).unwrap();
    let commit = |summary| {
        nodes(&git, summary)
            .find(|(_, node)| node.toggled().is_some())
            .map(|(rect, _)| rect)
            .unwrap()
    };
    let (second_commit, first_commit) = (commit(SECOND), commit(FIRST));
    let git_neutral = egui::pos2(
        SCREEN.x - NEUTRAL_INSET * 4.0,
        SCREEN.y - NEUTRAL_INSET * 2.0,
    );
    let git_targets = [
        target("git graph row", first_commit.center(), &graph_probe, &[]),
        target(
            "another git graph row",
            second_commit.center(),
            &graph_probe,
            &[],
        ),
        target(
            "git change row",
            change.center(),
            &change_probe,
            &[&graph_probe],
        ),
        target(
            "another git change row",
            other_change.center(),
            &change_probe,
            &[&graph_probe],
        ),
    ];
    for target in &git_targets {
        check(application, &context, target, git_neutral);
        let shown = until(application, &context, "the menu settles", |_, _| {
            !taide_native_ui::ui_menu::is_moving(&context)
        });
        assert_items_without_icons(&shown, target.name);
    }
    frame(
        application,
        &context,
        press(git_neutral, egui::PointerButton::Primary, true),
    );
    frame(
        application,
        &context,
        press(git_neutral, egui::PointerButton::Primary, false),
    );
    settle(application, &context);

    context.set_os(egui::os::OperatingSystem::Windows);
    for target in &git_targets[..2] {
        let secondary = egui::PointerButton::Secondary;
        frame(
            application,
            &context,
            press(target.position, secondary, true),
        );
        let held = frame(application, &context, Vec::new());
        assert!(
            menu_items(&held).is_empty(),
            "{}: Windows opens the menu on the release",
            target.name
        );
        frame(
            application,
            &context,
            press(target.position, secondary, false),
        );
        let released = frame(application, &context, Vec::new());
        assert!(
            shows(&released, &target.probe),
            "{}: Windows release",
            target.name
        );
        assert!(
            is_anchored_at(&released, target.position),
            "{}",
            target.name
        );
        frame(
            application,
            &context,
            press(git_neutral, egui::PointerButton::Primary, true),
        );
        frame(
            application,
            &context,
            press(git_neutral, egui::PointerButton::Primary, false),
        );
    }
}
