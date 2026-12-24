use super::*;
use crate::line_text;

const ORIGINAL_ROUNDED_SM: u8 = 4;
const ORIGINAL_COMMIT_BUTTON_GAP: f32 = 10.75;
const ORIGINAL_COMMIT_PADDING: f32 = 6.0;
const ORIGINAL_TEXT_LINE: f32 = 16.0;
const ORIGINAL_NOTICE_PADDING_Y: f32 = 6.0;
const ORIGINAL_BADGE_INSET_X: f32 = 5.0;
const ORIGINAL_GRAPH_GAP: f32 = 8.0;
const ORIGINAL_GRAPH_LANE: f32 = 14.0;
const TRUNCATED: &str = "…";
const TAB_STOPS: usize = 40;
const TALL: f32 = 940.0;
const SHORT: f32 = 330.0;
const ROOMY: f32 = 900.0;
const TRANSITION_FRAMES: usize = 30;

fn text_shapes(output: &egui::FullOutput) -> Vec<(egui::epaint::TextShape, Rect)> {
    flat_shapes(output)
        .filter_map(|(shape, clip)| match shape {
            egui::Shape::Text(text) => Some((text.clone(), clip)),
            _ => None,
        })
        .collect()
}

fn text_shape(output: &egui::FullOutput, wanted: &str) -> egui::epaint::TextShape {
    text_shapes(output)
        .into_iter()
        .find(|(text, _)| text.galley.text() == wanted)
        .unwrap_or_else(|| panic!("no {wanted:?}"))
        .0
}

fn rects(output: &egui::FullOutput) -> Vec<egui::epaint::RectShape> {
    flat_shapes(output)
        .filter_map(|(shape, _)| match shape {
            egui::Shape::Rect(rect) => Some(rect.clone()),
            _ => None,
        })
        .collect()
}

fn is_near(a: Rect, b: Rect) -> bool {
    (a.min - b.min).length() <= PRECISION && (a.max - b.max).length() <= PRECISION
}

fn has_outline(output: &egui::FullOutput, rect: Rect, color: Color32) -> bool {
    rects(output).iter().any(|shape| {
        is_near(shape.rect, rect)
            && shape.stroke == Stroke::new(ORIGINAL_BORDER_WIDTH, color)
            && shape.fill == Color32::TRANSPARENT
    })
}

fn commit_input(output: &egui::FullOutput, fill: Color32) -> Rect {
    rects(output)
        .into_iter()
        .find(|rect| rect.fill == fill && rect.stroke.width == ORIGINAL_BORDER_WIDTH)
        .expect("the commit textarea")
        .rect
}

fn focused(output: &egui::FullOutput) -> Option<String> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    update
        .nodes
        .iter()
        .find(|(id, _)| *id == update.focus)
        .and_then(|(_, node)| node.label().map(str::to_owned))
}

#[test]
fn 빈_커밋_입력의_안내_글은_원본_placeholder처럼_글자색의_절반이고_첫_줄_상자_가운데다() {
    let mut harness = Harness::new();
    let status = status();
    harness.frame_with(Some(Ok(&status)), "", Vec::new());
    let output = harness.frame_with(Some(Ok(&status)), "", Vec::new());
    let shape = text_shape(&output, &harness.text_of("git.commitMessagePlaceholder"));
    let color = shape.override_text_color.unwrap_or_else(|| {
        match shape.galley.job.sections[0].format.color {
            Color32::PLACEHOLDER => shape.fallback_color,
            color => color,
        }
    });
    let input = commit_input(&output, harness.appearance.input);
    let center =
        input.top() + ORIGINAL_BORDER_WIDTH + ORIGINAL_NOTICE_PADDING_Y + ORIGINAL_TEXT_LINE / 2.0;
    let drawn = line_text::content_area(&shape).center().y;
    assert_eq!(
        color,
        crate::ui_tokens::Tokens::resolve(&harness.context).placeholder()
    );
    assert!(
        (drawn - center).abs() <= button_audit::TOLERANCE,
        "{drawn} instead of {center}"
    );
}

#[test]
fn 커밋_버튼은_원본_textarea의_글자_기준선_아래_공간만큼_입력에서_더_떨어지고_목록도_함께_내려간다()
{
    let mut found = Vec::new();
    for width in WIDTHS {
        let mut scene = Scene::new(width);
        let output = scene.settle();
        let input = commit_input(&output, scene.harness.appearance.input);
        let [button] = &labelled(
            &scene.buttons(&output),
            &scene.harness.text_of("git.commit"),
        )[..] else {
            panic!("one commit button");
        };
        expect(
            &mut found,
            &format!("{width} button gap"),
            button.rect.top() - input.bottom(),
            ORIGINAL_COMMIT_BUTTON_GAP,
        );
        expect(
            &mut found,
            &format!("{width} first section"),
            scene.section(&output, Section::Staged).top() - button.rect.bottom(),
            ORIGINAL_COMMIT_PADDING + ORIGINAL_BORDER_WIDTH,
        );
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 포인터가_올라간_행과_구역_머리는_원본_tailwind_변형_순서처럼_초점이_있어도_hover_색이고_벗어나면_초점_색이다()
 {
    let mut scene = Scene::new(WIDTHS[1]);
    let resting = scene.settle();
    let header = scene.section(&resting, Section::Staged);
    let row = Rect::from_min_size(
        egui::pos2(ORIGINAL_ROW_INDENT, header.bottom()),
        egui::vec2(WIDTHS[1] - ORIGINAL_ROW_INDENT, ORIGINAL_ROW),
    );
    let away = egui::pos2(header.center().x, HEIGHT - ORIGINAL_ROW);
    let mut found = Vec::new();
    for (what, area) in [("row", row), ("header", header)] {
        let clicked = click(
            &mut scene,
            area.left_center() + egui::vec2(ORIGINAL_ROW, 0.0),
        );
        let left = scene.hover(away);
        for (state, output, wanted) in [
            ("pointed", &clicked, scene.harness.appearance.hover),
            ("left", &left, scene.harness.appearance.focused),
        ] {
            let fills = rects(output)
                .into_iter()
                .filter(|rect| is_near(rect.rect, area) && rect.fill != Color32::TRANSPARENT)
                .map(|rect| rect.fill)
                .collect::<Vec<_>>();
            if fills != [wanted] {
                found.push(format!("{what} {state}: {fills:?} instead of {wanted:?}"));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 아이콘_버튼과_stash_버튼의_hover_바탕과_ref_배지는_원본_rounded_sm처럼_4px_모서리다() {
    let mut scene = Scene::new(WIDTHS[1]).with_detail(Some(Ok(vec![changed_file(
        "src/first.rs",
        GitChangeKind::Modified,
    )])));
    scene.height = ROOMY;
    scene.stashes = vec![stash(0, "WIP: short")];
    scene.log[0].refs = vec!["main".into()];
    let resting = scene.settle();
    let mut found = Vec::new();
    for key in [
        "git.branchSwitch",
        "git.stashPush",
        "git.sync",
        "git.generateCommitMessage",
        "git.stashApply",
        "git.stashDrop",
        "common.close",
    ] {
        let label = scene.harness.text_of(key);
        let [button] = &labelled(&scene.buttons(&resting), &label)[..] else {
            panic!("one {key}");
        };
        let hovered = scene.hover(button.rect.center());
        let radii = rects(&hovered)
            .into_iter()
            .filter(|rect| is_near(rect.rect, button.rect) && rect.fill != Color32::TRANSPARENT)
            .map(|rect| rect.corner_radius)
            .collect::<Vec<_>>();
        if radii != [ORIGINAL_ROUNDED_SM.into()] {
            found.push(format!("{key}: {radii:?}"));
        }
    }
    let badges = rects(&resting)
        .into_iter()
        .filter(|rect| rect.stroke.color == scene.harness.appearance.ref_branch)
        .map(|rect| rect.corner_radius)
        .collect::<Vec<_>>();
    if badges != [ORIGINAL_ROUNDED_SM.into()] {
        found.push(format!("ref badge: {badges:?}"));
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 초점_모양이_없는_원본_버튼과_그래프_행과_커밋_파일은_키보드_초점에만_app_focus_border_테두리를_그린다()
 {
    let mut scene = Scene::new(WIDTHS[1]).with_detail(Some(Ok(vec![changed_file(
        "src/first.rs",
        GitChangeKind::Modified,
    )])));
    scene.height = ROOMY;
    scene.stashes = vec![stash(0, "WIP: short")];
    scene.settle();
    let color = scene.harness.appearance.focus_border;
    let mut wanted = [
        "git.branchSwitch",
        "git.stashPush",
        "git.sync",
        "git.generateCommitMessage",
        "git.stageAll",
        "git.unstageAll",
        "git.stageChanges",
        "git.unstageChanges",
        "git.discard",
        "git.openFile",
        "git.stashApply",
        "git.stashDrop",
        "common.close",
    ]
    .map(|key| scene.harness.text_of(key))
    .to_vec();
    wanted.extend(
        [
            "test(fixture): first",
            "test(fixture): second",
            "src/first.rs",
        ]
        .map(str::to_owned),
    );
    let mut outlined = Vec::new();
    for _ in 0..TAB_STOPS {
        let output = scene.press_key(Key::Tab);
        let Some(label) = focused(&output) else {
            continue;
        };
        if labelled(&scene.buttons(&output), &label)
            .iter()
            .any(|button| has_outline(&output, button.rect, color))
        {
            outlined.push(label);
        }
    }
    outlined.sort();
    outlined.dedup();
    wanted.sort();
    assert_eq!(outlined, wanted);

    let mut scene = Scene::new(WIDTHS[1]).with_graph();
    let resting = scene.settle();
    let [commit] = &labelled(&scene.buttons(&resting), "test(fixture): first")[..] else {
        panic!("one graph row");
    };
    let clicked = click(&mut scene, commit.rect.center());
    assert_eq!(focused(&clicked).as_deref(), Some("test(fixture): first"));
    assert!(!has_outline(&clicked, commit.rect, color));
}

#[test]
fn 그래프_칸은_패널이_살아_있는_동안_원본_preserve_relative_size처럼_높이가_바뀌면_비율을_지키고_다시_펼치면_저장된_높이다()
 {
    let mut scene = Scene::new(WIDTHS[1]).with_graph();
    let resting = scene.settle();
    let top = scene.section(&resting, Section::Staged).top();
    let group = |height: f32| height - top - RESIZER_THICKNESS;
    let shown = |scene: &Scene, output: &egui::FullOutput| {
        scene.height - scene.section(output, Section::Graph).top()
    };
    let mut found = Vec::new();
    let resize = |scene: &mut Scene, height: f32| {
        scene.height = height;
        let output = scene.settle();
        shown(scene, &output)
    };
    expect(&mut found, "mounted", shown(&scene, &resting), GRAPH_SIZE);
    let tall = resize(&mut scene, TALL);
    expect(
        &mut found,
        "taller",
        tall,
        GRAPH_SIZE * group(TALL) / group(HEIGHT),
    );
    let short = resize(&mut scene, SHORT);
    expect(
        &mut found,
        "shorter",
        short,
        ORIGINAL_GRAPH_MIN.min(group(SHORT)),
    );
    let back = resize(&mut scene, HEIGHT);
    expect(&mut found, "back", back, GRAPH_SIZE);
    if !scene.resized.is_empty() {
        found.push(format!("a window resize stored {:?}", scene.resized));
    }

    let resting = scene.settle();
    let line = scene.graph_line(&resting).center();
    let target = line - egui::vec2(0.0, ORIGINAL_GRAPH_MIN / 2.0);
    scene.hover(line);
    scene.frame(vec![primary(line, true)]);
    scene.frame(vec![egui::Event::PointerMoved(target)]);
    scene.frame(vec![primary(target, false)]);
    let output = scene.settle();
    let dragged = shown(&scene, &output);
    expect(
        &mut found,
        "dragged",
        dragged,
        GRAPH_SIZE + ORIGINAL_GRAPH_MIN / 2.0,
    );
    let tall = resize(&mut scene, TALL);
    expect(
        &mut found,
        "taller after a drag",
        tall,
        dragged * group(TALL) / group(HEIGHT),
    );

    let (project, slot) = (scene.harness.project.clone(), scene.harness.slot.clone());
    for _ in 0..2 {
        scene
            .panels
            .toggle(&project, &slot, Section::Graph, || Collapsed::from_ids(&[]));
        scene.settle();
    }
    let output = scene.settle();
    expect(
        &mut found,
        "expanded again",
        shown(&scene, &output),
        GRAPH_SIZE,
    );
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 그래프_행은_요약에_줄_폭이_없으면_원본처럼_줄임표_없이_비우고_줄이면_남은_폭을_모두_차지해_해시가_오른쪽_끝이다()
 {
    let mut scene = Scene::new(WIDTHS[1]).with_graph();
    scene.log[0].refs = vec!["feature/a-branch-name-much-wider-than-the-row-has-room-for".into()];
    scene.log[1].summary = LONG_MESSAGE.into();
    let output = scene.settle();
    let rows = scene
        .log
        .iter()
        .map(|commit| labelled(&scene.buttons(&output), &commit.summary)[0].rect);
    let [full, shortened] = rows.collect::<Vec<_>>()[..] else {
        panic!("two rows");
    };
    let mut found = Vec::new();
    let texts_of = |row: Rect| {
        text_shapes(&output)
            .into_iter()
            .map(|(text, _)| {
                (
                    text.galley.text().to_owned(),
                    text.galley.rect.translate(text.pos.to_vec2()),
                )
            })
            .filter(|(_, rect)| row.y_range().contains(rect.center().y))
            .collect::<Vec<_>>()
    };
    for (text, shape) in text_shapes(&output)
        .iter()
        .map(|(text, _)| (text.galley.text().to_owned(), text))
    {
        let is_elided = shape.galley.rows.iter().any(|row| {
            row.glyphs
                .last()
                .is_some_and(|glyph| glyph.chr == TRUNCATED.chars().next().unwrap())
        });
        if is_elided && full.y_range().contains(shape.pos.y + ORIGINAL_BORDER_WIDTH) {
            found.push(format!("{text:?} shows an ellipsis"));
        }
    }
    let badge = rects(&output)
        .into_iter()
        .find(|rect| rect.stroke.color == scene.harness.appearance.ref_branch)
        .expect("the ref badge")
        .rect;
    let author = texts_of(full)
        .into_iter()
        .find(|(text, _)| text == "Synthetic Author")
        .expect("the author")
        .1;
    expect(
        &mut found,
        "author after an empty summary",
        author.left(),
        badge.right() + 2.0 * ORIGINAL_GRAPH_GAP,
    );
    let hash = "b".repeat(crate::git_graph::SHORT_HASH_LENGTH);
    let hash = texts_of(shortened)
        .into_iter()
        .find(|(text, _)| *text == hash)
        .expect("the hash")
        .1;
    expect(
        &mut found,
        "hash right",
        hash.right(),
        WIDTHS[1] - ORIGINAL_ROW_PADDING_X,
    );
    let name = text_shape(&output, &scene.log[0].refs[0]);
    expect(
        &mut found,
        "badge text left",
        name.pos.x,
        ORIGINAL_ROW_PADDING_X + ORIGINAL_GRAPH_LANE + ORIGINAL_GRAPH_GAP + ORIGINAL_BADGE_INSET_X,
    );
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn git_패널의_글은_원본_css_줄_상자처럼_자기_줄의_가운데에_놓인다() {
    let mut found = Vec::new();
    let mut scene = Scene::new(WIDTHS[1]).with_detail(Some(Ok(vec![changed_file(
        "src/first.rs",
        GitChangeKind::Modified,
    )])));
    scene.height = ROOMY;
    scene.stashes = vec![stash(0, "WIP: short")];
    let output = scene.settle();
    let mut measured = 0;
    for button in scene.buttons(&output) {
        let is_row = button.rect.height() <= ORIGINAL_STASH_ROW;
        for (text, _) in text_shapes(&output).into_iter().filter(|(text, _)| {
            is_row
                && button
                    .rect
                    .contains(text.galley.rect.translate(text.pos.to_vec2()).center())
        }) {
            measured += 1;
            if text.galley.job.sections[0].format.line_height.is_none() {
                found.push(format!("{:?} has no line box", text.galley.text()));
            }
        }
    }
    found.extend(button_audit::line_box_findings(&output, scene.screen()));
    assert!(found.is_empty(), "{found:#?}");
    assert!(measured > 12, "{measured}");
}

#[test]
fn 변경_없음_안내는_원본_py_1_5_text_xs처럼_6px_아래_16px_줄의_가운데에_놓인다() {
    let mut scene = Scene::new(WIDTHS[1]);
    scene.status.rows.clear();
    let output = scene.settle();
    let input = commit_input(&output, scene.harness.appearance.input);
    let [button] = &labelled(
        &scene.buttons(&output),
        &scene.harness.text_of("git.commit"),
    )[..] else {
        panic!("one commit button");
    };
    assert!(button.rect.top() > input.bottom());
    let list = button.rect.bottom() + ORIGINAL_COMMIT_PADDING + ORIGINAL_BORDER_WIDTH;
    let center = list + ORIGINAL_NOTICE_PADDING_Y + ORIGINAL_TEXT_LINE / 2.0;
    let text = text_shape(&output, &scene.harness.text_of("git.noChanges"));
    let drawn = line_text::content_area(&text).center().y;
    assert!(
        (drawn - center).abs() <= button_audit::TOLERANCE,
        "{drawn} instead of {center}"
    );
}

#[test]
fn 브랜치_팝오버는_원본_popover처럼_투명도와_95퍼센트_크기로_열리고_닫히며_미끄러지지_않는다() {
    let mut scene = Scene::new(WIDTHS[1]);
    scene.branches = ["main", "topic"]
        .map(|name| GitBranch {
            name: name.into(),
            is_head: name == "main",
            is_remote: false,
            upstream: None,
        })
        .into();
    let resting = scene.settle();
    let [trigger] = &labelled(
        &scene.buttons(&resting),
        &scene.harness.text_of("git.branchSwitch"),
    )[..] else {
        panic!("one switcher");
    };
    let popover = |output: &egui::FullOutput| {
        text_shapes(output)
            .into_iter()
            .find(|(text, _)| text.galley.text() == "topic")
            .map(|(text, _)| (text.pos, text.opacity_factor))
    };
    let position = trigger.rect.center();
    scene.hover(position);
    scene.frame(vec![primary(position, true)]);
    let mut opening = vec![scene.frame(vec![primary(position, false)])];
    opening.extend((0..TRANSITION_FRAMES).map(|_| scene.frame(Vec::new())));
    let settled = opening.last().and_then(&popover).expect("an open popover");
    let moving = opening
        .iter()
        .filter_map(&popover)
        .filter(|shown| *shown != settled)
        .collect::<Vec<_>>();
    assert!(!moving.is_empty(), "the popover opens at once");
    let mut closing = vec![scene.frame(vec![egui::Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }])];
    closing.extend((0..TRANSITION_FRAMES).map(|_| scene.frame(Vec::new())));
    assert!(
        closing[1..].iter().filter_map(&popover).count() > 1,
        "the popover closes at once"
    );
    assert_eq!(closing.last().and_then(popover), None);
}

#[test]
fn 변경_행과_그래프_행의_우클릭_메뉴는_원본_side_offset_2처럼_포인터_오른쪽_2px에서_시작한다() {
    let mut found = Vec::new();
    for (label, item) in [
        ("staged.rs src", "git.unstageChanges"),
        ("test(fixture): first", "git.revert"),
    ] {
        let mut scene = Scene::new(WIDTHS[1]).with_graph();
        let resting = scene.settle();
        let [row] = &labelled(&scene.buttons(&resting), label)[..] else {
            panic!("one {label}");
        };
        let at = row.rect.left_center() + egui::vec2(ORIGINAL_ROW, 0.0);
        scene.hover(at);
        let secondary = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        scene.frame(vec![secondary(true)]);
        scene.frame(vec![secondary(false)]);
        let mut output = scene.settle();
        for _ in 0..TRANSITION_FRAMES {
            output = scene.settle();
        }
        let entry = text_shape(&output, &scene.harness.text_of(item));
        let tokens = crate::ui_tokens::Tokens::resolve(&scene.harness.context);
        let menu = rects(&output)
            .into_iter()
            .filter(|rect| rect.stroke.color == tokens.menu_border)
            .find(|rect| rect.rect.contains(entry.pos))
            .expect("the menu frame")
            .rect;
        expect(
            &mut found,
            &format!("{label} left"),
            menu.left(),
            at.x + 2.0,
        );
        expect(&mut found, &format!("{label} top"), menu.top(), at.y);
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 우클릭한_행은_메뉴가_열려_있는_동안_원본처럼_hover가_아니라_선택_색이고_닫으면_다시_hover_색이다()
 {
    let mut scene = Scene::new(WIDTHS[1]);
    let resting = scene.settle();
    let header = scene.section(&resting, Section::Staged);
    let row = Rect::from_min_size(
        egui::pos2(ORIGINAL_ROW_INDENT, header.bottom()),
        egui::vec2(WIDTHS[1] - ORIGINAL_ROW_INDENT, ORIGINAL_ROW),
    );
    let at = row.left_center() + egui::vec2(ORIGINAL_ROW, 0.0);
    let fills = |output: &egui::FullOutput| {
        rects(output)
            .into_iter()
            .filter(|rect| is_near(rect.rect, row) && rect.fill != Color32::TRANSPARENT)
            .map(|rect| rect.fill)
            .collect::<Vec<_>>()
    };
    let appearance = &scene.harness.appearance;
    let (hover, selected) = (appearance.hover, appearance.selected);
    assert_ne!(hover, selected);
    assert_eq!(fills(&scene.hover(at)), [hover]);
    let secondary = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Secondary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    scene.frame(vec![secondary(true)]);
    scene.frame(vec![secondary(false)]);
    let opened = scene.settle();
    text_shape(&opened, &scene.harness.text_of("git.unstageChanges"));
    assert_eq!(fills(&opened), [selected]);
    scene.frame(vec![egui::Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    for _ in 0..TRANSITION_FRAMES {
        scene.settle();
    }
    assert_eq!(fills(&scene.hover(at)), [hover]);
}
