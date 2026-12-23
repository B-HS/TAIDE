use git2::{Error, Patch};

const PAIRING_CELL_LIMIT: usize = 1_000_000;
const LF: &[u8] = b"\n";
const CRLF: &[u8] = b"\r\n";

pub(crate) struct HunkLines {
    removed: Vec<Vec<u8>>,
    added: Vec<Vec<u8>>,
}

struct LineEdit {
    removed: Option<usize>,
    added: Option<usize>,
    anchor: usize,
}

impl HunkLines {
    pub(crate) fn read(patch: &Patch, hunk: usize) -> Result<Self, Error> {
        let (mut removed, mut added) = (Vec::new(), Vec::new());
        for index in 0..patch.num_lines_in_hunk(hunk)? {
            let line = patch.line_in_hunk(hunk, index)?;
            match line.origin() {
                '-' => removed.push(line.content().to_vec()),
                '+' => added.push(line.content().to_vec()),
                _ => {}
            }
        }
        Ok(Self { removed, added })
    }

    pub(crate) fn merged(&self, is_applied: impl Fn(usize) -> bool) -> Vec<&[u8]> {
        self.edits()
            .into_iter()
            .filter_map(|edit| {
                if is_applied(edit.anchor) {
                    edit.added.map(|index| self.added[index].as_slice())
                } else {
                    edit.removed.map(|index| self.removed[index].as_slice())
                }
            })
            .collect()
    }

    pub(crate) fn join(&self, lines: &[&[u8]]) -> Vec<u8> {
        let is_crlf = self.removed.iter().chain(&self.added).any(|line| line.ends_with(CRLF));
        let terminator = if is_crlf { CRLF } else { LF };
        let last = lines.len().saturating_sub(1);
        let mut content = Vec::new();
        for (index, line) in lines.iter().enumerate() {
            content.extend_from_slice(line);
            if index < last && !line.ends_with(LF) {
                content.extend_from_slice(terminator);
            }
        }
        content
    }

    fn edits(&self) -> Vec<LineEdit> {
        if self.added.len() >= self.removed.len() {
            let mut pairs = pair_lines(&self.removed, &self.added).into_iter().enumerate().peekable();
            return (0..self.added.len())
                .map(|added| LineEdit {
                    removed: pairs.next_if(|(_, partner)| *partner == added).map(|(removed, _)| removed),
                    added: Some(added),
                    anchor: added,
                })
                .collect();
        }
        let mut pairs = pair_lines(&self.added, &self.removed).into_iter().enumerate().peekable();
        let mut anchor = 0;
        (0..self.removed.len())
            .map(|removed| {
                let added = pairs.next_if(|(_, partner)| *partner == removed).map(|(added, _)| added);
                anchor = added.unwrap_or(anchor);
                LineEdit {
                    removed: Some(removed),
                    added,
                    anchor,
                }
            })
            .collect()
    }
}

fn pair_lines(shorter: &[Vec<u8>], longer: &[Vec<u8>]) -> Vec<usize> {
    let slack = longer.len() - shorter.len();
    let width = slack + 1;
    if slack == 0 || shorter.len().saturating_mul(width) > PAIRING_CELL_LIMIT {
        return (0..shorter.len()).collect();
    }

    let texts = |lines: &[Vec<u8>]| -> Vec<String> { lines.iter().map(|line| String::from_utf8_lossy(line).trim().to_owned()).collect() };
    let (shorter, longer) = (texts(shorter), texts(longer));
    let mut best = vec![0; (shorter.len() + 1) * width];
    for index in (0..shorter.len()).rev() {
        for shift in (0..width).rev() {
            let paired = shared_len(&shorter[index], &longer[index + shift]) + best[(index + 1) * width + shift];
            let skipped = if shift < slack { best[index * width + shift + 1] } else { 0 };
            best[index * width + shift] = paired.max(skipped);
        }
    }

    let mut shift = 0;
    (0..shorter.len())
        .map(|index| {
            while shared_len(&shorter[index], &longer[index + shift]) + best[(index + 1) * width + shift] < best[index * width + shift] {
                shift += 1;
            }
            index + shift
        })
        .collect()
}

fn shared_len(left: &str, right: &str) -> usize {
    let prefix = shared_run(left.chars(), right.chars());
    prefix + shared_run(left[prefix..].chars().rev(), right[prefix..].chars().rev())
}

fn shared_run(left: impl Iterator<Item = char>, right: impl Iterator<Item = char>) -> usize {
    left.zip(right)
        .take_while(|(left, right)| left == right)
        .map(|(shared, _)| shared.len_utf8())
        .sum()
}
