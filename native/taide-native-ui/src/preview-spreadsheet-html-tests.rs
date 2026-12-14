use chrono::Utc;

use super::*;

const CHAIN_ROWS: u32 = 4_000;
const CHAIN_ROW_SPAN: u32 = 100_000;
const MAX_CHAIN_HOPS: usize = 2;
const REFERENCE_SEED: u64 = 0x9e37_79b9_7f4a_7c15;
const REFERENCE_TRIALS: usize = 400;
const REFERENCE_ROWS: u32 = 24;
const REFERENCE_MAX_CELLS: u64 = 6;
const REFERENCE_MAX_COLUMN_SPAN: u64 = 3;
const REFERENCE_MAX_ROW_SPAN: u64 = 5;

struct ReferenceMerge {
    first_row: u32,
    last_row: u32,
    first_column: u32,
    last_column: u32,
}

fn reference_land(merges: &[ReferenceMerge], mut column: u32, row: u32) -> u32 {
    let mut changed = true;
    while changed {
        changed = false;
        for merge in merges {
            if merge.first_column == column && merge.first_row < row && row <= merge.last_row {
                column = merge.last_column + 1;
                changed = true;
                break;
            }
        }
    }
    column
}

struct Random(u64);

impl Random {
    fn below(&mut self, bound: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % bound
    }
}

#[test]
fn html_병합_색인은_rowspan_사슬이_수천행_이어져도_행마다_두번_이하로_건너뛴다() {
    let mut merges = Merges::default();
    for row in 0..CHAIN_ROWS {
        merges.expire(row);
        let column = merges.land(0, row);
        assert_eq!(column, row);
        assert!(
            merges.path.len() <= MAX_CHAIN_HOPS,
            "row {row} took {} hops",
            merges.path.len()
        );
        merges.insert(column, row + CHAIN_ROW_SPAN - 1, column);
    }
    assert_eq!(merges.starts.len(), CHAIN_ROWS as usize);
}

#[test]
fn html_병합_색인은_기존_전체_재탐색과_같은_열에_놓고_같은_수의_병합을_센다() {
    let mut random = Random(REFERENCE_SEED);
    for trial in 0..REFERENCE_TRIALS {
        let mut merges = Merges::default();
        let mut reference: Vec<ReferenceMerge> = Vec::new();
        for row in 0..REFERENCE_ROWS {
            merges.expire(row);
            reference.retain(|merge| merge.last_row >= row);
            assert_eq!(
                merges.starts.len(),
                reference.len(),
                "trial {trial} row {row}"
            );
            let mut column = 0;
            for _ in 0..random.below(REFERENCE_MAX_CELLS + 1) {
                let expected = reference_land(&reference, column, row);
                column = merges.land(column, row);
                assert_eq!(column, expected, "trial {trial} row {row}");
                let column_span = 1 + random.below(REFERENCE_MAX_COLUMN_SPAN) as u32;
                let row_span = 1 + random.below(REFERENCE_MAX_ROW_SPAN) as u32;
                if column_span > 1 || row_span > 1 {
                    let (last_row, last_column) = (row + row_span - 1, column + column_span - 1);
                    merges.insert(column, last_row, last_column);
                    reference.push(ReferenceMerge {
                        first_row: row,
                        last_row,
                        first_column: column,
                        last_column,
                    });
                }
                assert_eq!(
                    merges.starts.len(),
                    reference.len(),
                    "trial {trial} row {row}"
                );
                column += column_span;
            }
        }
    }
}

#[test]
fn html_rowspan_사슬이_수천행_이어진_표는_행마다_한칸씩_밀린_열에_놓이고_끝까지_디코드된다() {
    let chain = format!("<tr><td rowspan={CHAIN_ROW_SPAN}>x</td>").repeat(CHAIN_ROWS as usize);
    let mut cells = Vec::new();
    scan(
        &format!("<table>{chain}</table>"),
        patterns().unwrap(),
        &Utc,
        |row, column, _| {
            cells.push((row, column));
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(
        cells,
        (0..CHAIN_ROWS).map(|row| (row, row)).collect::<Vec<_>>()
    );
    let empty_chain =
        format!("<tr><td rowspan={CHAIN_ROW_SPAN}></td>").repeat(CHAIN_ROWS as usize - 1);
    let workbook = decode_in_timezone(
        format!("<table>{empty_chain}<tr><td>end</td></tr></table>").as_bytes(),
        &Utc,
    )
    .unwrap();
    assert_eq!(workbook.sheets[0].rows, [vec![Cell::Text("end".into())]]);
    assert_eq!(workbook.sheets[0].total_row_count, 1);
}
