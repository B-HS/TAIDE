use super::*;
use crate::navigation_icons::Icons;
use taide_model::{ids::PaneId, layout::AuxWindowLayout, paths::AppPaths};

type Views = super::Views<crate::search_panel::Panel, crate::search_panel::Request>;

#[test]
fn 보기는_슬롯별로_남아_프로젝트를_바꿔도_유지되고_슬롯이_닫힐_때만_폐기한다() {
    let first = ProjectId::new();
    let second = ProjectId::new();
    let left = ShellSlotId::new();
    let right = ShellSlotId::new();
    let mut views = Views::default();
    views.entry(&first, &left).view = View::Outline;
    views.entry(&second, &right).view = View::Outline;
    assert_eq!(views.entry(&first, &left).view, View::Outline);
    assert_eq!(views.entry(&second, &left).view, View::Outline);
    let tree = ShellSlotTree::Leaf {
        slot_id: right.clone(),
        project_id: second.clone(),
    };
    views.reconcile(Some(&tree), &HashMap::new());
    assert_eq!(views.entries.len(), 1);
    assert_eq!(views.entry(&second, &right).view, View::Outline);
    let auxiliary = ShellSlotId::new();
    views.entry(&first, &auxiliary).view = View::Outline;
    views.reconcile(None, &HashMap::from([(auxiliary.clone(), first.clone())]));
    assert_eq!(views.entries.len(), 1);
    assert_eq!(views.entry(&first, &auxiliary).view, View::Outline);
    views.reconcile(None, &HashMap::from([(auxiliary.clone(), second.clone())]));
    assert_eq!(views.entry(&second, &auxiliary).view, View::Outline);
    views.reconcile(None, &HashMap::new());
    assert!(views.entries.is_empty());
    assert_eq!(views.entry(&second, &right).view, View::Files);
}

#[test]
fn outline_집중_트리는_현재_프로젝트와_보조_창_slot의_pane만_사용한다() {
    const AUX_SLOT: u32 = 4;
    let project = ProjectId::new();
    let mut layout = taide_layout::service::default_layout();
    let auxiliary = PaneId::new();
    layout.auxiliary_windows.push(AuxWindowLayout {
        slot: AUX_SLOT,
        root: PaneNode::Leaf {
            id: auxiliary.clone(),
            tabs: Vec::new(),
            active: None,
        },
        focused_pane: auxiliary.clone(),
    });
    assert_eq!(
        window_tree(&project, &layout, &WindowScope::Main)
            .unwrap()
            .1,
        &layout.focused_pane
    );
    let scope = WindowScope::Auxiliary {
        project: project.clone(),
        slot: AUX_SLOT,
    };
    assert_eq!(
        window_tree(&project, &layout, &scope).unwrap().1,
        &auxiliary
    );
    assert!(window_tree(&ProjectId::new(), &layout, &scope).is_none());
    layout.auxiliary_windows.clear();
    assert!(window_tree(&project, &layout, &scope).is_none());
}

#[test]
fn 파일과_아웃라인_진입_버튼은_실제_높이와_focus와_클릭_선택을_보존한다() {
    const SCREEN_WIDTH: f32 = 300.0;
    const SCREEN_HEIGHT: f32 = 140.0;
    let state = taide_runtime::AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-sidebar-theme-{}", ProjectId::new())),
    ));
    let theme =
        taide_runtime::theme_actions::theme_get(&state, "vscode-dark-modern".into()).unwrap();
    let appearance = Appearance::new(&theme).unwrap();
    let locale = ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        warnings: Vec::new(),
        messages: serde_json::from_str(include_str!(
            "../../../crates/taide-locale/resources/locales/en.json"
        ))
        .unwrap(),
    };
    let ctx = egui::Context::default();
    let mut icons = Icons::new().unwrap();
    let mut views = Views::default();
    let project = ProjectId::new();
    let slot = ShellSlotId::new();
    let mut responses = Vec::new();
    let mut events = Vec::new();
    for frame in 0..3 {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
                )),
                events: std::mem::take(&mut events),
                ..Default::default()
            },
            |ui| {
                responses = views
                    .entry(&project, &slot)
                    .switch(
                        ui,
                        Id::new("sidebar-test"),
                        &locale,
                        &appearance,
                        &mut icons,
                    )
                    .unwrap();
            },
        );
        output.textures_delta.clear();
        if frame == 2 {
            assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(painted) if painted.rect == responses[3].1.rect && painted.fill == appearance.selected && painted.corner_radius == egui::CornerRadius::same(BUTTON_RADIUS))), "클릭한 프레임에 아웃라인이 4px 모서리 선택색이어야 한다");
        }
        assert_eq!(responses.len(), 4);
        assert!(responses.iter().all(|(_, response)| response.rect.size()
            == vec2(BUTTON_SIZE, BUTTON_SIZE)
            && response.sense.is_focusable()));
        if frame == 0 {
            let pos = responses[3].1.rect.center();
            events = vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ];
        }
        if frame == 1 {
            let pos = responses[3].1.rect.center();
            events = vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }];
        }
    }
    assert_eq!(views.entry(&project, &slot).view, View::Outline);
    assert_eq!(
        ctx.memory(|memory| memory.focused()),
        Some(responses[3].1.id)
    );
}

#[test]
fn 네_보기_전환은_원본_순서_탭목록_이름과_키보드_선택을_slot별로_보존한다() {
    const SCREEN_WIDTH: f32 = 300.0;
    const SCREEN_HEIGHT: f32 = 140.0;
    let state = taide_runtime::AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-sidebar-views-{}", ProjectId::new())),
    ));
    let theme =
        taide_runtime::theme_actions::theme_get(&state, "vscode-dark-modern".into()).unwrap();
    let appearance = Appearance::new(&theme).unwrap();
    let locale = ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        warnings: Vec::new(),
        messages: serde_json::from_str(include_str!(
            "../../../crates/taide-locale/resources/locales/en.json"
        ))
        .unwrap(),
    };
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut icons = Icons::new().unwrap();
    let mut views = Views::default();
    let project = ProjectId::new();
    let slot = ShellSlotId::new();
    let other = ShellSlotId::new();
    let mut run = |views: &mut Views, slot: &ShellSlotId, events: Vec<egui::Event>| {
        let mut responses = Vec::new();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                responses = views
                    .entry(&project, slot)
                    .switch(
                        ui,
                        Id::new(("sidebar-views", slot)),
                        &locale,
                        &appearance,
                        &mut icons,
                    )
                    .unwrap();
            },
        );
        output.textures_delta.clear();
        (responses, output)
    };
    let (responses, output) = run(&mut views, &slot, Vec::new());
    assert_eq!(
        responses.iter().map(|(view, _)| *view).collect::<Vec<_>>(),
        [View::Files, View::Search, View::Git, View::Outline]
    );
    for (index, (_, response)) in responses.iter().enumerate() {
        assert_eq!(
            response.rect.left(),
            PADDING + index as f32 * (BUTTON_SIZE + GAP)
        );
    }
    let nodes = &output.platform_output.accesskit_update.unwrap().nodes;
    assert!(
        nodes
            .iter()
            .any(|(_, node)| node.role() == egui::accesskit::Role::TabList
                && node.label() == Some("Switch sidebar view")),
        "the switcher is the original tablist with its label"
    );
    let labels = ["Explorer", "Search", "Git", "Outline"];
    for label in labels {
        assert!(
            nodes
                .iter()
                .any(|(_, node)| node.role() == egui::accesskit::Role::Tab
                    && node.label() == Some(label)),
            "{label}"
        );
    }
    ctx.memory_mut(|memory| memory.request_focus(responses[2].1.id));
    let _ = run(&mut views, &slot, Vec::new());
    let enter = [true, false]
        .into_iter()
        .map(|pressed| egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        })
        .collect();
    let _ = run(&mut views, &slot, enter);
    let (responses, output) = run(&mut views, &slot, Vec::new());
    assert_eq!(views.entry(&project, &slot).view, View::Git);
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Rect(painted) if painted.rect == responses[2].1.rect && painted.fill == appearance.selected)));
    let nodes = &output.platform_output.accesskit_update.unwrap().nodes;
    assert!(nodes.iter().any(|(_, node)| node.label() == Some("Git")
        && node.role() == egui::accesskit::Role::Tab
        && node.is_selected() == Some(true)));
    let _ = run(&mut views, &other, Vec::new());
    assert_eq!(views.entry(&project, &other).view, View::Files);
    views.entry(&project, &other).view = View::Search;
    assert_eq!(views.entry(&project, &slot).view, View::Git);
    assert_eq!(views.entry(&project, &other).view, View::Search);
}

#[test]
fn 보기_전환_줄은_원본_h_9_border_b처럼_다음_본문을_바로_아래에_두고_하단선을_줄_안_마지막_1px에_그린다()
 {
    const SCREEN_WIDTH: f32 = 300.0;
    const SCREEN_HEIGHT: f32 = 140.0;
    const BODY_HEIGHT: f32 = 32.0;
    const ORIGINAL_SWITCH_ROW_PX: f32 = 36.0;
    const CSS_BORDER_WIDTH: f32 = 1.0;
    const RETINA_PIXELS_PER_POINT: f32 = 2.0;
    let state = taide_runtime::AppState::new(AppPaths::new(
        std::env::temp_dir().join(format!("taide-sidebar-gap-{}", ProjectId::new())),
    ));
    let theme = taide_runtime::theme_actions::theme_get(&state, "catppuccin-mocha".into()).unwrap();
    let appearance = Appearance::new(&theme).unwrap();
    let tab_border = crate::presentation::color(&theme, "tabBar.tabBorder").unwrap();
    let locale = ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        warnings: Vec::new(),
        messages: serde_json::from_str(include_str!(
            "../../../crates/taide-locale/resources/locales/en.json"
        ))
        .unwrap(),
    };
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut icons = Icons::new().unwrap();
    let mut views = Views::default();
    let (project, slot) = (ProjectId::new(), ShellSlotId::new());
    let mut body = Rect::NOTHING;
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                vec2(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            ..Default::default()
        },
        |ui| {
            views
                .entry(&project, &slot)
                .switch(ui, Id::new("sidebar-gap"), &locale, &appearance, &mut icons)
                .unwrap();
            body = ui
                .allocate_exact_size(vec2(ui.available_width(), BODY_HEIGHT), Sense::hover())
                .0;
        },
    );
    output.textures_delta.clear();
    let switch = output
        .platform_output
        .accesskit_update
        .as_ref()
        .and_then(|update| {
            update
                .nodes
                .iter()
                .find(|(_, node)| node.role() == egui::accesskit::Role::TabList)
        })
        .and_then(|(_, node)| node.bounds())
        .map(|bounds| {
            Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .expect("the switcher tablist");
    let mut failures = Vec::new();
    if switch.height() != ORIGINAL_SWITCH_ROW_PX {
        failures.push(format!("switch {switch:?} is not h-9"));
    }
    if body.top() != switch.bottom() {
        failures.push(format!(
            "body {body:?} does not start right below the switch {switch:?}"
        ));
    }
    let lines = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::LineSegment { points, stroke }
                if points[0].y == points[1].y
                    && stroke.color == appearance.sidebar_border
                    && points[0].x.min(points[1].x) == switch.left()
                    && points[0].x.max(points[1].x) == switch.right() =>
            {
                Some((points[0].y, *stroke))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [(y, stroke)] = lines.as_slice() else {
        panic!("one switch bottom line: {lines:?}, {failures:#?}")
    };
    if stroke.color != tab_border {
        failures.push(format!("line {stroke:?} is not tabBar.tabBorder"));
    }
    let inside = egui::Rangef::new(switch.bottom() - CSS_BORDER_WIDTH, switch.bottom());
    for pixels_per_point in [1.0, RETINA_PIXELS_PER_POINT] {
        let mut center = *y;
        stroke.round_center_to_pixel(pixels_per_point, &mut center);
        let rows = egui::Rangef::new(center - stroke.width / 2.0, center + stroke.width / 2.0);
        if rows != inside {
            failures.push(format!("ppp={pixels_per_point}: line rows {rows:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

fn running_panel(
    streams: &crate::search_stream::Streams,
    slot: &ShellSlotId,
) -> crate::search_panel::Panel {
    let mut panel = crate::search_panel::Panel::new(crate::search_stream::Session {
        owner: "native-main".into(),
        id: format!("search-panel-{slot}"),
    });
    panel.begin_unsubmitted_run(streams);
    panel
}

#[test]
fn 검색_요청은_slot의_프로젝트가_바뀌면_버려지고_실행_중인_검색은_취소_목록에_남는다() {
    let streams = crate::search_stream::Streams::default();
    let mut views = Views::default();
    let (first, second, slot) = (ProjectId::new(), ProjectId::new(), ShellSlotId::new());
    let showing = |project: &ProjectId| ShellSlotTree::Leaf {
        slot_id: slot.clone(),
        project_id: project.clone(),
    };
    let sidebar = views.entry(&first, &slot);
    sidebar.request_search(crate::search_panel::Request::default());
    sidebar.search_request = Some(crate::search_panel::Request {
        scope_dir: Some("src".into()),
        ..Default::default()
    });
    sidebar.search = Some(running_panel(&streams, &slot));
    assert!(views.entry(&first, &slot).search_request.is_some());
    assert!(views.take_cancelled().is_empty());

    assert!(views.entry(&second, &slot).search_request.is_none());
    let cancelled = views.take_cancelled();
    assert_eq!(cancelled.len(), 1);
    assert_eq!(cancelled[0].id, format!("search-panel-{slot}"));

    views.entry(&second, &slot).search = Some(running_panel(&streams, &slot));
    views.reconcile(Some(&showing(&second)), &HashMap::new());
    assert!(views.take_cancelled().is_empty());
    assert!(views.search(&slot).is_some());
    views.reconcile(Some(&showing(&first)), &HashMap::new());
    assert_eq!(views.take_cancelled().len(), 1);
    assert!(views.search(&slot).is_none());
    assert_eq!(views.entry(&first, &slot).view, View::Search);

    views.entry(&second, &slot).search = Some(running_panel(&streams, &slot));
    let taken = views.take(&first, &slot);
    assert_eq!(views.take_cancelled().len(), 1);
    assert!(taken.search.is_none() && taken.view == View::Search);
    views.put(slot.clone(), taken);

    views.entry(&second, &slot).search = Some(running_panel(&streams, &slot));
    views.reconcile(None, &HashMap::new());
    assert_eq!(views.take_cancelled().len(), 1);
    views.entry(&second, &slot).search = Some(crate::search_panel::Panel::new(
        crate::search_stream::Session {
            owner: "native-main".into(),
            id: "idle".into(),
        },
    ));
    views.reconcile(None, &HashMap::new());
    assert!(views.take_cancelled().is_empty());
}
