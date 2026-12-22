use super::project_rail_tests::{
    Fixture, click_label, insert_project, isolated_state, launch, node_rect, pointer, project_ref,
    step,
};
use super::*;
use taide_model::app_event::AppEvent;
use taide_model::file::{FsChange, FsChangeKind};
use taide_model::layout::{AuxWindowLayout, PaneNode, SplitDir};
use taide_model::project::ShellSlotTree;

const DEADLINE: Duration = Duration::from_secs(10);
const TAB_BAR_BOTTOM: f32 =
    taide_native_ui::shell::TITLE_HEIGHT + taide_native_ui::shell::TAB_HEIGHT;
const FIRST_SIZE: [u32; 2] = [2, 1];
const NEXT_SIZE: [u32; 2] = [3, 1];
const PANE_SHARE: f32 = 100.0 / 3.0;
const IMAGE_FILE: &str = "pixels.png";
const SHEET_FILE: &str = "table.csv";
const FIRST_CELL: &str = "first-cell";
const NEXT_CELL: &str = "next-cell";

fn png(size: [u32; 2]) -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbaImage::from_pixel(size[0], size[1], image::Rgba([255, 0, 0, 255]))
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .unwrap();
    bytes
}

pub(super) fn file_tab(path: &std::path::Path) -> Tab {
    Tab {
        id: TabId::new(),
        kind: TabKind::File {
            path: path.to_str().unwrap().into(),
        },
        title: path.file_name().unwrap().to_str().unwrap().into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    }
}

pub(super) fn leaf(tabs: Vec<Tab>) -> PaneNode {
    PaneNode::Leaf {
        id: PaneId::new(),
        active: tabs.first().map(|tab| tab.id.clone()),
        tabs,
    }
}

fn tab_bar() -> egui::Rect {
    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(f32::INFINITY, TAB_BAR_BOTTOM))
}

fn body() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(0.0, TAB_BAR_BOTTOM),
        egui::pos2(f32::INFINITY, f32::INFINITY),
    )
}

fn body_texts(output: &egui::FullOutput, text: &str) -> usize {
    output
        .shapes
        .iter()
        .filter(|clipped| {
            matches!(&clipped.shape, egui::Shape::Text(shape)
                if shape.galley.text() == text && shape.pos.y >= TAB_BAR_BOTTOM)
        })
        .count()
}

fn shows_text(output: &egui::FullOutput, text: &str) -> bool {
    body_texts(output, text) > 0
}

fn texture_meshes(output: &egui::FullOutput, texture: egui::TextureId) -> usize {
    output
        .shapes
        .iter()
        .filter(|clipped| clipped.shape.texture_id() == texture)
        .count()
}

pub(super) fn open(
    name: &str,
    layout: impl FnOnce(&std::path::Path) -> PaneNode,
) -> (Fixture, egui::Context, ProjectId) {
    open_windows(name, |root| (layout(root), Vec::new()))
}

pub(super) fn open_windows(
    name: &str,
    layout: impl FnOnce(&std::path::Path) -> (PaneNode, Vec<AuxWindowLayout>),
) -> (Fixture, egui::Context, ProjectId) {
    let mut fixture = Fixture {
        directory: std::fs::canonicalize(std::env::temp_dir())
            .unwrap()
            .join(format!("taide-native-{name}-{}", ProjectId::new())),
        application: None,
    };
    let data = fixture.directory.join("data");
    let root = fixture.directory.join("alpha");
    for directory in [&data, &root] {
        std::fs::create_dir_all(directory).unwrap();
    }
    let (root_pane, auxiliary_windows) = layout(&root);
    let project = ProjectId::new();
    let slot = ShellSlotId::new();
    let state = isolated_state(data);
    insert_project(&state, &project, &root, "alpha", false);
    {
        let mut layouts = state.layouts.write();
        let layout = layouts.get_mut(&project).unwrap();
        if let PaneNode::Leaf { id, .. } = &root_pane {
            layout.focused_pane = id.clone();
        }
        if let PaneNode::Split { children, .. } = &root_pane
            && let Some(PaneNode::Leaf { id, .. }) = children.first()
        {
            layout.focused_pane = id.clone();
        }
        layout.root = root_pane;
        layout.auxiliary_windows = auxiliary_windows;
        layout.shell_view.sidebar_collapsed = true;
    }
    {
        let mut session = state.session.write();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot.clone(),
            project_id: project.clone(),
        });
        session.focused_shell_slot = Some(slot);
    }
    let context = launch(&mut fixture, state);
    (fixture, context, project)
}

pub(super) fn wait(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication, &egui::FullOutput) -> bool,
) -> egui::FullOutput {
    let deadline = Instant::now() + DEADLINE;
    loop {
        let output = step(application, context, Vec::new());
        if ready(application, &output) {
            return output;
        }
        assert!(
            Instant::now() < deadline,
            "phase={phase} labels={:?} texts={:?}",
            output
                .platform_output
                .accesskit_update
                .as_ref()
                .map(|update| update
                    .nodes
                    .iter()
                    .filter_map(|(_, node)| node.label().map(str::to_owned))
                    .collect::<Vec<_>>()),
            output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        );
        crate::idle_step::idle(context);
    }
}

pub(super) fn record_change(
    application: &NativeApplication,
    project: &ProjectId,
    kind: FsChangeKind,
    path: &str,
) {
    application
        .explorer_search_state
        .tree_changes
        .record(&AppEvent::FsChanged {
            project_id: project.clone(),
            change: FsChange {
                kind,
                paths: vec![path.into()],
                from_app: false,
            },
        });
}

fn assert_unsupported_action_is_outline_sm(
    application: &NativeApplication,
    context: &egui::Context,
    output: &egui::FullOutput,
    button: egui::Rect,
    label: &str,
) {
    const SAME_RECT: f32 = 0.5;
    const EXTERNAL_ICON: f32 = 16.0;
    const SM_ICON_PADDING: f32 = 10.0;
    const TEXT_SM: f32 = 14.0;
    let tokens = taide_native_ui::ui_tokens::Tokens::resolve(context);
    let inherited = application.preview_state.pdf_appearance.muted;
    let near = |rect: egui::Rect| {
        (rect.min - button.min).length() + (rect.max - button.max).length() < SAME_RECT
    };
    let shapes = || output.shapes.iter().map(|clipped| &clipped.shape);
    assert_eq!(
        button.height(),
        taide_native_ui::ui_button::Size::Sm.height()
    );
    assert!(shapes().any(|shape| matches!(shape,
        egui::Shape::Rect(rect) if near(rect.rect) && rect.fill == tokens.background)));
    assert!(shapes().any(|shape| matches!(shape,
        egui::Shape::Rect(rect) if near(rect.rect)
            && rect.stroke == egui::Stroke::new(taide_native_ui::ui_tokens::BORDER_WIDTH, tokens.border))));
    let (icon, tint) = shapes()
        .find_map(|shape| match shape {
            egui::Shape::Rect(rect) if rect.brush.is_some() && button.contains_rect(rect.rect) => {
                Some((rect.rect, rect.fill))
            }
            _ => None,
        })
        .expect("unsupported preview action paints the lucide ExternalLink icon");
    assert_eq!(icon.size(), egui::Vec2::splat(EXTERNAL_ICON));
    let padding = SM_ICON_PADDING + taide_native_ui::ui_tokens::BORDER_WIDTH;
    assert!(
        (icon.left() - button.left() - padding).abs() < SAME_RECT,
        "{icon:?} {button:?}"
    );
    assert_eq!(tint, inherited);
    let text = shapes()
        .find_map(|shape| match shape {
            egui::Shape::Text(text) if text.galley.text() == label => text
                .galley
                .job
                .sections
                .first()
                .map(|section| section.format.clone()),
            _ => None,
        })
        .unwrap();
    assert_eq!(text.color, inherited);
    assert_eq!(text.font_id.size, TEXT_SM);
}

#[test]
fn 실제_app_이미지_미리보기는_읽기_실패와_해석_실패를_원본_화면으로_나누고_외부_열기_실패를_알린다()
{
    const BROKEN_FILE: &str = "broken.png";
    const OUTSIDE_FILE: &str = "outside.png";
    let (mut fixture, context, _) = open("preview-failure", |root| {
        std::fs::write(root.join(BROKEN_FILE), "synthetic-not-an-image").unwrap();
        let outside = root.parent().unwrap().join(OUTSIDE_FILE);
        std::fs::write(&outside, png(FIRST_SIZE)).unwrap();
        leaf(vec![file_tab(&root.join(BROKEN_FILE)), file_tab(&outside)])
    });
    let root = fixture.directory.join("alpha");
    let broken = root.join(BROKEN_FILE).to_str().unwrap().to_owned();
    let outside = fixture
        .directory
        .join(OUTSIDE_FILE)
        .to_str()
        .unwrap()
        .to_owned();
    let application = fixture.application.as_mut().unwrap();
    let message = |key: &str| presentation::message(&application.locale, key, &[]);
    let not_supported = message("preview.notSupported");
    let open_externally = message("preview.openExternally");

    let output = wait(
        application,
        &context,
        "decode failure",
        |application, output| {
            matches!(
                application.preview_state.previews.error(&broken),
                Some(crate::preview::Failure::Decode(_))
            ) && shows_text(output, BROKEN_FILE)
        },
    );
    assert!(!shows_text(&output, &not_supported));
    assert!(node_rect(&output, &open_externally, body()).is_none());

    let tab = node_rect(&output, OUTSIDE_FILE, tab_bar()).unwrap();
    step(
        application,
        &context,
        pointer(tab.center(), egui::PointerButton::Primary),
    );
    let output = wait(
        application,
        &context,
        "read failure",
        |application, output| {
            matches!(
                application.preview_state.previews.error(&outside),
                Some(crate::preview::Failure::Read(_))
            ) && node_rect(output, &open_externally, body()).is_some()
        },
    );
    assert!(shows_text(&output, &not_supported));
    assert!(shows_text(&output, OUTSIDE_FILE));

    let expected = taide_infra::root_guard::resolve_owning_project(
        &application.services.state.projects.read(),
        std::path::Path::new(&outside),
    )
    .unwrap_err();
    let expected = crate::toast::describe_error(&application.locale, &expected);
    let button = node_rect(&output, &open_externally, body()).unwrap();
    assert_unsupported_action_is_outline_sm(
        application,
        &context,
        &output,
        button,
        &open_externally,
    );
    step(
        application,
        &context,
        pointer(button.center(), egui::PointerButton::Primary),
    );
    wait(
        application,
        &context,
        "open failure toast",
        |application, _| {
            application
                .toasts
                .is_showing(taide_native_ui::toast::Kind::Error, &expected)
        },
    );
}

#[test]
fn 실제_app_html과_오디오_미리보기는_준비되기_전에_로딩_표시_없이_빈_배경을_둔다() {
    const PAGE_FILE: &str = "page.html";
    const SONG_FILE: &str = "song.mp3";
    const PANE_HALF: f32 = 100.0 / 2.0;
    let (mut fixture, context, _) = open("preview-pending", |root| {
        std::fs::write(root.join(PAGE_FILE), "<p>synthetic</p>").unwrap();
        std::fs::write(root.join(SONG_FILE), "synthetic-audio").unwrap();
        PaneNode::Split {
            id: PaneId::new(),
            dir: SplitDir::Horizontal,
            children: vec![
                leaf(vec![file_tab(&root.join(PAGE_FILE))]),
                leaf(vec![file_tab(&root.join(SONG_FILE))]),
            ],
            sizes: vec![PANE_HALF, PANE_HALF],
        }
    });
    let page = fixture.directory.join("alpha").join(PAGE_FILE);
    let application = fixture.application.as_mut().unwrap();
    application.preview_state.open_with.set(
        page.to_str().unwrap().to_owned(),
        crate::open_with::Mode::Preview,
    );
    let message = |key: &str| presentation::message(&application.locale, key, &[]);
    let loading = message("common.loading");
    let not_supported = message("preview.notSupported");

    let output = wait(application, &context, "web pending", |application, _| {
        application
            .preview_state
            .web_previews
            .active_request()
            .is_some()
    });
    assert!(!shows_text(&output, &loading));
    assert!(!shows_text(&output, &not_supported));
}

#[test]
fn 실제_app_미리보기는_외부_수정과_삭제와_프로젝트_닫힘을_여러_뷰에_반영한다() {
    let (mut fixture, context, project) = open("preview-refresh", |root| {
        std::fs::write(root.join(IMAGE_FILE), png(FIRST_SIZE)).unwrap();
        std::fs::write(root.join(SHEET_FILE), format!("name\n{FIRST_CELL}\n")).unwrap();
        PaneNode::Split {
            id: PaneId::new(),
            dir: SplitDir::Horizontal,
            children: vec![
                leaf(vec![file_tab(&root.join(IMAGE_FILE))]),
                leaf(vec![file_tab(&root.join(IMAGE_FILE))]),
                leaf(vec![file_tab(&root.join(SHEET_FILE))]),
            ],
            sizes: vec![PANE_SHARE, PANE_SHARE, PANE_SHARE],
        }
    });
    let root = fixture.directory.join("alpha");
    let image = root.join(IMAGE_FILE).to_str().unwrap().to_owned();
    let sheet = root.join(SHEET_FILE).to_str().unwrap().to_owned();
    let application = fixture.application.as_mut().unwrap();
    application
        .preview_state
        .open_with
        .set(sheet.clone(), crate::open_with::Mode::Preview);
    let texture = |application: &NativeApplication| {
        application
            .preview_state
            .previews
            .texture(&image)
            .map(|texture| (texture.id(), texture.size()))
    };
    let pixel_size = |size: [u32; 2]| size.map(|side| side as usize);

    let output = wait(
        application,
        &context,
        "first contents",
        |application, output| {
            texture(application).is_some_and(|(id, size)| {
                size == pixel_size(FIRST_SIZE) && texture_meshes(output, id) == 2
            }) && shows_text(output, FIRST_CELL)
        },
    );
    let (image_texture, _) = texture(application).unwrap();
    let painted = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            shape if shape.texture_id() == image_texture => {
                Some(shape.visual_bounding_rect().center())
            }
            egui::Shape::Text(text) if text.galley.text() == FIRST_CELL => {
                Some(text.visual_bounding_rect().center())
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(painted.len(), 3, "two image views and one sheet cell");
    for center in painted {
        let (viewport, orientation) =
            taide_native_ui::ui_scroll::inspection_area_at(&context, center)
                .expect("image-preview.tsx and spreadsheet-preview.tsx ScrollContainer");
        assert_eq!(orientation, taide_native_ui::ui_scroll::Orientation::Both);
        assert!(body().contains_rect(viewport), "{viewport:?}");
    }

    std::fs::write(root.join(IMAGE_FILE), png(NEXT_SIZE)).unwrap();
    std::fs::write(root.join(SHEET_FILE), format!("name\n{NEXT_CELL}\n")).unwrap();
    record_change(application, &project, FsChangeKind::Modified, &image);
    record_change(application, &project, FsChangeKind::Modified, &sheet);
    wait(
        application,
        &context,
        "external changes",
        |application, output| {
            texture(application).is_some_and(|(id, size)| {
                size == pixel_size(NEXT_SIZE) && texture_meshes(output, id) == 2
            }) && shows_text(output, NEXT_CELL)
                && !shows_text(output, FIRST_CELL)
        },
    );

    std::fs::remove_file(root.join(IMAGE_FILE)).unwrap();
    record_change(application, &project, FsChangeKind::Removed, &image);
    let not_supported = presentation::message(&application.locale, "preview.notSupported", &[]);
    let output = wait(
        application,
        &context,
        "external delete",
        |application, output| {
            matches!(
                application.preview_state.previews.error(&image),
                Some(crate::preview::Failure::Read(_))
            ) && body_texts(output, &not_supported) == 2
        },
    );
    assert_eq!(body_texts(&output, IMAGE_FILE), 2);
    assert_eq!(
        crate::tabs::tabs_in(&application.services.state.layouts.read()[&project].root).len(),
        3
    );

    std::fs::write(root.join(IMAGE_FILE), png(FIRST_SIZE)).unwrap();
    record_change(application, &project, FsChangeKind::Created, &image);
    wait(application, &context, "restored", |application, _| {
        texture(application).is_some_and(|(_, size)| size == pixel_size(FIRST_SIZE))
    });
    let sheet_tab = crate::tabs::tabs_in(&application.services.state.layouts.read()[&project].root)
        .into_iter()
        .find(|tab| matches!(&tab.kind, TabKind::File { path } if path == &sheet))
        .map(|tab| tab.id.clone())
        .unwrap();
    assert!(
        application
            .preview_state
            .spreadsheet_previews
            .workbook(&sheet_tab)
            .is_some()
    );
    application.close_project(project.clone());
    wait(application, &context, "project closed", |application, _| {
        texture(application).is_none()
            && application.preview_state.previews.error(&image).is_none()
            && application
                .preview_state
                .spreadsheet_previews
                .workbook(&sheet_tab)
                .is_none()
            && !application
                .services
                .state
                .projects
                .read()
                .contains_key(&project)
    });
}

const PDF_FILE: &str = "pages.pdf";

pub(super) fn pdf(pages: &[(&str, &str)]) -> Vec<u8> {
    use std::fmt::Write;
    let kids = pages
        .iter()
        .enumerate()
        .map(|(index, _)| format!("{} 0 R", 3 + index * 2))
        .collect::<Vec<_>>()
        .join(" ");
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        format!("<< /Type /Pages /Count {} /Kids [{kids}] >>", pages.len()),
    ];
    for (index, (attributes, content)) in pages.iter().enumerate() {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /Resources <<>> {attributes} /Contents {} 0 R >>",
            4 + index * 2
        ));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ));
    }
    let mut data = "%PDF-1.7\n".to_owned();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(data.len());
        writeln!(data, "{} 0 obj\n{object}\nendobj", index + 1).unwrap();
    }
    let xref = data.len();
    writeln!(data, "xref\n0 {}\n0000000000 65535 f ", objects.len() + 1).unwrap();
    for offset in offsets {
        writeln!(data, "{offset:010} 00000 n ").unwrap();
    }
    writeln!(
        data,
        "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF",
        objects.len() + 1
    )
    .unwrap();
    data.into_bytes()
}

#[cfg(target_os = "macos")]
#[test]
fn 실제_app_pdf_미리보기는_외부_수정_뒤_새_쪽수로_다시_읽고_첫쪽_초기_배율로_돌아간다() {
    let one = pdf(&[
        ("/MediaBox [0 0 4 2]", "1 0 0 rg 0 0 4 2 re f"),
        ("/MediaBox [0 0 4 2]", "0 0 1 rg 0 0 4 2 re f"),
    ]);
    let three = pdf(&[
        ("/MediaBox [0 0 4 2]", "1 0 0 rg 0 0 4 2 re f"),
        ("/MediaBox [0 0 4 2]", "0 1 0 rg 0 0 4 2 re f"),
        ("/MediaBox [0 0 4 2]", "0 0 1 rg 0 0 4 2 re f"),
    ]);
    let (mut fixture, context, project) = {
        let one = one.clone();
        open("preview-pdf-refresh", move |root| {
            std::fs::write(root.join(PDF_FILE), &one).unwrap();
            leaf(vec![file_tab(&root.join(PDF_FILE))])
        })
    };
    let root = fixture.directory.join("alpha");
    let path = root.join(PDF_FILE).to_str().unwrap().to_owned();
    let tab = {
        let layouts = fixture
            .application
            .as_ref()
            .unwrap()
            .services
            .state
            .layouts
            .read();
        let PaneNode::Leaf { tabs, .. } = &layouts[&project].root else {
            panic!("one pane")
        };
        tabs[0].id.clone()
    };
    let application = fixture.application.as_mut().unwrap();
    let output = wait(
        application,
        &context,
        "first pages",
        |application, output| {
            application.preview_state.pdf_previews.total_pages(&tab) == Some(2)
                && application
                    .preview_state
                    .pdf_previews
                    .texture(&tab)
                    .is_some_and(|texture| texture_meshes(output, texture.id()) > 0)
        },
    );
    let page = application
        .preview_state
        .pdf_previews
        .texture(&tab)
        .map(|texture| texture.id())
        .and_then(|texture| {
            output
                .shapes
                .iter()
                .find(|clipped| clipped.shape.texture_id() == texture)
        })
        .unwrap()
        .shape
        .visual_bounding_rect();
    let (viewport, orientation) =
        taide_native_ui::ui_scroll::inspection_area_at(&context, page.center())
            .expect("pdf-preview.tsx ScrollContainer");
    assert_eq!(orientation, taide_native_ui::ui_scroll::Orientation::Both);
    assert!(body().contains_rect(viewport), "{viewport:?}");
    let first = application
        .preview_state
        .pdf_previews
        .texture(&tab)
        .unwrap()
        .id();
    let moved = crate::preview_pdf::Selection {
        page: 2,
        zoom: crate::preview_pdf::INITIAL_ZOOM + 1,
    };
    assert!(application.preview_state.pdf_previews.change(&tab, moved));
    wait(
        application,
        &context,
        "second page",
        |application, output| {
            application
                .preview_state
                .pdf_previews
                .texture(&tab)
                .is_some_and(|texture| {
                    texture.id() != first && texture_meshes(output, texture.id()) > 0
                })
        },
    );
    let shown = application
        .preview_state
        .pdf_previews
        .texture(&tab)
        .unwrap()
        .id();
    let retained = application.preview_state.pdf_previews.retained_bytes();
    std::fs::write(root.join(PDF_FILE), &three).unwrap();
    record_change(application, &project, FsChangeKind::Modified, &path);
    let output = step(application, &context, Vec::new());
    assert_eq!(
        application.preview_state.pdf_previews.retained_bytes(),
        retained - one.len()
    );
    assert!(texture_meshes(&output, shown) > 0);
    assert_eq!(
        application.preview_state.pdf_previews.total_pages(&tab),
        Some(2)
    );
    assert_eq!(
        application.preview_state.pdf_previews.selection(&tab),
        Some(moved)
    );
    wait(application, &context, "external pages", |application, _| {
        application.preview_state.pdf_previews.total_pages(&tab) == Some(3)
            && application
                .preview_state
                .pdf_previews
                .selection(&tab)
                .is_some_and(|selection| {
                    selection.page == 1 && selection.zoom == crate::preview_pdf::INITIAL_ZOOM
                })
    });
}

#[test]
fn 실제_app_html_미리보기는_외부_수정_뒤_결과를_무효화하고_새_요청으로_다시_읽는다() {
    const PAGE_FILE: &str = "page.html";
    const SETTLE_FRAMES: usize = 8;
    let (mut fixture, context, project) = open("preview-html-refresh", |root| {
        std::fs::write(root.join(PAGE_FILE), "<p>first</p>").unwrap();
        leaf(vec![file_tab(&root.join(PAGE_FILE))])
    });
    let root = fixture.directory.join("alpha");
    let page = root.join(PAGE_FILE).to_str().unwrap().to_owned();
    let application = fixture.application.as_mut().unwrap();
    application
        .preview_state
        .open_with
        .set(page.clone(), crate::open_with::Mode::Preview);
    let token = |application: &NativeApplication| {
        application
            .preview_state
            .web_previews
            .active_request()
            .filter(|request| request.path == page)
            .map(|request| request.token)
    };
    let is_settled = |application: &NativeApplication| {
        token(application).is_none()
            && application
                .preview_state
                .web_previews
                .error(&page)
                .is_some()
    };
    wait(application, &context, "first request", |application, _| {
        token(application).is_some()
    });
    let first = token(application).unwrap();
    let deadline = Instant::now() + DEADLINE;
    let mut settled_frames = 0;
    while settled_frames < SETTLE_FRAMES {
        assert!(Instant::now() < deadline, "phase=first result settles");
        step(application, &context, Vec::new());
        settled_frames = if is_settled(application) {
            settled_frames + 1
        } else {
            0
        };
        crate::idle_step::idle(&context);
    }

    std::fs::write(root.join(PAGE_FILE), "<p>next</p>").unwrap();
    record_change(application, &project, FsChangeKind::Modified, &page);
    wait(
        application,
        &context,
        "external request",
        |application, _| {
            token(application).is_some_and(|token| token > first)
                && application
                    .preview_state
                    .web_previews
                    .error(&page)
                    .is_none()
        },
    );
    wait(
        application,
        &context,
        "external result",
        |application, _| is_settled(application),
    );
}

#[test]
fn 실제_app_앱_안_이름바꾸기는_미리보기_경로와_override를_옮긴다() {
    const EDITOR_FILE: &str = "editor.png";
    const RENAMED_IMAGE: &str = "renamed.png";
    const RENAMED_EDITOR: &str = "renamed-editor.png";
    let (mut fixture, context, project) = open("preview-rename", |root| {
        std::fs::write(root.join(IMAGE_FILE), png(FIRST_SIZE)).unwrap();
        std::fs::write(root.join(EDITOR_FILE), png(NEXT_SIZE)).unwrap();
        leaf(vec![
            file_tab(&root.join(IMAGE_FILE)),
            file_tab(&root.join(EDITOR_FILE)),
        ])
    });
    let root = fixture.directory.join("alpha");
    let image = root.join(IMAGE_FILE).to_str().unwrap().to_owned();
    let editor = root.join(EDITOR_FILE).to_str().unwrap().to_owned();
    let application = fixture.application.as_mut().unwrap();
    let tab_path = |application: &NativeApplication, name: &str| {
        crate::tabs::tabs_in(&application.services.state.layouts.read()[&project].root)
            .into_iter()
            .find_map(|tab| match &tab.kind {
                TabKind::File { path }
                    if std::path::Path::new(path).file_name()
                        == Some(std::ffi::OsStr::new(name)) =>
                {
                    Some(path.clone())
                }
                _ => None,
            })
    };
    let rename = |application: &mut NativeApplication, from: &str, to: &str| {
        let output = step(application, &context, Vec::new());
        let target = node_rect(&output, from, tab_bar()).unwrap_or_else(|| panic!("{from}"));
        step(
            application,
            &context,
            pointer(target.center(), egui::PointerButton::Secondary),
        );
        let label = presentation::message(&application.locale, "tab.rename", &[]);
        click_label(application, &context, &label, |_| egui::Rect::EVERYTHING);
        let focused = |output: &egui::FullOutput, value: &str| {
            super::auxiliary_window_tests::focused_text_input(output)
                .is_some_and(|(text, _, _)| text == value)
        };
        wait(application, &context, "rename input", |_, output| {
            focused(output, from)
        });
        step(application, &context, vec![egui::Event::Text(to.into())]);
        wait(application, &context, "renamed draft", |_, output| {
            focused(output, to)
        });
        step(
            application,
            &context,
            vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    };
    let texture = |application: &NativeApplication, path: &str| {
        application
            .preview_state
            .previews
            .texture(path)
            .map(|texture| texture.id())
    };
    wait(
        application,
        &context,
        "first image",
        |application, output| {
            texture(application, &image).is_some_and(|id| texture_meshes(output, id) > 0)
        },
    );
    application.apply_preview_intent(
        taide_native_ui::intents::preview::Intent::ReopenWith {
            path: editor.clone(),
            preview: false,
        },
        &context,
    );
    assert_eq!(
        application.preview_state.open_with.surface(&editor),
        crate::open_with::Surface::Editor
    );

    rename(application, IMAGE_FILE, RENAMED_IMAGE);
    let output = wait(
        application,
        &context,
        "renamed image",
        |application, output| {
            tab_path(application, IMAGE_FILE).is_none()
                && tab_path(application, RENAMED_IMAGE).is_some_and(|path| {
                    texture(application, &path).is_some_and(|id| texture_meshes(output, id) > 0)
                })
        },
    );
    assert!(shows_text(&output, RENAMED_IMAGE));
    assert!(!root.join(IMAGE_FILE).exists());
    assert_eq!(
        std::fs::read(root.join(RENAMED_IMAGE)).unwrap(),
        png(FIRST_SIZE)
    );

    rename(application, EDITOR_FILE, RENAMED_EDITOR);
    wait(application, &context, "renamed editor", |application, _| {
        tab_path(application, EDITOR_FILE).is_none()
            && tab_path(application, RENAMED_EDITOR).is_some_and(|path| {
                application.preview_state.open_with.surface(&path)
                    == crate::open_with::Surface::Editor
            })
    });
    assert!(root.join(RENAMED_EDITOR).exists());
}

#[test]
fn 실제_app_앱_안_삭제는_모든_뷰의_미리보기_탭을_닫고_캐시를_놓으며_다른_이미지는_남긴다() {
    use super::explorer_search_tests::delete_dialog_confirm;
    use super::project_rail_tests::isolated_trash;
    use super::search_panel_tests::click;
    const KEPT_FILE: &str = "kept.png";
    const HALF_SHARE: f32 = 50.0;
    let (mut fixture, context, project) = open("preview-delete", |root| {
        std::fs::write(root.join(IMAGE_FILE), png(FIRST_SIZE)).unwrap();
        std::fs::write(root.join(KEPT_FILE), png(NEXT_SIZE)).unwrap();
        PaneNode::Split {
            id: PaneId::new(),
            dir: SplitDir::Horizontal,
            children: vec![
                leaf(vec![
                    file_tab(&root.join(IMAGE_FILE)),
                    file_tab(&root.join(KEPT_FILE)),
                ]),
                leaf(vec![file_tab(&root.join(IMAGE_FILE))]),
            ],
            sizes: vec![HALF_SHARE, HALF_SHARE],
        }
    });
    let root = fixture.directory.join("alpha");
    let image = root.join(IMAGE_FILE).to_str().unwrap().to_owned();
    let kept = root.join(KEPT_FILE).to_str().unwrap().to_owned();
    let application = fixture.application.as_mut().unwrap();
    let trash = isolated_trash(&application.services.state);
    let texture = |application: &NativeApplication, path: &str| {
        application
            .preview_state
            .previews
            .texture(path)
            .map(|texture| texture.id())
    };
    let tab_paths = |application: &NativeApplication| {
        crate::tabs::tabs_in(&application.services.state.layouts.read()[&project].root)
            .into_iter()
            .filter_map(|tab| match &tab.kind {
                TabKind::File { path } => Some(path.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    wait(
        application,
        &context,
        "both views",
        |application, output| {
            texture(application, &image).is_some_and(|id| texture_meshes(output, id) == 2)
        },
    );

    application.queue_explorer_search_delete(vec![crate::explorer_delete::Request {
        project: project.clone(),
        path: image.clone(),
        name: IMAGE_FILE.into(),
    }]);
    let confirm = delete_dialog_confirm(application, &context, IMAGE_FILE);
    click(application, &context, confirm);
    let not_supported = presentation::message(&application.locale, "preview.notSupported", &[]);
    let output = wait(
        application,
        &context,
        "deleted in app",
        |application, output| {
            tab_paths(application) == [kept.clone()]
                && texture(application, &image).is_none()
                && application.preview_state.previews.error(&image).is_none()
                && texture(application, &kept).is_some_and(|id| texture_meshes(output, id) > 0)
        },
    );
    assert_eq!(body_texts(&output, &not_supported), 0);
    assert!(!root.join(IMAGE_FILE).exists());
    let moved = trash.moved().unwrap();
    assert_eq!(moved.len(), 1);
    assert_eq!(std::fs::read(&moved[0]).unwrap(), png(FIRST_SIZE));
}
