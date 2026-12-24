use std::time::Duration;

use taide_model::{
    app_event::AppEvent, ids::ProjectId, paths::AppPaths, project::Project,
    terminal::PtySpawnOptions,
};
use taide_native_terminal::Rgb;
use taide_runtime::{AppState, EventSink, TaskSupervisor};
use tokio::time::timeout;

use super::*;

const DEADLINE: Duration = Duration::from_secs(3);
const SESSION_COUNT: usize = 2;
const ECHO_SHELL: &str = "/bin/cat";
const COLUMNS: u16 = 80;
const ROWS: u16 = 24;
const HISTORY: usize = 128;
const FRAME_BYTES: usize = 256 * 1024;
const FRAME_COUNT: usize = 64;
const FRAME_VISITS: usize = 4096;

struct Sink;

impl EventSink for Sink {
    fn publish(&self, _event: AppEvent) {}
}

struct Fixture {
    services: Arc<AppServices>,
    tasks: TaskSupervisor,
    hub: Hub,
    sessions: Vec<Arc<Session>>,
}

impl Fixture {
    async fn new() -> Self {
        Self::with_shells([ECHO_SHELL; SESSION_COUNT]).await
    }

    async fn with_shells(shells: [&str; SESSION_COUNT]) -> Self {
        let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
        let state = AppState::new(AppPaths::new(
            std::env::temp_dir().join(format!("taide-prepared-input-{}", ProjectId::new())),
        ));
        let project = ProjectId::new();
        state.projects.write().insert(
            project.clone(),
            Project {
                id: project.clone(),
                root: env!("CARGO_MANIFEST_DIR").into(),
                name: "synthetic input".into(),
                capabilities: Vec::new(),
                root_missing: false,
                last_opened_at: 0.0,
                display: Default::default(),
            },
        );
        let services = crate::bootstrap::services(state, tasks.clone(), Arc::new(Sink));
        let hub = Hub::new(
            services.clone(),
            crate::terminal_host::Limits {
                sessions: SESSION_COUNT,
                core: Default::default(),
                frames: crate::terminal_frames::Limits {
                    bytes: FRAME_BYTES,
                    count: FRAME_COUNT,
                    visits: FRAME_VISITS,
                },
                writer: crate::terminal_writer::Limits {
                    bytes: FRAME_BYTES,
                    count: 1,
                },
            },
        )
        .unwrap();
        let mut sessions = Vec::new();
        for shell in shells {
            let id = hub
                .spawn(
                    PtySpawnOptions {
                        project_id: project.clone(),
                        cwd: env!("CARGO_MANIFEST_DIR").into(),
                        shell: Some(shell.into()),
                        cols: COLUMNS,
                        rows: ROWS,
                        scrollback_bytes: None,
                    },
                    HISTORY,
                    async { Vec::new() },
                    crate::terminal_dispatch::EffectPorts {
                        command_colors: Default::default(),
                        updated: Arc::new(|| {}),
                        color: Arc::new(|_| Ok(Rgb { r: 0, g: 0, b: 0 })),
                        geometry: Arc::new(|| {
                            Ok(WindowSize {
                                num_cols: COLUMNS,
                                num_lines: ROWS,
                                cell_width: 1,
                                cell_height: 1,
                            })
                        }),
                        event: Arc::new(|_| Ok(())),
                        stream: Arc::new(|_| Ok(())),
                    },
                )
                .await
                .unwrap();
            sessions.push(hub.get(&id).unwrap());
        }
        Self {
            services,
            tasks,
            hub,
            sessions,
        }
    }

    async fn finish(self) {
        for session in &self.sessions {
            if self.hub.get(session.id()).is_some() {
                timeout(DEADLINE, self.hub.close(session.id()))
                    .await
                    .unwrap()
                    .unwrap();
            }
        }
        self.services.terminal.shutdown();
        timeout(DEADLINE, self.services.terminal.wait_for_idle())
            .await
            .unwrap()
            .unwrap();
        timeout(DEADLINE, self.tasks.shutdown()).await.unwrap();
        assert_eq!(self.tasks.tracked_count(), 0);
    }
}

fn epoch(session: &Session) -> u64 {
    session
        .snapshot(|snapshot| snapshot.core.selection_stamp().unwrap().input_epoch)
        .unwrap()
}

fn prepare(session: &Session, input: NativeInput<'_>, capacity: usize) -> PreparedInput {
    match session.prepare_input(input, capacity).unwrap() {
        InputPreparation::Prepared(prepared) => prepared,
        InputPreparation::Local(action) => panic!("expected prepared input, got {action:?}"),
    }
}

#[tokio::test]
async fn prepared_input은_소유_입장_퇴역과_재시도_epoch를_보존한다() {
    const CAPACITY: usize = 64;
    let fixture = Fixture::new().await;
    let source = &fixture.sessions[0];
    let foreign = &fixture.sessions[1];
    let initial = epoch(source);
    let foreign_initial = epoch(foreign);
    assert!(
        source
            .prepare_input(NativeInput::CommittedText("too-long"), 1)
            .is_err()
    );
    assert_eq!(epoch(source), initial);
    assert!(
        foreign
            .admit_prepared_input(prepare(source, NativeInput::CommittedText("x"), CAPACITY))
            .is_err()
    );
    assert_eq!(epoch(foreign), foreign_initial);
    assert!(
        source
            .submit_prepared_input(
                &fixture.services,
                prepare(source, NativeInput::CommittedText("x"), CAPACITY),
                CAPACITY,
                true
            )
            .is_err()
    );
    let captured = prepare(source, NativeInput::CommittedText("x\n"), CAPACITY);
    assert_eq!(epoch(source), initial);
    let admitted = source.admit_prepared_input(captured).unwrap();
    assert_eq!(epoch(source), initial + 1);
    let pending = match source
        .submit_prepared_input(&fixture.services, admitted, CAPACITY, true)
        .unwrap()
    {
        InputResult::Pending(pending) => pending,
        _ => panic!("deferred input did not produce a pending write"),
    };
    assert_eq!(epoch(source), initial + 1);
    let receipt = match source.retry_input(&fixture.services, pending).unwrap() {
        InputResult::Write(receipt) => receipt,
        _ => panic!("empty writer did not admit the pending write"),
    };
    timeout(DEADLINE, receipt.wait()).await.unwrap().unwrap();
    assert_eq!(epoch(source), initial + 1);
    let focus = source
        .admit_prepared_input(prepare(source, NativeInput::Focus(true), CAPACITY))
        .unwrap();
    assert!(matches!(
        source
            .submit_prepared_input(&fixture.services, focus, CAPACITY, false)
            .unwrap(),
        InputResult::Local(InputAction::Ignore)
    ));
    assert_eq!(epoch(source), initial + 1);
    let wrong = source
        .admit_prepared_input(prepare(source, NativeInput::CommittedText("y"), CAPACITY))
        .unwrap();
    assert!(
        foreign
            .submit_prepared_input(&fixture.services, wrong, CAPACITY, false)
            .is_err()
    );
    assert_eq!(epoch(foreign), foreign_initial);
    let retired_admission = prepare(source, NativeInput::CommittedText("z"), CAPACITY);
    let retired_submission = source
        .admit_prepared_input(prepare(source, NativeInput::CommittedText("z"), CAPACITY))
        .unwrap();
    timeout(DEADLINE, fixture.hub.close(source.id()))
        .await
        .unwrap()
        .unwrap();
    assert!(
        source
            .prepare_input(NativeInput::CommittedText("z"), CAPACITY)
            .is_err()
    );
    assert!(source.admit_prepared_input(retired_admission).is_err());
    assert!(
        source
            .submit_prepared_input(&fixture.services, retired_submission, CAPACITY, false)
            .is_err()
    );
    fixture.finish().await;
}

#[tokio::test]
async fn 입력_오류는_성공한_후속_입력과_write_뒤에_해제된다() {
    let fixture = Fixture::new().await;
    let source = &fixture.sessions[0];
    let mut view = View {
        session: source.id().into(),
        ..Default::default()
    };
    let oversized = "x".repeat(INPUT_BYTES + 1);
    submit_input(
        &mut view,
        source,
        &fixture.services,
        NativeInput::CommittedText(&oversized),
    );
    assert!(view.error.is_some());
    submit_input(
        &mut view,
        source,
        &fixture.services,
        NativeInput::Focus(true),
    );
    assert!(view.error.is_some());
    submit_input(
        &mut view,
        source,
        &fixture.services,
        NativeInput::CommittedText("x"),
    );
    assert_eq!(view.error, None);
    view.outbox.lock().unwrap().error = Some("synthetic write failure".into());
    timeout(DEADLINE, async {
        loop {
            let is_drained = {
                let mut outbox = view.outbox.lock().unwrap();
                outbox.poll(source, &fixture.services);
                outbox.receipts.is_empty()
            };
            if is_drained {
                break;
            }
            crate::idle_step::idle_async(None).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(view.outbox.lock().unwrap().error, None);
    fixture.finish().await;
}

#[tokio::test]
async fn 큰_붙여넣기는_느린_프로그램에도_나뉘어_순서대로_들어가고_bracketed_표시는_한_번이며_뒤에_친_글자는_끝에_온다()
 {
    const PASTED_BYTES: usize = 1024 * 1024;
    const LINE: &str = "가나다라 long terminal paste line\n";
    const TYPED: &str = "typed";
    const READER_DELAY_SECONDS: u32 = 1;
    const PASTE_DEADLINE: Duration = Duration::from_secs(30);
    const PROBE: &str = "x";
    const PROBE_BYTES: usize = 64;
    let fixture = Fixture::with_shells(["/bin/sh", ECHO_SHELL]).await;
    let session = &fixture.sessions[0];
    let services = &fixture.services;
    let text = LINE.repeat(PASTED_BYTES / LINE.len() + 1);
    let expected = format!("\x1b[200~{}\x1b[201~{TYPED}", text.replace('\n', "\r"));
    let received = std::env::temp_dir().join(format!("taide-paste-{}", ProjectId::new()));
    let command = format!(
        "stty raw -echo; printf '\\033[?2004h'; sleep {READER_DELAY_SECONDS}; head -c {} > '{}'; exit\r",
        expected.len(),
        received.display()
    );
    session
        .input(services, NativeInput::CommittedText(&command), INPUT_BYTES)
        .unwrap();
    timeout(PASTE_DEADLINE, async {
        while prepare(session, NativeInput::Paste(PROBE), PROBE_BYTES).payload_capacity()
            == PROBE.len()
        {
            crate::idle_step::idle_async(None).await;
        }
    })
    .await
    .expect("the shell turned bracketed paste on");

    let mut outbox = Outbox::default();
    outbox
        .submit(session, services, NativeInput::Paste(&text))
        .unwrap();
    assert!(
        outbox.paste_bytes > 0,
        "the slow reader leaves the rest queued"
    );
    outbox
        .submit(session, services, NativeInput::CommittedText(TYPED))
        .unwrap();
    timeout(PASTE_DEADLINE, async {
        while outbox.is_pending() {
            outbox.poll(session, services);
            assert_eq!(outbox.error, None);
            crate::idle_step::idle_async(None).await;
        }
        while std::fs::metadata(&received).map_or(0, |file| file.len()) < expected.len() as u64 {
            crate::idle_step::idle_async(None).await;
        }
    })
    .await
    .expect("the whole paste reached the program");
    assert_eq!((outbox.paste_bytes, outbox.bytes), (0, 0));
    let bytes = std::fs::read(&received).unwrap();
    std::fs::remove_file(&received).unwrap();
    assert!(bytes == expected.as_bytes(), "the program read other bytes");
    fixture.finish().await;
}

#[tokio::test]
async fn 붙여넣기_상한을_넘는_글은_아무것도_보내지_않고_번역된_오류를_한_번_알린다() {
    let fixture = Fixture::new().await;
    let source = &fixture.sessions[0];
    let initial = epoch(source);
    let oversized = "x".repeat(PASTE_BYTES + 1);
    let order = WireOrder {
        viewport: egui::ViewportId::ROOT,
        event: EventOrder { frame: 0, index: 0 },
        phase: WirePhase::Input,
    };
    let mut outbox = Outbox::default();
    for result in [
        outbox.stage(source, NativeInput::Paste(&oversized), order),
        outbox.submit(source, &fixture.services, NativeInput::Paste(&oversized)),
    ] {
        assert!(matches!(
            result,
            Err(AppError::Localized(error)) if error.key == "terminal.pasteTooLarge"
        ));
    }
    assert!(!outbox.is_pending());
    assert_eq!(epoch(source), initial);
    let above_one_write = "x".repeat(INPUT_BYTES + 1);
    outbox
        .stage(source, NativeInput::Paste(&above_one_write), order)
        .unwrap();
    assert!(outbox.paste_bytes > INPUT_BYTES);
    assert_eq!(outbox.staged_bytes, 0);
    outbox.clear();
    assert_eq!(outbox.paste_bytes, 0);

    let mut view = View {
        session: source.id().into(),
        ..Default::default()
    };
    submit_input(
        &mut view,
        source,
        &fixture.services,
        NativeInput::Paste(&oversized),
    );
    let mut views = Views::default();
    views
        .views
        .insert((egui::ViewportId::ROOT, PaneId::new(), TabId::new()), view);
    assert!(views.take_paste_failure().is_some());
    assert!(views.take_paste_failure().is_none());
    fixture.finish().await;
}

#[tokio::test]
async fn staged_input은_count_byte_focus_상한을_입장전에_검사한다() {
    let fixture = Fixture::new().await;
    let source = &fixture.sessions[0];
    let initial = epoch(source);
    let order = |index, phase| WireOrder {
        viewport: egui::ViewportId::ROOT,
        event: EventOrder { frame: 0, index },
        phase,
    };
    let mut outbox = Outbox::default();
    for index in 0..INPUT_RECEIPTS {
        outbox
            .stage(
                source,
                NativeInput::CommittedText("x"),
                order(index, WirePhase::Input),
            )
            .unwrap();
    }
    assert_eq!(epoch(source), initial + INPUT_RECEIPTS as u64);
    assert_eq!(outbox.capacity(), 0);
    assert!(
        outbox
            .stage(
                source,
                NativeInput::CommittedText("not-admitted"),
                order(INPUT_RECEIPTS, WirePhase::Input)
            )
            .is_err()
    );
    assert_eq!(epoch(source), initial + INPUT_RECEIPTS as u64);
    assert!(matches!(
        outbox
            .stage(
                source,
                NativeInput::Preedit("local-only"),
                order(INPUT_RECEIPTS, WirePhase::Input)
            )
            .unwrap(),
        Some(InputAction::Ignore)
    ));
    for index in 0..INPUT_RECEIPTS {
        outbox
            .stage(
                source,
                NativeInput::Focus(index % 2 == 0),
                order(index, WirePhase::FocusGain),
            )
            .unwrap();
    }
    assert!(
        outbox
            .stage(
                source,
                NativeInput::Focus(false),
                order(INPUT_RECEIPTS, WirePhase::FocusLoss)
            )
            .is_err()
    );
    assert_eq!(epoch(source), initial + INPUT_RECEIPTS as u64);
    assert!(outbox.staged_bytes <= QUEUED_INPUT_BYTES);
    assert!(outbox.staged_focus_bytes <= FOCUS_QUEUE_BYTES);
    outbox.clear();
    assert!(!outbox.is_pending());
    assert_eq!(outbox.staged_bytes, 0);
    assert_eq!(outbox.staged_focus_bytes, 0);
    let text = "x".repeat(INPUT_BYTES);
    let capacity = QUEUED_INPUT_BYTES / (INPUT_BYTES + size_of::<StagedInput>());
    assert!(capacity < INPUT_RECEIPTS);
    for index in 0..capacity {
        outbox
            .stage(
                source,
                NativeInput::CommittedText(&text),
                order(index, WirePhase::Input),
            )
            .unwrap();
    }
    let accepted = epoch(source);
    assert!(
        outbox
            .stage(
                source,
                NativeInput::CommittedText(&text),
                order(capacity, WirePhase::Input)
            )
            .is_err()
    );
    assert_eq!(epoch(source), accepted);
    assert_eq!(accepted, initial + (INPUT_RECEIPTS + capacity) as u64);
    assert!(outbox.staged_bytes <= QUEUED_INPUT_BYTES);
    outbox.clear();
    fixture.finish().await;
}

#[tokio::test]
async fn shift_page와_입력은_xterm처럼_rows_빼기_1행씩_스크롤하고_사용자_입력과_조합은_바닥으로_돌아간다()
 {
    const HISTORY_LINES: usize = 60;
    const SCROLLED: usize = 10;
    const POLL: Duration = Duration::from_millis(10);
    let fixture = Fixture::new().await;
    let session = &fixture.sessions[0];
    let services = fixture.services.clone();
    let page = usize::from(ROWS) - 1;
    session
        .input(
            &services,
            NativeInput::CommittedText(&"x\n".repeat(HISTORY_LINES)),
            FRAME_BYTES,
        )
        .unwrap();
    timeout(DEADLINE, async {
        while session
            .snapshot(|snapshot| snapshot.core.grid().unwrap().history_size())
            .unwrap()
            < page * 2
        {
            tokio::time::sleep(POLL).await;
        }
    })
    .await
    .unwrap();
    let context = egui::Context::default();
    let send = |view: &mut View, event: Event| {
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            assert!(handle_input(
                view,
                ui,
                session,
                &services,
                &event,
                ROWS,
                &KeymapDecision::None
            ));
        });
        output.textures_delta.clear();
    };
    let key = |key: egui::Key, modifiers: egui::Modifiers| Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    };
    let mut view = View::default();
    send(&mut view, key(egui::Key::PageUp, egui::Modifiers::SHIFT));
    assert_eq!(view.offset, page);
    send(&mut view, key(egui::Key::PageUp, egui::Modifiers::SHIFT));
    assert_eq!(view.offset, page * 2);
    send(&mut view, key(egui::Key::PageDown, egui::Modifiers::SHIFT));
    assert_eq!(view.offset, page);
    send(&mut view, key(egui::Key::ArrowUp, egui::Modifiers::MAC_CMD));
    assert_eq!(view.offset, page);
    send(&mut view, Event::Text("a".into()));
    assert_eq!(view.offset, 0);
    for event in [
        key(egui::Key::ArrowUp, egui::Modifiers::NONE),
        Event::Paste("p".into()),
        Event::Ime(ImeEvent::Preedit {
            text: "ㅎ".into(),
            active_range_chars: None,
        }),
    ] {
        view.offset = SCROLLED;
        send(&mut view, event);
        assert_eq!(view.offset, 0);
    }
    assert_eq!(view.preedit, "ㅎ");
    send(&mut view, Event::Ime(ImeEvent::Commit("하".into())));
    assert!(view.preedit.is_empty());
    fixture.finish().await;
}

fn attached_size(
    fixture: &Fixture,
    context: &egui::Context,
    screen: egui::Vec2,
) -> (Size, egui::FullOutput) {
    let mut views = Views::default();
    let mut commands = Vec::new();
    let locale = ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        warnings: Vec::new(),
        messages: Default::default(),
    };
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, screen)),
            ..Default::default()
        },
        |ui| {
            views
                .show(
                    ui,
                    Request {
                        pane: &PaneId::new(),
                        tab: &TabId::new(),
                        session_id: "",
                        hub: &fixture.hub,
                        services: &fixture.services,
                        appearance: &waiting_appearance(),
                        locale: &locale,
                        request_focus: false,
                        commands: &mut commands,
                    },
                )
                .unwrap();
        },
    );
    output.textures_delta.clear();
    let Some(HostCommand::TerminalAgent(crate::domains::terminal_agent::Command::AttachTerminal {
        size,
        ..
    })) = commands.pop()
    else {
        panic!("expected an attach command")
    };
    (size, output)
}

fn waiting_appearance() -> Appearance {
    const COLOR: Rgb = Rgb {
        r: 31,
        g: 32,
        b: 33,
    };
    Appearance {
        command_colors: Default::default(),
        font: FontId::monospace(WAITING_FONT_SIZE),
        ansi: [COLOR; ANSI_COUNT],
        foreground: COLOR,
        background: WAITING_BACKGROUND,
        cursor: COLOR,
        selection: Color32::BLUE,
        status: taide_native_ui::terminal_surface::StatusColors {
            failed: Color32::RED,
            exited: Color32::GRAY,
        },
    }
}

const WAITING_FONT_SIZE: f32 = 13.0;
const WAITING_BACKGROUND: Rgb = Rgb { r: 7, g: 8, b: 9 };
const WAITING_SCREEN: egui::Vec2 = vec2(1103.0, 811.0);

#[tokio::test]
async fn 칸_크기는_xterm처럼_폭을_물리_픽셀로_내리고_높이를_올려_열과_행_수를_정한다() {
    const RETINA: f32 = 2.0;
    let fixture = Fixture::new().await;
    for scale in [1.0, RETINA] {
        let context = egui::Context::default();
        context.set_pixels_per_point(scale);
        let mut advance = 0.0;
        let mut height = 0.0;
        context
            .run_ui(egui::RawInput::default(), |ui| {
                let font = waiting_appearance().font;
                advance = ui.fonts_mut(|fonts| fonts.glyph_width(&font, 'W')) * scale;
                height = ui.fonts_mut(|fonts| fonts.row_height(&font)) * scale;
            })
            .textures_delta
            .clear();
        let width = if scale < RETINA {
            advance.round()
        } else {
            advance.floor()
        };
        assert!(advance.fract() > 0.0 && height.fract() > 0.0);
        let (size, _) = attached_size(&fixture, &context, WAITING_SCREEN);
        let columns = ((WAITING_SCREEN.x - crate::terminal_ruler::WIDTH as f32) * scale / width)
            .floor() as u16;
        let rows = (WAITING_SCREEN.y * scale / height.ceil()).floor() as u16;
        assert_eq!((size.columns, size.rows), (columns, rows), "{scale}");
    }
    fixture.finish().await;
}

#[tokio::test]
async fn 셸이_붙기_전의_터미널은_원본처럼_터미널_배경색으로_가득_칠한다() {
    let fixture = Fixture::new().await;
    let context = egui::Context::default();
    let (_, output) = attached_size(&fixture, &context, WAITING_SCREEN);
    assert!(output.shapes.iter().any(|clipped| {
        matches!(
            &clipped.shape,
            egui::Shape::Rect(rect)
                if rect.fill == color32(WAITING_BACKGROUND)
                    && rect.rect.size() == WAITING_SCREEN
        )
    }));
    fixture.finish().await;
}

#[test]
fn 다른_칸을_누른_직후의_두_번_누르기는_브라우저처럼_새로_세어_단어를_고르고_간격을_넘긴_누름도_새로_센다()
 {
    const DELAY: f64 = 0.5;
    const HERE: egui::Pos2 = pos2(200.0, 100.0);
    const ELSEWHERE: egui::Pos2 = pos2(20.0, 20.0);
    let options = egui::InputOptions {
        max_double_click_delay: DELAY,
        ..Default::default()
    };
    let counts = |presses: &[(f64, egui::Pos2)]| {
        let mut clicks = Clicks::default();
        presses
            .iter()
            .map(|(time, position)| {
                let count = clicks.press(*time, *position, options);
                clicks.completed(*time, *position);
                count
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        counts(&[(1.0, ELSEWHERE), (1.2, HERE), (1.35, HERE), (1.5, HERE)]),
        [1, 1, DOUBLE_CLICK_COUNT, TRIPLE_CLICK_COUNT]
    );
    assert_eq!(
        counts(&[(1.0, HERE), (1.4, HERE), (1.98, HERE)]),
        [1, DOUBLE_CLICK_COUNT, 1]
    );
}
