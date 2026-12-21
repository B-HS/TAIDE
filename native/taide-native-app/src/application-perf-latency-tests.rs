use super::*;
use crate::application::inlay_hints_tests::paint;
use crate::application::project_rail_tests::{
    self, insert_project, isolated_state, launch, project_ref, step,
};
use crate::perf_latency::{self, Counter, Metric, Recorder};
use taide_model::layout::PaneNode;
use taide_model::project::ShellSlotTree;

const DEADLINE: Duration = Duration::from_secs(10);
const FILE: &str = "typed.txt";
const TEXT: &str = "body\n";
const TYPED: &str = "x";
const SETTLE_FRAMES: usize = 3;
const SUMMARY_KEYS: [&str; 6] = ["count", "p50_us", "p95_us", "p99_us", "max_us", "overflow"];
const SCROLL_LINES: usize = 2_000;
const WHEEL_FRAMES: u64 = 4;
const WHEEL_LINES: f32 = 3.0;
const MICROSECOND_TRUNCATION_US: u64 = 1;

struct Typed {
    fixture: project_rail_tests::Fixture,
    context: egui::Context,
    path: String,
    body: egui::Id,
}

fn open(name: &str) -> Typed {
    open_with(name, TEXT)
}

fn open_with(name: &str, text: &str) -> Typed {
    let mut fixture = project_rail_tests::Fixture {
        directory: std::env::temp_dir().join(format!(
            "taide-native-perf-latency-{name}-{}",
            ProjectId::new()
        )),
        application: None,
    };
    let root = fixture.directory.join("alpha");
    std::fs::create_dir_all(fixture.directory.join("data")).unwrap();
    std::fs::create_dir_all(&root).unwrap();
    let root = root.canonicalize().unwrap();
    let path = root.join(FILE);
    std::fs::write(&path, text).unwrap();
    let path = path.to_str().unwrap().to_owned();
    let tab = Tab {
        id: TabId::new(),
        kind: TabKind::File { path: path.clone() },
        title: FILE.into(),
        pinned: false,
        preview: false,
        dirty: false,
        view_state: None,
    };
    let pane = PaneId::new();
    let state = isolated_state(fixture.directory.join("data"));
    let project = ProjectId::new();
    insert_project(&state, &project, &root, "alpha", false);
    if let Some(layout) = state.layouts.write().get_mut(&project) {
        layout.focused_pane = pane.clone();
        layout.root = PaneNode::Leaf {
            id: pane,
            active: Some(tab.id.clone()),
            tabs: vec![tab.clone()],
        };
    }
    {
        let mut session = state.session.write();
        let slot = ShellSlotId::new();
        session.projects = vec![project_ref(&project, &root, "alpha")];
        session.active_project = Some(project.clone());
        session.focused_shell_slot = Some(slot.clone());
        session.shell_slots = Some(ShellSlotTree::Leaf {
            slot_id: slot,
            project_id: project,
        });
    }
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let deadline = Instant::now() + DEADLINE;
    let body = loop {
        step(application, &context, Vec::new());
        let body = application
            .files
            .get(&path)
            .and_then(|file| {
                application
                    .store
                    .views()
                    .for_document(file.id)
                    .find(|view| view.key.tab == tab.id)
                    .map(|view| view.id)
            })
            .and_then(|view| crate::editor_context_menu::body(&context, view))
            .filter(|body| context.read_response(*body).is_some());
        if let Some(body) = body {
            context.memory_mut(|memory| memory.request_focus(body));
            break body;
        }
        assert!(Instant::now() < deadline, "editor body was not mounted");
        crate::idle_step::idle(&context);
    };
    step(application, &context, Vec::new());
    Typed {
        fixture,
        context,
        path,
        body,
    }
}

fn wheel() -> egui::Event {
    egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Line,
        delta: egui::vec2(0.0, -WHEEL_LINES),
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
    }
}

fn frame_with(
    application: &mut NativeApplication,
    context: &egui::Context,
    raw: Vec<egui::Event>,
    reaches_egui: bool,
) {
    let mut input = egui::RawInput {
        events: raw,
        ..Default::default()
    };
    eframe::App::raw_input_hook(application, context, &mut input);
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let events = if reaches_egui {
        input.events
    } else {
        Vec::new()
    };
    paint(application, context, events);
}

fn type_key(application: &mut NativeApplication, context: &egui::Context) {
    let mut input = egui::RawInput {
        events: vec![egui::Event::Text(TYPED.into())],
        ..Default::default()
    };
    eframe::App::raw_input_hook(application, context, &mut input);
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    paint(application, context, input.events);
    for _ in 0..SETTLE_FRAMES {
        step(application, context, Vec::new());
    }
}

fn text(application: &NativeApplication, path: &str) -> String {
    application
        .store
        .documents()
        .snapshot(application.files[path].id)
        .unwrap()
        .rope
        .to_string()
}

#[test]
fn 실제_app의_키_입력_한_번은_keypress_to_paint_표본_하나를_만들고_숨김_pane_요청은_0이다() {
    let mut typed = open("keypress");
    let context = typed.context.clone();
    let application = typed.fixture.application.as_mut().unwrap();
    let recorder = Arc::new(Recorder::new(true));
    application.latency = recorder.clone();

    type_key(application, &context);

    assert!(text(application, &typed.path).contains(TYPED));
    assert_eq!(recorder.histogram(Metric::KeypressPaint).count(), 1);
    assert_eq!(recorder.counter(Counter::HiddenPaneRepaintRequests), 0);
    assert_eq!(recorder.histogram(Metric::TerminalInputPaint).count(), 0);
    assert_eq!(recorder.histogram(Metric::ScrollFrame).count(), 0);
}

#[test]
fn 실제_app은_게이트가_꺼져_있으면_키_입력을_기록하지_않고_종료_때_파일을_쓰지_않는다() {
    let mut typed = open("gate-off");
    let context = typed.context.clone();
    let application = typed.fixture.application.as_mut().unwrap();
    let recorder = Arc::new(Recorder::new(false));
    application.latency = recorder.clone();

    type_key(application, &context);
    let data_dir = application.services.state.paths.data_dir.clone();
    assert!(text(application, &typed.path).contains(TYPED));
    eframe::App::on_exit(application);
    drop(typed.fixture.application.take());

    for metric in Metric::ALL {
        assert_eq!(recorder.histogram(metric).count(), 0, "{}", metric.name());
    }
    assert_eq!(recorder.counter(Counter::HiddenPaneRepaintRequests), 0);
    assert!(!data_dir.join(perf_latency::FILE_NAME).exists());
}

#[test]
fn 실제_app은_종료_때_격리_데이터_디렉터리에_native_지연_파일을_qa_형식으로_쓴다() {
    let mut typed = open("exit-file");
    let context = typed.context.clone();
    let application = typed.fixture.application.as_mut().unwrap();
    application.latency = Arc::new(Recorder::new(true));

    type_key(application, &context);
    let data_dir = application.services.state.paths.data_dir.clone();
    assert!(
        !data_dir.join(perf_latency::FILE_NAME).exists(),
        "프레임 경로는 파일을 쓰지 않는다"
    );
    eframe::App::on_exit(application);
    drop(typed.fixture.application.take());

    assert!(perf_latency::FILE_NAME.starts_with("native-"));
    assert!(data_dir.starts_with(&typed.fixture.directory));
    let written: serde_json::Value =
        serde_json::from_slice(&std::fs::read(data_dir.join(perf_latency::FILE_NAME)).unwrap())
            .unwrap();
    assert_eq!(written["format"], perf_latency::FORMAT);
    assert_eq!(written["version"], perf_latency::FORMAT_VERSION);
    assert_eq!(written["bucket_width_us"], perf_latency::BUCKET_WIDTH_US);
    assert_eq!(written["bucket_count"], perf_latency::BUCKET_COUNT);
    let metrics = written["metrics"].as_array().unwrap();
    let names = metrics
        .iter()
        .map(|metric| metric["name"].as_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(names, Metric::ALL.map(Metric::name));
    for metric in metrics {
        for key in SUMMARY_KEYS {
            assert!(metric[key].is_u64(), "{} {key}", metric["name"]);
        }
        assert!(metric["buckets"].is_array());
    }
    let keypress = &metrics[0];
    assert_eq!(keypress["count"], 1);
    let buckets = keypress["buckets"].as_array().unwrap();
    assert!(buckets.len() <= 1);
    let bucket_samples = buckets
        .iter()
        .map(|bucket| bucket["count"].as_u64().unwrap())
        .sum::<u64>();
    assert_eq!(
        bucket_samples + keypress["overflow"].as_u64().unwrap(),
        keypress["count"].as_u64().unwrap()
    );
    assert!(keypress["max_us"].as_u64().unwrap() > 0);
    if let Some(bucket) = buckets.first() {
        assert_eq!(bucket["count"], 1);
        assert_eq!(
            bucket["upper_us"].as_u64().unwrap() - bucket["lower_us"].as_u64().unwrap(),
            perf_latency::BUCKET_WIDTH_US
        );
    }
    assert!(keypress["p99_us"].as_u64().unwrap() <= keypress["max_us"].as_u64().unwrap());
    assert_eq!(
        written["counters"],
        serde_json::json!([{ "name": Counter::HiddenPaneRepaintRequests.name(), "value": 0 }])
    );

    let bytes = std::fs::read(data_dir.join(perf_latency::FILE_NAME)).unwrap();
    let warnings = taide_runtime::project_actions::restore_state(&isolated_state(data_dir.clone()));
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(
        std::fs::read(data_dir.join(perf_latency::FILE_NAME)).unwrap(),
        bytes,
        "공용 복원은 native 지연 파일을 읽거나 다시 쓰지 않는다"
    );
}

#[test]
fn 실제_app의_편집기_휠_스크롤은_편집기가_delta를_소비한_프레임도_scroll_frame_표본으로_센다() {
    let text = TEXT.repeat(SCROLL_LINES);
    let mut typed = open_with("editor-wheel", &text);
    let context = typed.context.clone();
    let center = context.read_response(typed.body).unwrap().rect.center();
    let application = typed.fixture.application.as_mut().unwrap();
    let recorder = Arc::new(Recorder::new(true));
    application.latency = recorder.clone();

    frame_with(
        application,
        &context,
        vec![egui::Event::PointerMoved(center)],
        true,
    );
    for _ in 0..WHEEL_FRAMES {
        frame_with(
            application,
            &context,
            vec![egui::Event::PointerMoved(center), wheel()],
            true,
        );
        assert_eq!(
            context.input(|input| input.smooth_scroll_delta),
            egui::Vec2::ZERO,
            "편집기가 프레임 안에서 휠 delta를 소비한다"
        );
    }

    assert_eq!(
        recorder.histogram(Metric::ScrollFrame).count(),
        WHEEL_FRAMES,
        "휠 프레임마다 그 프레임의 작업 시간 표본 하나"
    );
}

#[test]
fn 실제_app의_raw_input_hook이_받은_휠은_egui에_닿기_전에_빠져도_scroll_frame_표본으로_센다() {
    let mut typed = open("raw-wheel");
    let context = typed.context.clone();
    let application = typed.fixture.application.as_mut().unwrap();
    let recorder = Arc::new(Recorder::new(true));
    application.latency = recorder.clone();

    for _ in 0..WHEEL_FRAMES {
        frame_with(application, &context, vec![wheel()], false);
    }

    assert_eq!(
        recorder.histogram(Metric::ScrollFrame).count(),
        WHEEL_FRAMES
    );
    assert_eq!(recorder.histogram(Metric::KeypressPaint).count(), 0);
}

#[test]
fn 실제_app의_frame_ui_맨_앞은_raw_hook을_거치지_않은_휠도_smooth_scroll_delta로_scroll_frame_표본으로_센다()
 {
    let mut typed = open("smooth-wheel");
    let context = typed.context.clone();
    let application = typed.fixture.application.as_mut().unwrap();
    let recorder = Arc::new(Recorder::new(true));
    application.latency = recorder.clone();

    for _ in 0..WHEEL_FRAMES {
        step(application, &context, vec![wheel()]);
        assert_ne!(
            context.input(|input| input.smooth_scroll_delta),
            egui::Vec2::ZERO,
            "hover한 위젯이 없어 egui pass가 만든 delta가 프레임 끝까지 남는다"
        );
    }

    assert_eq!(
        recorder.histogram(Metric::ScrollFrame).count(),
        WHEEL_FRAMES
    );
}

#[test]
fn 실제_app의_스크롤_프레임_표본은_휠_프레임마다_하나이고_그_프레임을_그린_ui_pass_시간을_넘지_않는다()
 {
    let mut typed = open("draw-time");
    let context = typed.context.clone();
    let application = typed.fixture.application.as_mut().unwrap();
    let recorder = Arc::new(Recorder::new(true));
    application.latency = recorder.clone();

    let mut longest_pass_us = 0_u64;
    for _ in 0..WHEEL_FRAMES {
        let mut input = egui::RawInput {
            events: vec![wheel()],
            ..Default::default()
        };
        eframe::App::raw_input_hook(application, &context, &mut input);
        eframe::App::logic(application, &context, &mut eframe::Frame::_new_kittest());
        let pass_started = Instant::now();
        paint(application, &context, input.events);
        let pass_us = u64::try_from(pass_started.elapsed().as_micros()).unwrap();
        longest_pass_us = longest_pass_us.max(pass_us);
    }

    let histogram = recorder.histogram(Metric::ScrollFrame);
    assert_eq!(histogram.count(), WHEEL_FRAMES);
    assert!(
        histogram.max_us() <= longest_pass_us + MICROSECOND_TRUNCATION_US,
        "표본 {}µs는 그 프레임을 그린 ui pass {}µs 안의 시간이다",
        histogram.max_us(),
        longest_pass_us
    );
}
