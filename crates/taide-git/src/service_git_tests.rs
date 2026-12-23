use std::process::{Command, Output};

use taide_infra::trash::DirectoryTrash;

use super::*;

const FILE: &str = "한글 폴더/파일 (1).txt";
const SEED: u64 = 0x5eed_2026_1223;
const GENERATED_FILES: usize = 300;
const MAX_CHANGED_BLOCKS: usize = 3;
const MAX_BLOCK_LINES: usize = 4;
const MIN_KEPT_LINES: usize = 3;
const VALUE_RANGE: usize = 1000;
const EXECUTABLE: u32 = 0o755;
const MERGED_LINES: u32 = 12;

struct Fixture {
    dir: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("taide-git-cli-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("repo")).unwrap();
        let fixture = Self {
            dir: dir.canonicalize().unwrap(),
        };
        fixture.git(&["init", "-q", "-b", "main"]);
        fixture.configure(&fixture.path());
        fixture
    }

    fn configure(&self, repo: &Path) {
        for (key, value) in [
            ("user.name", "Tester"),
            ("user.email", "tester@example.test"),
            ("commit.gpgSign", "false"),
            ("core.autocrlf", "false"),
            ("core.hooksPath", ".git/hooks"),
            ("core.quotePath", "false"),
            ("pull.rebase", "false"),
        ] {
            assert!(self.run(repo, &["config", key, value]).status.success());
        }
    }

    fn path(&self) -> PathBuf {
        self.dir.join("repo")
    }

    fn sibling(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn trash(&self) -> DirectoryTrash {
        DirectoryTrash::new(self.dir.join("trash"))
    }

    fn run(&self, repo: &Path, args: &[&str]) -> Output {
        Command::new("git")
            .current_dir(repo)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_TERMINAL_PROMPT", "0")
            .args(args)
            .output()
            .unwrap()
    }

    fn git_in(&self, repo: &Path, args: &[&str]) -> String {
        let output = self.run(repo, args);
        assert!(
            output.status.success(),
            "git {args:?}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    fn git(&self, args: &[&str]) -> String {
        self.git_in(&self.path(), args)
    }

    fn write(&self, relative: &str, content: &str) {
        let full = self.path().join(relative);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(full, content).unwrap();
    }

    fn read(&self, relative: &str) -> String {
        std::fs::read_to_string(self.path().join(relative)).unwrap()
    }

    fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", message]);
    }

    fn committed(relative: &str, base: &str, edited: &str) -> Self {
        let fixture = Self::new();
        fixture.write(relative, base);
        fixture.commit("init");
        fixture.write(relative, edited);
        fixture
    }

    fn indexed(&self, relative: &str) -> String {
        self.git(&["show", &format!(":{relative}")])
    }

    fn rows(&self) -> Vec<StatusRow> {
        status(&self.path()).unwrap().rows
    }

    fn branch(&self) -> String {
        self.git(&["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn localized(error: AppError) -> (String, String) {
    let AppError::Localized(localized) = error else {
        panic!("로케일 키를 가진 오류여야 한다: {error}")
    };
    (localized.key.to_string(), localized.args.get("detail").cloned().unwrap_or_default())
}

#[test]
fn 이어서_고친_세_줄은_어느_줄을_스테이지해도_그_줄만_인덱스에서_바뀐다() {
    let base = ["a=1", "b=2", "c=3", "d=4", "e=5"];
    let edited = ["a=1", "b=20", "c=30", "d=40", "e=5"];
    for (from, to) in [(2, 2), (3, 3), (4, 4), (2, 3), (3, 4), (2, 4)] {
        for terminator in ["\n", "\r\n"] {
            let joined = |lines: [&str; 5]| lines.map(|line| format!("{line}{terminator}")).concat();
            let fixture = Fixture::committed(FILE, &joined(base), &joined(edited));

            stage_lines(&fixture.path(), FILE, from, to).unwrap();

            let mut expected = base;
            expected[from as usize - 1..to as usize].copy_from_slice(&edited[from as usize - 1..to as usize]);
            assert_eq!(fixture.indexed(FILE), joined(expected), "stage {from}-{to}");
            assert_eq!(fixture.read(FILE), joined(edited), "작업 파일은 그대로여야 한다");

            fixture.git(&["add", "-A"]);
            unstage_lines(&fixture.path(), FILE, from, to).unwrap();

            let mut expected = edited;
            expected[from as usize - 1..to as usize].copy_from_slice(&base[from as usize - 1..to as usize]);
            assert_eq!(fixture.indexed(FILE), joined(expected), "unstage {from}-{to}");
        }
    }
}

#[test]
fn 고른_줄만_스테이지하고_해제한_결과가_변경_모양마다_맞다() {
    for (base, edited, line, staged, unstaged) in [
        ("가\n나\n", "앞\n가\n나\n", 1, "앞\n가\n나\n", "가\n나\n"),
        ("가\n나\n", "가\n1\n2\n3\n나\n", 3, "가\n2\n나\n", "가\n1\n3\n나\n"),
        ("가\n나\n", "가\n나\n1\n2", 4, "가\n나\n2", "가\n나\n1\n"),
        ("가\n나", "가\n나\n다", 3, "가\n나\n다", "가\n나\n"),
        ("가\n나\n다\n", "나\n다\n", 1, "나\n다\n", "가\n나\n다\n"),
        ("가\n나\n다\n", "가\n다\n", 1, "가\n다\n", "가\n나\n다\n"),
        ("가\n나\n다\n", "가\n나\n", 2, "가\n나\n", "가\n나\n다\n"),
        ("가\n나\n다", "가\n", 1, "가\n", "가\n나\n다"),
        ("가\n", "", 1, "", "가\n"),
        ("가\n나", "가\n나 고침", 2, "가\n나 고침", "가\n나"),
        ("가\n나", "가\n나\n", 2, "가\n나\n", "가\n나"),
        (
            "foo(1)\nbar(2)\n",
            "새 줄\nfoo(10)\nbar(20)\n",
            1,
            "새 줄\nfoo(1)\nbar(2)\n",
            "foo(10)\nbar(20)\n",
        ),
        (
            "foo(1)\nbar(2)\n",
            "새 줄\nfoo(10)\nbar(20)\n",
            3,
            "foo(1)\nbar(20)\n",
            "새 줄\nfoo(10)\nbar(2)\n",
        ),
        (
            "foo(1)\n지울 줄\nbar(2)\n",
            "foo(10)\nbar(20)\n",
            1,
            "foo(10)\nbar(2)\n",
            "foo(1)\n지울 줄\nbar(20)\n",
        ),
        (
            "foo(1)\n지울 줄\nbar(2)\n",
            "foo(10)\nbar(20)\n",
            2,
            "foo(1)\n지울 줄\nbar(20)\n",
            "foo(10)\nbar(2)\n",
        ),
    ] {
        let fixture = Fixture::committed(FILE, base, edited);
        stage_lines(&fixture.path(), FILE, line, line).unwrap();
        assert_eq!(fixture.indexed(FILE), staged, "stage {base:?} -> {edited:?} @{line}");

        fixture.git(&["add", "-A"]);
        unstage_lines(&fixture.path(), FILE, line, line).unwrap();
        assert_eq!(fixture.indexed(FILE), unstaged, "unstage {base:?} -> {edited:?} @{line}");
    }
}

#[test]
fn 파일_끝에_줄바꿈이_없는_묶음도_통째로_스테이지하고_해제한다() {
    let fixture = Fixture::committed(FILE, "가\n나", "가\n나 고침\n다");
    let hunk = gutter(&fixture.path(), FILE).unwrap()[0].clone();

    stage_hunk(&fixture.path(), FILE, hunk.start, hunk.end).unwrap();
    assert_eq!(fixture.indexed(FILE), "가\n나 고침\n다");
    assert_eq!(fixture.git(&["status", "--porcelain"]).chars().next(), Some('M'));

    unstage_hunk(&fixture.path(), FILE, hunk.start, hunk.end).unwrap();
    assert_eq!(fixture.git(&["diff", "--cached"]), "");
}

struct Random(u64);

impl Random {
    fn below(&mut self, bound: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % bound as u64) as usize
    }

    fn is_heads(&mut self) -> bool {
        self.below(2) == 0
    }
}

#[derive(Clone)]
struct Edit {
    old: Option<String>,
    new: Option<String>,
}

fn generated_edits(random: &mut Random, terminator: &str) -> Vec<Edit> {
    let mut edits = Vec::new();
    let mut line = 0;
    let mut original = |random: &mut Random| {
        line += 1;
        format!("줄 {line} 값 {}", random.below(VALUE_RANGE))
    };
    let keep = |edits: &mut Vec<Edit>, random: &mut Random, count: usize, original: &mut dyn FnMut(&mut Random) -> String| {
        for _ in 0..count {
            let text = original(random);
            edits.push(Edit {
                old: Some(text.clone()),
                new: Some(text),
            });
        }
    };
    for block in 0..1 + random.below(MAX_CHANGED_BLOCKS) {
        let kept = if block == 0 && random.is_heads() {
            0
        } else {
            MIN_KEPT_LINES + random.below(2)
        };
        keep(&mut edits, random, kept, &mut original);
        let is_adding = random.is_heads();
        let mut modified = random.below(MAX_BLOCK_LINES);
        let mut extra = random.below(MAX_BLOCK_LINES).max(usize::from(modified == 0));
        while modified + extra > 0 {
            if random.below(modified + extra) < modified {
                modified -= 1;
                let text = original(random);
                edits.push(Edit {
                    new: Some(format!("{text} 고침 {}", random.below(VALUE_RANGE))),
                    old: Some(text),
                });
                continue;
            }
            extra -= 1;
            edits.push(if is_adding {
                Edit {
                    old: None,
                    new: Some(format!("추가 {}", random.below(VALUE_RANGE))),
                }
            } else {
                Edit {
                    old: Some(original(random)),
                    new: None,
                }
            });
        }
    }
    let kept = if random.is_heads() { 0 } else { MIN_KEPT_LINES };
    keep(&mut edits, random, kept, &mut original);
    terminate(edits.iter_mut().filter_map(|edit| edit.old.as_mut()), terminator, random.is_heads());
    terminate(edits.iter_mut().filter_map(|edit| edit.new.as_mut()), terminator, random.is_heads());
    edits
}

fn terminate<'a>(lines: impl Iterator<Item = &'a mut String>, terminator: &str, is_last_terminated: bool) {
    let mut lines: Vec<_> = lines.collect();
    let last = lines.len().saturating_sub(1);
    for (index, line) in lines.iter_mut().enumerate() {
        if index < last || is_last_terminated {
            line.push_str(terminator);
        }
    }
}

fn joined(lines: Vec<&String>, terminator: &str) -> String {
    let last = lines.len().saturating_sub(1);
    lines
        .into_iter()
        .enumerate()
        .map(|(index, line)| match line.ends_with('\n') || index == last {
            true => line.clone(),
            false => format!("{line}{terminator}"),
        })
        .collect()
}

struct Selection {
    edits: std::ops::Range<usize>,
    anchors: Vec<u32>,
    lines: RangeInclusive<u32>,
}

fn selection(random: &mut Random, edits: &[Edit]) -> Option<Selection> {
    let is_changed = |edit: &Edit| edit.old != edit.new;
    let mut blocks: Vec<std::ops::Range<usize>> = Vec::new();
    for index in (0..edits.len()).filter(|index| is_changed(&edits[*index])) {
        match blocks.last_mut().filter(|block| block.end == index) {
            Some(block) => block.end = index + 1,
            None => blocks.push(index..index + 1),
        }
    }
    if blocks.is_empty() {
        return None;
    }
    let block = blocks.swap_remove(random.below(blocks.len()));
    let before = edits[..block.start].iter().filter(|edit| edit.new.is_some()).count() as u32;
    let added = edits[block.clone()].iter().filter(|edit| edit.new.is_some()).count() as u32;
    let first = if added == 0 { before.max(1) } else { before + 1 };
    let mut line = before;
    let anchors = edits[block.clone()]
        .iter()
        .map(|edit| {
            line += u32::from(edit.new.is_some());
            line.max(first)
        })
        .collect();
    let start = first + random.below(added.max(1) as usize) as u32;
    let end = start + random.below((first + added.max(1) - start) as usize) as u32;
    Some(Selection {
        edits: block,
        anchors,
        lines: start..=end,
    })
}

fn applied(edits: &[Edit], selection: &Selection, is_selected_new: bool, terminator: &str) -> String {
    let lines = edits
        .iter()
        .enumerate()
        .filter_map(|(index, edit)| {
            let is_selected =
                selection.edits.contains(&index) && selection.lines.contains(&selection.anchors[index - selection.edits.start]);
            if is_selected == is_selected_new {
                edit.new.as_ref()
            } else {
                edit.old.as_ref()
            }
        })
        .collect();
    joined(lines, terminator)
}

#[test]
fn 무작위_변경에서_고른_줄만_인덱스에_들어가고_고른_줄만_인덱스에서_빠진다() {
    let mut random = Random(SEED);
    let fixture = Fixture::new();
    let cases: Vec<_> = (0..GENERATED_FILES)
        .filter_map(|_| {
            let terminator = if random.is_heads() { "\n" } else { "\r\n" };
            let edits = generated_edits(&mut random, terminator);
            let selection = selection(&mut random, &edits)?;
            Some((edits, selection, terminator))
        })
        .collect();
    let side =
        |edits: &[Edit], pick: fn(&Edit) -> &Option<String>| edits.iter().filter_map(|edit| pick(edit).as_deref()).collect::<String>();
    for (index, (edits, _, _)) in cases.iter().enumerate() {
        fixture.write(&format!("스테이지/{index}.txt"), &side(edits, |edit| &edit.old));
        fixture.write(&format!("해제/{index}.txt"), &side(edits, |edit| &edit.old));
    }
    fixture.commit("init");
    for (index, (edits, _, _)) in cases.iter().enumerate() {
        fixture.write(&format!("스테이지/{index}.txt"), &side(edits, |edit| &edit.new));
        fixture.write(&format!("해제/{index}.txt"), &side(edits, |edit| &edit.new));
    }
    fixture.git(&["add", "해제"]);

    let mut mismatches = Vec::new();
    for (index, (edits, selection, terminator)) in cases.iter().enumerate() {
        let (start, end) = (*selection.lines.start(), *selection.lines.end());
        for (path, result, expected) in [
            (
                format!("스테이지/{index}.txt"),
                stage_lines(&fixture.path(), &format!("스테이지/{index}.txt"), start, end),
                applied(edits, selection, true, terminator),
            ),
            (
                format!("해제/{index}.txt"),
                unstage_lines(&fixture.path(), &format!("해제/{index}.txt"), start, end),
                applied(edits, selection, false, terminator),
            ),
        ] {
            let actual = result.map(|()| fixture.indexed(&path)).map_err(|error| error.to_string());
            if actual.as_ref() != Ok(&expected) {
                mismatches.push(format!(
                    "{path} @{start}-{end}\n  old {:?}\n  new {:?}\n  expected {expected:?}\n  actual {actual:?}",
                    side(edits, |edit| &edit.old),
                    side(edits, |edit| &edit.new),
                ));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "{} / {}\n{}",
        mismatches.len(),
        cases.len() * 2,
        mismatches[..mismatches.len().min(MAX_BLOCK_LINES)].join("\n")
    );
    assert!(cases.len() > GENERATED_FILES / 2);
}

#[test]
fn 자동_줄바꿈_변환을_켠_저장소에서도_고른_줄만_lf로_인덱스에_들어간다() {
    let fixture = Fixture::committed(FILE, "a\nb\nc\nd\n", "a\nb\nc\nd\n");
    fixture.git(&["config", "core.autocrlf", "true"]);
    fixture.write(FILE, "a\r\nB\r\nC\r\nd\r\n");

    stage_lines(&fixture.path(), FILE, 3, 3).unwrap();

    assert_eq!(fixture.indexed(FILE), "a\nb\nC\nd\n");
}

#[cfg(unix)]
#[test]
fn 새_파일은_고른_줄과_실행_권한만_인덱스에_들어가고_모두_해제하면_다시_미추적이다() {
    use std::os::unix::fs::PermissionsExt;

    let fixture = Fixture::committed("a.txt", "a\n", "a\n");
    for path in ["새 폴더/안쪽/[slug].sh", "s.sh"] {
        fixture.write(path, "하나\n둘\n셋");
        let full = fixture.path().join(path);
        std::fs::set_permissions(full, std::fs::Permissions::from_mode(EXECUTABLE)).unwrap();

        stage_lines(&fixture.path(), path, 2, 2).unwrap();
        assert_eq!(fixture.indexed(path), "둘\n");
        assert!(fixture
            .git(&["ls-files", "--stage", "--", &format!(":(literal){path}")])
            .starts_with("100755"));

        unstage_lines(&fixture.path(), path, 1, 1).unwrap();
        assert_eq!(fixture.git(&["ls-files", "--", &format!(":(literal){path}")]), "");
    }
}

fn row_of<'a>(rows: &'a [StatusRow], path: &str) -> Vec<&'a StatusRow> {
    rows.iter().filter(|row| row.path == path).collect()
}

const NUMBERED: &str = "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n";
const NUMBERED_EDITED: &str = "1\n2\n3\n넷\n5\n6\n7\n8\n9\n10\n";

fn renamed(is_staged: bool) -> Fixture {
    let fixture = Fixture::committed("src/옛 이름.txt", NUMBERED, NUMBERED);
    fixture.write("keep.txt", "keep\n");
    fixture.commit("keep");
    if is_staged {
        fixture.git(&["mv", "src/옛 이름.txt", "src/새 이름.txt"]);
    } else {
        std::fs::rename(fixture.path().join("src/옛 이름.txt"), fixture.path().join("src/새 이름.txt")).unwrap();
    }
    fixture.write("src/새 이름.txt", NUMBERED_EDITED);
    fixture
}

#[test]
fn 스테이지한_개명은_새_경로로_보이고_그_뒤의_수정은_개명이_아닌_행이다() {
    let fixture = renamed(true);
    let rows = fixture.rows();
    let absolute = |path: &str| fixture.path().join(path).to_str().unwrap().to_string();

    let [staged, unstaged] = row_of(&rows, "src/새 이름.txt")[..] else {
        panic!("{rows:?}")
    };
    assert_eq!(rows.len(), 2);
    assert_eq!((staged.staged, staged.unstaged), (Some(GitChangeKind::Renamed), None));
    assert_eq!(staged.abs_path, absolute("src/새 이름.txt"));
    assert_eq!(staged.orig_path.as_deref(), Some("src/옛 이름.txt"));
    assert_eq!(staged.orig_abs_path, Some(absolute("src/옛 이름.txt")));
    assert_eq!((unstaged.staged, unstaged.unstaged), (None, Some(GitChangeKind::Modified)));
    assert_eq!((&unstaged.orig_path, &unstaged.orig_abs_path), (&None, &None));

    let side = |row: &StatusRow, mode| diff_file(&fixture.path(), &row.abs_path, mode, row.orig_abs_path.as_deref(), &[]).unwrap();
    let index = side(staged, DiffMode::IndexVsHead);
    assert_eq!((index.original.as_str(), index.modified.as_str()), (NUMBERED, NUMBERED));
    let workdir = side(unstaged, DiffMode::WorkdirVsIndex);
    assert_eq!((workdir.original.as_str(), workdir.modified.as_str()), (NUMBERED, NUMBERED_EDITED));

    discard(&fixture.path(), std::slice::from_ref(&unstaged.path), &fixture.trash()).unwrap();
    assert_eq!(fixture.read("src/새 이름.txt"), NUMBERED);
    assert_eq!(
        fixture.git(&["status", "--porcelain"]),
        "R  \"src/옛 이름.txt\" -> \"src/새 이름.txt\"\n"
    );
}

#[test]
fn 스테이지하지_않은_개명은_새_경로로_보이고_스테이지와_해제가_두_경로를_함께_옮긴다() {
    let fixture = renamed(false);
    let rows = fixture.rows();
    let [row] = &rows[..] else { panic!("{rows:?}") };
    assert_eq!(row.path, "src/새 이름.txt");
    assert_eq!(row.orig_path.as_deref(), Some("src/옛 이름.txt"));
    assert_eq!((row.staged, row.unstaged), (None, Some(GitChangeKind::Renamed)));
    let sides = diff_file(
        &fixture.path(),
        &row.abs_path,
        DiffMode::WorkdirVsIndex,
        row.orig_abs_path.as_deref(),
        &[],
    )
    .unwrap();
    assert_eq!((sides.original.as_str(), sides.modified.as_str()), (NUMBERED, NUMBERED_EDITED));

    stage(&fixture.path(), std::slice::from_ref(&row.path)).unwrap();
    assert_eq!(
        fixture.git(&["status", "--porcelain"]),
        "R  \"src/옛 이름.txt\" -> \"src/새 이름.txt\"\n"
    );

    unstage(&fixture.path(), std::slice::from_ref(&row.path)).unwrap();
    assert_eq!(fixture.git(&["diff", "--cached", "--name-status"]), "");
    assert_eq!(fixture.rows(), rows);
}

#[test]
fn 스테이지하지_않은_개명을_버리면_옛_파일이_돌아오고_새_파일은_휴지통으로_간다() {
    let fixture = renamed(false);

    discard(&fixture.path(), &["src/새 이름.txt".to_string()], &fixture.trash()).unwrap();

    assert_eq!(fixture.git(&["status", "--porcelain"]), "");
    assert_eq!(fixture.read("src/옛 이름.txt"), NUMBERED);
    assert!(!fixture.path().join("src/새 이름.txt").exists());
    let trashed: Vec<_> = std::fs::read_dir(fixture.dir.join("trash")).unwrap().flatten().collect();
    assert_eq!(trashed.len(), 1);
    assert_eq!(
        std::fs::read_to_string(trashed[0].path().join("새 이름.txt")).unwrap(),
        NUMBERED_EDITED
    );
}

#[test]
fn 두_번_이어진_개명은_단계마다_자기_옛_경로를_갖는다() {
    let fixture = renamed(true);
    fixture.git(&["add", "-A"]);
    std::fs::rename(fixture.path().join("src/새 이름.txt"), fixture.path().join("src/마지막.txt")).unwrap();

    let rows = fixture.rows();
    let summary: Vec<_> = rows
        .iter()
        .map(|row| (row.path.as_str(), row.orig_path.as_deref(), row.staged, row.unstaged))
        .collect();
    assert_eq!(
        summary,
        [
            ("src/새 이름.txt", Some("src/옛 이름.txt"), Some(GitChangeKind::Renamed), None),
            ("src/마지막.txt", Some("src/새 이름.txt"), None, Some(GitChangeKind::Renamed)),
        ]
    );
}

#[test]
fn 개명한_파일의_변경_표시와_줄_스테이지는_옛_파일과_견준다() {
    for is_staged in [false, true] {
        let fixture = renamed(is_staged);
        fixture.write("src/새 이름.txt", "1\n둘\n셋\n4\n5\n6\n7\n8\n9\n10\n");

        let hunks: Vec<_> = gutter(&fixture.path(), "src/새 이름.txt")
            .unwrap()
            .into_iter()
            .map(|hunk| (hunk.kind, hunk.start, hunk.end))
            .collect();
        assert_eq!(hunks, [(HunkKind::Modified, 2, 3)], "staged {is_staged}");

        stage_lines(&fixture.path(), "src/새 이름.txt", 3, 3).unwrap();
        assert_eq!(fixture.indexed("src/새 이름.txt"), "1\n2\n셋\n4\n5\n6\n7\n8\n9\n10\n");
        assert_eq!(fixture.git(&["ls-files", "src"]), "src/새 이름.txt\n");

        unstage_lines(&fixture.path(), "src/새 이름.txt", 3, 3).unwrap();
        assert_eq!(fixture.indexed("src/새 이름.txt"), NUMBERED);

        discard_hunk(&fixture.path(), "src/새 이름.txt", 2, 3).unwrap();
        assert_eq!(fixture.read("src/새 이름.txt"), NUMBERED);
    }
}

fn blamed_by_git(fixture: &Fixture, path: &str) -> Vec<(u32, String)> {
    fixture
        .git(&["blame", "--first-parent", "--line-porcelain", "--", path])
        .lines()
        .filter_map(|line| {
            let mut words = line.split(' ');
            let commit = words
                .next()
                .filter(|word| word.len() == 40 && word.bytes().all(|byte| byte.is_ascii_hexdigit()))?;
            Some((words.nth(1)?.parse().ok()?, commit.to_string()))
        })
        .collect()
}

fn blamed_by_app(fixture: &Fixture, path: &str, from: u32, to: u32) -> Vec<(u32, String)> {
    blame_range(&fixture.path(), path, from, to)
        .unwrap()
        .into_iter()
        .map(|line| {
            assert_eq!(line.is_uncommitted, line.commit_id.bytes().all(|byte| byte == b'0'));
            assert_eq!(line.summary.is_empty(), line.is_uncommitted);
            (line.line, line.commit_id)
        })
        .collect()
}

#[test]
fn 저장했지만_커밋하지_않은_파일의_blame은_git_blame과_줄마다_같다() {
    let numbered = |range: RangeInclusive<u32>| range.map(|line| format!("줄 {line}\n")).collect::<String>();
    let second = numbered(1..=10).replace("줄 5\n", "두 번째 커밋\n");
    for (name, saved) in [
        ("위에 더함", format!("새 1\n새 2\n새 3\n{second}")),
        ("가운데 고침", second.replace("줄 3\n", "고침\n")),
        ("가운데 지움", second.replace("줄 2\n줄 3\n", "")),
        ("첫 줄 지움", second.replace("줄 1\n", "")),
        ("끝에 더함", format!("{second}끝")),
        (
            "여러 곳",
            format!("새\n{}끝\n", second.replace("줄 4\n", "").replace("줄 8\n", "여덟\n아홉 앞\n")),
        ),
        ("그대로", second.clone()),
    ] {
        let fixture = Fixture::committed(FILE, &numbered(1..=10), &second);
        fixture.commit("second");
        fixture.write(FILE, &saved);
        let expected = blamed_by_git(&fixture, FILE);
        let last = saved.lines().count() as u32;

        assert_eq!(blamed_by_app(&fixture, FILE, 1, last), expected, "{name}");
        assert_eq!(blamed_by_app(&fixture, FILE, 1, last + 5), expected, "{name}: 파일보다 긴 범위");
        for line in 1..=last {
            assert_eq!(
                blamed_by_app(&fixture, FILE, line, line),
                expected[line as usize - 1..line as usize],
                "{name}: {line}번째 줄"
            );
        }

        fixture.git(&["add", "-A"]);
        assert_eq!(blamed_by_app(&fixture, FILE, 1, last), expected, "{name}: 스테이지한 뒤");
    }
}

#[test]
fn 개명한_파일과_아직_커밋하지_않은_새_파일의_blame도_git_blame과_같다() {
    let fixture = renamed(true);
    fixture.write("새 파일.txt", "하나\n둘\n");
    fixture.git(&["add", "-A"]);

    for path in ["src/새 이름.txt", "새 파일.txt"] {
        let expected = blamed_by_git(&fixture, path);
        assert_eq!(blamed_by_app(&fixture, path, 1, expected.len() as u32), expected, "{path}");
    }
    fixture.write("추적 안 함.txt", "하나\n");
    assert!(blame_range(&fixture.path(), "추적 안 함.txt", 1, 1).is_err());
}

#[test]
fn 자동_줄바꿈_변환을_켠_저장소의_blame은_고치지_않은_줄을_커밋한_줄로_답한다() {
    let fixture = Fixture::committed(FILE, "a\nb\nc\n", "a\nb\nc\n");
    fixture.git(&["config", "core.autocrlf", "true"]);
    fixture.write(FILE, "새\r\na\r\nb\r\nc\r\n");

    let uncommitted: Vec<_> = blame_range(&fixture.path(), FILE, 1, 4)
        .unwrap()
        .into_iter()
        .map(|line| line.is_uncommitted)
        .collect();

    assert_eq!(uncommitted, [true, false, false, false]);
}

fn numbered_with(ours: &str, line: u32) -> String {
    (1..=MERGED_LINES)
        .map(|number| {
            if number == line {
                format!("{ours}\n")
            } else {
                format!("줄 {number}\n")
            }
        })
        .collect()
}

fn conflicted(config: &[(&str, &str)], [base, ours, theirs]: [Option<&str>; 3]) -> Fixture {
    let fixture = Fixture::committed("keep.txt", "keep\n", "keep\n");
    for (key, value) in config {
        fixture.git(&["config", key, value]);
    }
    let save = |content: Option<&str>, message: &str| {
        let full = fixture.path().join(FILE);
        match content {
            Some(content) => fixture.write(FILE, content),
            None if full.exists() => std::fs::remove_file(full).unwrap(),
            None => {}
        }
        fixture.git(&["add", "-A"]);
        fixture.git(&["commit", "-q", "--allow-empty", "-m", message]);
    };
    save(base, "base");
    fixture.git(&["checkout", "-q", "-b", "feature"]);
    save(theirs, "theirs");
    fixture.git(&["checkout", "-q", "main"]);
    save(ours, "ours");
    assert!(!fixture
        .run(&fixture.path(), &["merge", "-q", "--no-edit", "feature"])
        .status
        .success());
    assert!(row_of(&fixture.rows(), FILE).iter().all(|row| row.is_conflicted));
    fixture
}

#[test]
fn 충돌이_풀리지_않은_파일의_blame도_git_blame과_줄마다_같고_표시_줄과_상대_줄은_미커밋이다() {
    let base = numbered_with("줄 6", 6);
    let ours = format!("우리 위\n{}", numbered_with("우리 6", 6));
    let theirs = format!("{}상대 끝\n", numbered_with("상대 6", 6));
    for (name, config) in [
        ("기본", &[][..]),
        ("diff3", &[("merge.conflictStyle", "diff3")][..]),
        ("자동 줄바꿈 변환", &[("core.autocrlf", "true")][..]),
    ] {
        let fixture = conflicted(config, [Some(&base), Some(&ours), Some(&theirs)]);
        let merged = fixture.read(FILE);
        let head = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
        let expected = blamed_by_git(&fixture, FILE);
        let last = merged.lines().count() as u32;

        assert_eq!(blamed_by_app(&fixture, FILE, 1, last), expected, "{name}");
        for line in 1..=last {
            let index = line as usize - 1;
            assert_eq!(
                blamed_by_app(&fixture, FILE, line, line),
                expected[index..=index],
                "{name}: {line}번째 줄"
            );
        }
        for (index, text) in merged.lines().enumerate() {
            let is_outside_commit = ["<<<<<<<", "|||||||", "=======", ">>>>>>>", "상대"]
                .iter()
                .any(|prefix| text.starts_with(prefix));
            if is_outside_commit {
                assert!(expected[index].1.bytes().all(|byte| byte == b'0'), "{name}: {text}");
            }
            assert_eq!(expected[index].1 == head, text.starts_with("우리"), "{name}: {text}");
        }

        fixture.write(FILE, &format!("새 줄\n{}", merged.replace("줄 9", "아홉")));
        let expected = blamed_by_git(&fixture, FILE);
        assert_eq!(blamed_by_app(&fixture, FILE, 1, last + 1), expected, "{name}: 충돌 중에 고침");

        fixture.git(&["add", "-A"]);
        assert_eq!(blamed_by_app(&fixture, FILE, 1, last + 1), expected, "{name}: 스테이지한 뒤");
    }
}

#[test]
fn 한쪽이_지웠거나_양쪽이_새로_만든_충돌_파일의_blame도_git_blame과_같다() {
    let base = numbered_with("줄 6", 6);
    let ours = numbered_with("우리 6", 6);
    let theirs = numbered_with("상대 6", 6);
    for (name, sides) in [
        ("우리가 지움", [Some(base.as_str()), None, Some(theirs.as_str())]),
        ("상대가 지움", [Some(base.as_str()), Some(ours.as_str()), None]),
        ("양쪽이 만듦", [None, Some(ours.as_str()), Some(theirs.as_str())]),
    ] {
        let fixture = conflicted(&[], sides);
        let expected = blamed_by_git(&fixture, FILE);
        let last = fixture.read(FILE).lines().count() as u32;

        assert_eq!(expected.len() as u32, last, "{name}");
        assert_eq!(blamed_by_app(&fixture, FILE, 1, last + 5), expected, "{name}");
    }
}

#[test]
fn 상대가_이름을_바꾼_충돌_파일의_blame도_git_blame과_같다() {
    let renamed = "새 폴더/바꾼 이름.txt";
    let fixture = Fixture::committed(FILE, &numbered_with("줄 6", 6), &numbered_with("상대 6", 6));
    fixture.git(&["checkout", "-q", "-b", "feature"]);
    std::fs::create_dir_all(fixture.path().join("새 폴더")).unwrap();
    fixture.git(&["mv", FILE, renamed]);
    fixture.commit("theirs");
    fixture.git(&["checkout", "-q", "main"]);
    fixture.write(FILE, &format!("우리 위\n{}", numbered_with("우리 6", 6)));
    fixture.commit("ours");
    let merged = fixture.run(&fixture.path(), &["merge", "-q", "--no-edit", "feature"]);
    assert!(!merged.status.success());

    let expected = blamed_by_git(&fixture, renamed);
    let last = fixture.read(renamed).lines().count() as u32;

    assert_eq!(expected.len() as u32, last);
    assert_eq!(blamed_by_app(&fixture, renamed, 1, last), expected);
}

#[test]
fn 다른_파일을_버려도_풀던_충돌_파일은_그대로다() {
    let base = numbered_with("줄 6", 6);
    let ours = numbered_with("우리 6", 6);
    let theirs = numbered_with("상대 6", 6);
    for picked in ["keep.txt", "#뿌리.txt", "!뿌리.txt", "[k]eep.txt"] {
        let fixture = conflicted(&[], [Some(&base), Some(&ours), Some(&theirs)]);
        fixture.write(picked, "처음\n");
        fixture.git(&["add", "--", &format!(":(literal){picked}")]);
        fixture.write(picked, "고침\n");
        fixture.write(FILE, "풀던 중\n");

        discard(&fixture.path(), &[picked.to_string()], &fixture.trash()).unwrap();

        assert_eq!(fixture.read(picked), "처음\n", "{picked}");
        assert_eq!(fixture.read(FILE), "풀던 중\n", "{picked}");
    }
}

#[test]
fn 이름에_글롭_기호가_든_파일과_폴더는_그_이름만_스테이지하고_해제하고_버린다() {
    let names = ["[id].tsx", "*.tsx", "?.tsx", "!i.tsx", "i.tsx", "d.tsx"].map(|name| format!("app/{name}"));
    for picked in names.iter().chain(&["!뿌리.tsx", "#뿌리.tsx"].map(str::to_string)) {
        let all: Vec<&String> = names
            .iter()
            .chain([picked].into_iter().filter(|name| !names.contains(name)))
            .collect();
        let fixture = Fixture::new();
        for name in &all {
            fixture.write(name, "처음\n");
        }
        fixture.commit("init");
        for name in &all {
            fixture.write(name, "고침\n");
        }
        let staged = || fixture.git(&["diff", "--cached", "--name-only"]);
        let paths = [picked.clone()];

        stage(&fixture.path(), &paths).unwrap();
        assert_eq!(staged(), format!("{picked}\n"), "stage {picked}");

        fixture.git(&["add", "-A"]);
        unstage(&fixture.path(), &paths).unwrap();
        assert_eq!(staged().lines().count(), all.len() - 1, "unstage {picked}");
        assert!(!staged().lines().any(|name| name == picked), "unstage {picked}");

        fixture.git(&["reset", "-q"]);
        discard(&fixture.path(), &paths, &fixture.trash()).unwrap();
        for name in &all {
            let expected = if *name == picked { "처음\n" } else { "고침\n" };
            assert_eq!(fixture.read(name), expected, "discard {picked}: {name}");
        }

        fixture.commit("others");
        let summaries: Vec<_> = file_log(&fixture.path(), picked, 0, MAX_BLOCK_LINES)
            .unwrap()
            .into_iter()
            .map(|entry| entry.summary)
            .collect();
        assert_eq!(summaries, ["init"], "file_log {picked}");
    }

    let fixture = Fixture::new();
    fixture.write("app/keep.txt", "keep\n");
    fixture.commit("init");
    for name in ["app/[slug]/안쪽/page.tsx", "app/s/page.tsx"] {
        fixture.write(name, "새 파일\n");
    }
    let rows = fixture.rows();
    let [folder] = row_of(&rows, "app/[slug]/")[..] else {
        panic!("{rows:?}")
    };
    for path in [&folder.path, &folder.abs_path] {
        stage(&fixture.path(), std::slice::from_ref(path)).unwrap();
        assert_eq!(
            fixture.git(&["diff", "--cached", "--name-only"]),
            "app/[slug]/안쪽/page.tsx\n",
            "{path}"
        );
        fixture.git(&["reset", "-q"]);
    }
}

#[test]
fn 변경이_없을_때_커밋이_실패한_이유를_오류에_담는다() {
    let fixture = Fixture::committed("a.txt", "a\n", "a\n");
    let options = CommitOptions {
        amend: false,
        stage_all: false,
    };

    let (key, detail) = localized(commit(&fixture.path(), "chore: 변경 없음", &options).unwrap_err());

    assert_eq!(key, "error.git.commandFailed");
    assert!(detail.contains("nothing to commit"), "{detail}");
}

#[test]
fn 충돌한_pull의_이유는_stdout에서_오고_비밀은_가린다() {
    let secret_name = format!("ghp_{}", "abcdefghijklmnopqrstuvwxyz0123456789");
    let fixture = Fixture::committed(&secret_name, "a\n", "a\n");
    let origin = fixture.sibling("origin.git");
    fixture.git(&["init", "-q", "--bare", "-b", "main", origin.to_str().unwrap()]);
    fixture.git(&["remote", "add", "origin", origin.to_str().unwrap()]);
    fixture.git(&["push", "-q", "-u", "origin", "main"]);
    let other = fixture.sibling("other");
    fixture.git(&["clone", "-q", origin.to_str().unwrap(), other.to_str().unwrap()]);
    fixture.configure(&other);
    std::fs::write(other.join(&secret_name), "other\n").unwrap();
    fixture.git_in(&other, &["commit", "-q", "-am", "other"]);
    fixture.git_in(&other, &["push", "-q"]);
    fixture.write(&secret_name, "mine\n");
    fixture.commit("mine");

    let error = pull(&fixture.path()).unwrap_err();

    assert!(!error.to_string().contains(&secret_name), "{error}");
    let (_, detail) = localized(error);
    assert!(detail.contains("CONFLICT") && !detail.contains(&secret_name), "{detail}");
}

#[test]
fn 다른_worktree가_쓰는_브랜치는_작업_폴더를_바꾸기_전에_거절한다() {
    let fixture = Fixture::committed("a.txt", "a\n", "a\n");
    fixture.git(&["branch", "feature/日本語"]);
    fixture.write("main-only.txt", "main\n");
    fixture.commit("main only");
    let linked = fixture.sibling("linked");
    fixture.git(&["worktree", "add", "-q", linked.to_str().unwrap(), "feature/日本語"]);

    for (repo, current, taken) in [
        (linked.clone(), "feature/日本語", "main"),
        (fixture.path(), "main", "feature/日本語"),
    ] {
        let (_, detail) = localized(branch_checkout(&repo, taken).unwrap_err());
        assert!(detail.contains(taken) && detail.contains("worktree"), "{detail}");
        assert_eq!(fixture.git_in(&repo, &["status", "--porcelain"]), "", "{current}");
        assert_eq!(fixture.git_in(&repo, &["symbolic-ref", "--short", "HEAD"]).trim(), current);

        branch_checkout(&repo, current).unwrap();
    }
}

#[test]
fn bare_저장소에_딸린_worktree는_다른_worktree의_브랜치만_거절하고_지금_브랜치는_그대로_고를_수_있다() {
    let fixture = Fixture::committed("a.txt", "a\n", "a\n");
    let bare = fixture.sibling("bare.git");
    let bare_path = bare.to_str().unwrap();
    fixture.git(&["clone", "-q", "--bare", ".", bare_path]);
    let [first, second] = ["first", "second"].map(|name| fixture.sibling(name));
    fixture.git_in(&bare, &["worktree", "add", "-q", "-b", "side", first.to_str().unwrap()]);

    branch_checkout(&first, "main").unwrap();
    assert_eq!(fixture.git_in(&first, &["symbolic-ref", "--short", "HEAD"]).trim(), "main");

    fixture.git_in(&bare, &["worktree", "add", "-q", second.to_str().unwrap(), "side"]);
    let (_, detail) = localized(branch_checkout(&second, "main").unwrap_err());
    assert!(detail.contains(first.to_str().unwrap()), "{detail}");

    fixture.git_in(&second, &["checkout", "-q", "--ignore-other-worktrees", "main"]);
    branch_checkout(&second, "main").unwrap();
}

#[test]
fn 같은_이름의_태그가_있어도_브랜치로_전환한다() {
    let fixture = Fixture::committed("a.txt", "a\n", "a\n");
    fixture.git(&["tag", "release/1.0"]);
    fixture.write("a.txt", "b\n");
    fixture.commit("second");
    fixture.git(&["branch", "release/1.0"]);
    fixture.write("a.txt", "c\n");
    fixture.commit("third");

    branch_checkout(&fixture.path(), "release/1.0").unwrap();

    assert_eq!(fixture.git(&["symbolic-ref", "HEAD"]).trim(), "refs/heads/release/1.0");
    assert_eq!(fixture.read("a.txt"), "b\n");
    assert!(branch_checkout(&fixture.path(), "없는 브랜치").is_err());
}

#[test]
fn 메시지를_넣은_태그도_자기_커밋의_이름표에_나온다() {
    let fixture = Fixture::committed("a.txt", "a\n", "a\n");
    let head = fixture.git(&["rev-parse", "HEAD"]).trim().to_string();
    let annotated = TagCreateOptions {
        annotated: true,
        message: Some("주석 메시지".to_string()),
    };
    tag_create(&fixture.path(), "v2-annotated", &head, &annotated).unwrap();
    fixture.git(&["tag", "v1-light"]);
    fixture.git(&["tag", "-a", "v3-nested", "-m", "중첩", "v2-annotated"]);

    let expected = ["main", "v1-light", "v2-annotated", "v3-nested"];
    assert_eq!(log(&fixture.path(), 0, 1).unwrap()[0].refs, expected);
    assert_eq!(file_log(&fixture.path(), "a.txt", 0, 1).unwrap()[0].refs, expected);
    assert!(tags(&fixture.path()).unwrap().iter().all(|tag| tag.target == head));
}

#[test]
fn 원격_브랜치_체크아웃이_실패하면_새로_만든_로컬_브랜치만_지운다() {
    let fixture = Fixture::committed("a.txt", "a\n", "a\n");
    let origin = fixture.sibling("origin.git");
    fixture.git(&["init", "-q", "--bare", "-b", "main", origin.to_str().unwrap()]);
    fixture.git(&["remote", "add", "origin", origin.to_str().unwrap()]);
    fixture.git(&["checkout", "-q", "-b", "원격-전용"]);
    fixture.write("a.txt", "remote\n");
    fixture.commit("remote");
    fixture.git(&["push", "-q", "origin", "원격-전용"]);
    fixture.git(&["checkout", "-q", "main"]);
    fixture.git(&["branch", "-D", "원격-전용"]);
    fixture.write("a.txt", "local\n");

    let (key, _) = localized(checkout_remote_branch(&fixture.path(), "origin/원격-전용").unwrap_err());
    assert_eq!(key, "error.git.checkoutConflict");
    assert_eq!(fixture.branch(), "main");
    assert_eq!(fixture.git(&["branch", "--list", "--format=%(refname:short)"]), "main\n");
    assert!(!fixture
        .run(&fixture.path(), &["config", "--get-regexp", "^branch\\.원격"])
        .status
        .success());

    fixture.git(&["branch", "원격-전용", "origin/원격-전용"]);
    assert!(checkout_remote_branch(&fixture.path(), "origin/원격-전용").is_err());
    assert_eq!(fixture.git(&["branch", "--list", "--format=%(refname:short)"]), "main\n원격-전용\n");

    fixture.git(&["checkout", "-q", "--", "a.txt"]);
    fixture.git(&["branch", "-D", "원격-전용"]);
    checkout_remote_branch(&fixture.path(), "origin/원격-전용").unwrap();
    assert_eq!(fixture.branch(), "원격-전용");
    assert_eq!(fixture.read("a.txt"), "remote\n");
}

#[test]
fn git_dirs는_저장소_모양마다_자기_폴더와_공유_폴더를_찾는다() {
    let fixture = Fixture::committed("src/a.txt", "a\n", "a\n");
    let own = fixture.path().join(".git");
    let linked = fixture.sibling("linked");
    fixture.git(&["worktree", "add", "-q", "-b", "side", linked.to_str().unwrap()]);
    let separate = fixture.sibling("separate");
    std::fs::create_dir(&separate).unwrap();
    fixture.git_in(&separate, &["init", "-q", "--separate-git-dir", "../separate.git"]);
    let plain = fixture.sibling("plain");
    std::fs::create_dir(&plain).unwrap();

    let dirs = |git_dir: PathBuf, common_dir: PathBuf| GitDirs { git_dir, common_dir };
    assert_eq!(git_dirs(&fixture.path()).unwrap(), dirs(own.clone(), own.clone()));
    assert_eq!(git_dirs(&fixture.path().join("src")).unwrap(), dirs(own.clone(), own.clone()));
    assert_eq!(git_dirs(&linked).unwrap(), dirs(own.join("worktrees/linked"), own));
    let separate_dir = fixture.sibling("separate.git");
    assert_eq!(git_dirs(&separate).unwrap(), dirs(separate_dir.clone(), separate_dir));
    assert!(git_dirs(&plain).is_err());
}
