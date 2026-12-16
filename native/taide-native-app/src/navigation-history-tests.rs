use super::*;
use taide_native_editor::store::{EditorLimits, EditorStore};

const FIRST_LINE: u32 = 1;
const SOURCE_LINE: u32 = 10;
const DEFINITION_LINE: u32 = 40;
const FIRST_COLUMN: u32 = 1;
const DOCUMENT_LIMIT: usize = 4;
const DOCUMENT_BYTES: usize = 64;

fn documents(store: &mut EditorStore, count: usize) -> Vec<DocumentId> {
    (0..count)
        .map(|_| {
            store
                .open_untitled(TabId::new(), "", "plaintext".into())
                .unwrap()
        })
        .collect()
}

fn store() -> EditorStore {
    EditorStore::new(EditorLimits {
        max_documents: DOCUMENT_LIMIT,
        max_views: DOCUMENT_LIMIT,
        max_undo_groups: 1,
        max_document_bytes: DOCUMENT_BYTES,
    })
    .unwrap()
}

fn at(project: &ProjectId, path: &str, line: u32) -> Location {
    Location {
        project: project.clone(),
        path: path.into(),
        line,
        column: FIRST_COLUMN,
    }
}

fn lines(history: &History) -> Vec<(String, u32)> {
    history
        .entries()
        .map(|location| (location.path.clone(), location.line))
        .collect()
}

fn land(history: &mut History, target: Location, now: Instant) {
    history.record(target.clone(), Cause::Jump, now);
    assert!(!history.is_moving_to(&target), "{target:?} never landed");
    assert_eq!(history.current(), Some(&target));
}

#[test]
fn 정의로_이동하면_뒤로는_떠난_파일의_줄로_앞으로는_정의_위치로_가고_열기_사이에_보인_복원_커서는_남지_않는다()
 {
    let project = ProjectId::new();
    let now = Instant::now();
    let mut history = History::default();
    history.record(at(&project, "a.rs", FIRST_LINE), Cause::Settle, now);
    history.record(at(&project, "a.rs", SOURCE_LINE), Cause::User, now);
    history.record(at(&project, "b.rs", FIRST_LINE), Cause::Settle, now);
    history.record(at(&project, "b.rs", DEFINITION_LINE), Cause::Jump, now);
    assert_eq!(
        lines(&history),
        [
            ("a.rs".into(), SOURCE_LINE),
            ("b.rs".into(), DEFINITION_LINE)
        ]
    );
    let back = history.go(Direction::Back, now).unwrap();
    assert_eq!(back, at(&project, "a.rs", SOURCE_LINE));
    history.record(at(&project, "b.rs", DEFINITION_LINE), Cause::Settle, now);
    history.record(at(&project, "a.rs", FIRST_LINE), Cause::Settle, now);
    assert!(history.is_moving_to(&back));
    land(&mut history, back, now);
    let forward = history.go(Direction::Forward, now).unwrap();
    assert_eq!(forward, at(&project, "b.rs", DEFINITION_LINE));
    land(&mut history, forward, now);
    assert_eq!(history.entries().count(), 2);
}

#[test]
fn 사용자가_고른_탭에서_입력한_뒤의_정의_이동은_도착한_탭_위치를_따로_남긴다() {
    let project = ProjectId::new();
    let now = Instant::now();
    let mut history = History::default();
    history.record(at(&project, "a.rs", SOURCE_LINE), Cause::User, now);
    history.record(at(&project, "b.rs", FIRST_LINE), Cause::Settle, now);
    history.record(at(&project, "b.rs", FIRST_LINE), Cause::User, now);
    history.record(at(&project, "b.rs", DEFINITION_LINE), Cause::Jump, now);
    assert_eq!(
        lines(&history),
        [
            ("a.rs".into(), SOURCE_LINE),
            ("b.rs".into(), FIRST_LINE),
            ("b.rs".into(), DEFINITION_LINE)
        ]
    );
}

#[test]
fn 탭_세_개를_차례로_활성화하면_뒤로_두_번은_첫_탭이고_앞으로는_둘째_탭이다() {
    let project = ProjectId::new();
    let now = Instant::now();
    let mut history = History::default();
    for path in ["a.rs", "b.rs", "c.rs"] {
        history.record(at(&project, path, FIRST_LINE), Cause::Settle, now);
    }
    let first = history.go(Direction::Back, now).unwrap();
    assert_eq!(first.path, "b.rs");
    land(&mut history, first, now);
    let second = history.go(Direction::Back, now).unwrap();
    assert_eq!(second.path, "a.rs");
    land(&mut history, second, now);
    assert_eq!(history.go(Direction::Back, now), None);
    let forward = history.go(Direction::Forward, now).unwrap();
    assert_eq!(forward.path, "b.rs");
    land(&mut history, forward, now);
    assert_eq!(history.entries().count(), 3);
}

#[test]
fn 뒤로_간_뒤_새_위치가_기록되면_앞으로_항목은_사라진다() {
    let project = ProjectId::new();
    let now = Instant::now();
    let mut history = History::default();
    for path in ["a.rs", "b.rs", "c.rs"] {
        history.record(at(&project, path, FIRST_LINE), Cause::Settle, now);
    }
    let back = history.go(Direction::Back, now).unwrap();
    land(&mut history, back, now);
    history.record(at(&project, "d.rs", FIRST_LINE), Cause::Settle, now);
    assert_eq!(
        lines(&history),
        [
            ("a.rs".into(), FIRST_LINE),
            ("b.rs".into(), FIRST_LINE),
            ("d.rs".into(), FIRST_LINE)
        ]
    );
    assert_eq!(history.go(Direction::Forward, now), None);
}

#[test]
fn 같은_파일에서_10줄_이하_사용자_이동은_기록하지_않고_11줄_이동은_기록한다() {
    let project = ProjectId::new();
    let now = Instant::now();
    let mut history = History::default();
    history.record(at(&project, "a.rs", FIRST_LINE), Cause::Settle, now);
    let near = FIRST_LINE + SAME_FILE_LINE_DISTANCE;
    history.record(at(&project, "a.rs", near), Cause::User, now);
    assert_eq!(lines(&history), [("a.rs".into(), near)]);
    let far = near + SAME_FILE_LINE_DISTANCE + 1;
    history.record(at(&project, "a.rs", far), Cause::User, now);
    assert_eq!(
        lines(&history),
        [("a.rs".into(), near), ("a.rs".into(), far)]
    );
    assert_eq!(
        history.go(Direction::Back, now),
        Some(at(&project, "a.rs", near))
    );
}

#[test]
fn 글자_입력은_줄이_멀리_바뀌어도_새_항목_없이_현재_항목의_위치만_고친다() {
    let project = ProjectId::new();
    let viewport = ViewportId::ROOT;
    let document = documents(&mut store(), 1)[0];
    let now = Instant::now();
    let mut windows = Windows::default();
    let sample = |line: u32, revision: u64, is_user: bool| Sample {
        location: at(&project, "a.rs", line),
        document,
        revision,
        is_jump: false,
        is_user,
    };
    windows.observe(viewport, sample(FIRST_LINE, 1, false), now);
    let typed = FIRST_LINE + SAME_FILE_LINE_DISTANCE * 3;
    windows.observe(viewport, sample(typed, 2, true), now);
    assert_eq!(lines(windows.history(viewport)), [("a.rs".into(), typed)]);
    let clicked = typed + SAME_FILE_LINE_DISTANCE + 1;
    windows.observe(viewport, sample(clicked, 2, true), now);
    assert_eq!(
        lines(windows.history(viewport)),
        [("a.rs".into(), typed), ("a.rs".into(), clicked)]
    );
}

#[test]
fn 쉰한_번째_기록은_가장_오래된_항목을_버린다() {
    let project = ProjectId::new();
    let now = Instant::now();
    let mut history = History::default();
    let paths = (0..=HISTORY_LIMIT)
        .map(|index| format!("{index}.rs"))
        .collect::<Vec<_>>();
    for path in &paths[..HISTORY_LIMIT] {
        history.record(at(&project, path, FIRST_LINE), Cause::Settle, now);
    }
    assert_eq!(history.entries().count(), HISTORY_LIMIT);
    assert_eq!(history.entries().next().unwrap().path, paths[0]);
    history.record(
        at(&project, &paths[HISTORY_LIMIT], FIRST_LINE),
        Cause::Settle,
        now,
    );
    assert_eq!(history.entries().count(), HISTORY_LIMIT);
    assert_eq!(history.entries().next().unwrap().path, paths[1]);
    assert_eq!(history.current().unwrap().path, paths[HISTORY_LIMIT]);
}

#[test]
fn 연속한_같은_파일_같은_줄은_정의_이동이어도_한_번만_기록한다() {
    let project = ProjectId::new();
    let now = Instant::now();
    let mut history = History::default();
    history.record(at(&project, "a.rs", SOURCE_LINE), Cause::User, now);
    let same_line = Location {
        column: FIRST_COLUMN + 4,
        ..at(&project, "a.rs", SOURCE_LINE)
    };
    history.record(same_line.clone(), Cause::Jump, now);
    assert_eq!(history.entries().collect::<Vec<_>>(), [&same_line]);
    history.record(at(&project, "a.rs", SOURCE_LINE + 1), Cause::Jump, now);
    assert_eq!(history.entries().count(), 2);
}

#[test]
fn 사라진_뒤로_대상을_건너뛰면_그_항목을_빼고_더_앞의_항목으로_가고_없으면_제자리에_남는다() {
    let project = ProjectId::new();
    let now = Instant::now();
    let mut history = History::default();
    for path in ["a.rs", "b.rs", "c.rs"] {
        history.record(at(&project, path, FIRST_LINE), Cause::Settle, now);
    }
    let missing = history.go(Direction::Back, now).unwrap();
    assert_eq!(missing.path, "b.rs");
    let next = history.skip(&missing, now).unwrap();
    assert_eq!(next.path, "a.rs");
    assert_eq!(
        lines(&history),
        [("a.rs".into(), FIRST_LINE), ("c.rs".into(), FIRST_LINE)]
    );
    let gone = history.skip(&next, now);
    assert_eq!(gone, None);
    assert_eq!(lines(&history), [("c.rs".into(), FIRST_LINE)]);
    assert_eq!(history.current().unwrap().path, "c.rs");
    history.record(at(&project, "c.rs", FIRST_LINE), Cause::Settle, now);
    assert_eq!(history.entries().count(), 1);
}

#[test]
fn 사라진_앞으로_대상을_건너뛰면_그_항목을_빼고_다음_앞으로_항목으로_간다() {
    let project = ProjectId::new();
    let now = Instant::now();
    let mut history = History::default();
    for path in ["a.rs", "b.rs", "c.rs"] {
        history.record(at(&project, path, FIRST_LINE), Cause::Settle, now);
    }
    for _ in 0..2 {
        let back = history.go(Direction::Back, now).unwrap();
        land(&mut history, back, now);
    }
    let missing = history.go(Direction::Forward, now).unwrap();
    assert_eq!(missing.path, "b.rs");
    let next = history.skip(&missing, now).unwrap();
    assert_eq!(next.path, "c.rs");
    assert_eq!(
        lines(&history),
        [("a.rs".into(), FIRST_LINE), ("c.rs".into(), FIRST_LINE)]
    );
    assert_eq!(history.skip(&next, now), None);
    assert_eq!(history.current().unwrap().path, "a.rs");
}

#[test]
fn 다른_대상에_대한_늦은_건너뛰기와_취소는_이력을_바꾸지_않고_취소는_떠난_자리로_돌린다() {
    let project = ProjectId::new();
    let now = Instant::now();
    let mut history = History::default();
    for path in ["a.rs", "b.rs"] {
        history.record(at(&project, path, FIRST_LINE), Cause::Settle, now);
    }
    let stale = at(&project, "z.rs", FIRST_LINE);
    assert_eq!(history.skip(&stale, now), None);
    history.cancel(&stale);
    assert_eq!(history.entries().count(), 2);
    let back = history.go(Direction::Back, now).unwrap();
    history.cancel(&back);
    assert!(!history.is_moving_to(&back));
    assert_eq!(history.current().unwrap().path, "b.rs");
    history.record(at(&project, "b.rs", FIRST_LINE), Cause::Settle, now);
    assert_eq!(history.entries().count(), 2);
}

#[test]
fn 이력이_비었으면_뒤로와_앞으로는_아무것도_하지_않는다() {
    let now = Instant::now();
    let mut history = History::default();
    assert_eq!(history.go(Direction::Back, now), None);
    assert_eq!(history.go(Direction::Forward, now), None);
    assert_eq!(history.current(), None);
    let project = ProjectId::new();
    history.record(at(&project, "a.rs", FIRST_LINE), Cause::Settle, now);
    assert_eq!(history.go(Direction::Back, now), None);
    assert_eq!(history.go(Direction::Forward, now), None);
    assert_eq!(history.entries().count(), 1);
}

#[test]
fn 이동_중의_다른_위치는_기록하지_않고_정해진_시간이_지나면_다시_기록한다() {
    let project = ProjectId::new();
    let now = Instant::now();
    let mut history = History::default();
    for path in ["a.rs", "b.rs"] {
        history.record(at(&project, path, FIRST_LINE), Cause::Settle, now);
    }
    let back = history.go(Direction::Back, now).unwrap();
    history.record(at(&project, "b.rs", DEFINITION_LINE), Cause::User, now);
    history.record(at(&project, "a.rs", SOURCE_LINE), Cause::Settle, now);
    assert!(history.is_moving_to(&back));
    assert_eq!(history.entries().count(), 2);
    let later = now + MOVE_TTL;
    history.record(at(&project, "c.rs", FIRST_LINE), Cause::Settle, later);
    assert!(!history.is_moving_to(&back));
    assert_eq!(
        lines(&history),
        [("a.rs".into(), FIRST_LINE), ("c.rs".into(), FIRST_LINE)]
    );
}

#[test]
fn 창마다_이력이_따로이고_창을_잊으면_그_이력도_사라진다() {
    let project = ProjectId::new();
    let now = Instant::now();
    let main = ViewportId::ROOT;
    let auxiliary = ViewportId::from_hash_of("navigation-history-auxiliary");
    let mut windows = Windows::default();
    let ids = documents(&mut store(), 3);
    let sample = |path: &str, document: DocumentId| Sample {
        location: at(&project, path, FIRST_LINE),
        document,
        revision: 0,
        is_jump: false,
        is_user: false,
    };
    windows.observe(main, sample("a.rs", ids[0]), now);
    windows.observe(main, sample("b.rs", ids[1]), now);
    windows.observe(auxiliary, sample("c.rs", ids[2]), now);
    assert_eq!(windows.history(main).entries().count(), 2);
    assert_eq!(
        lines(windows.history(auxiliary)),
        [("c.rs".into(), FIRST_LINE)]
    );
    assert_eq!(windows.history(auxiliary).go(Direction::Back, now), None);
    windows.forget(auxiliary);
    assert!(windows.get(auxiliary).is_none());
    assert_eq!(windows.history(main).entries().count(), 2);
}

#[test]
fn 표시된_정의_이동만_이동으로_세고_한_번_세면_지운다() {
    let mut jumps = TabMarks::default();
    let tab = TabId::new();
    let other = TabId::new();
    jumps.note(&tab);
    assert!(!jumps.take(&other));
    assert!(jumps.take(&tab));
    assert!(!jumps.take(&tab));
}
