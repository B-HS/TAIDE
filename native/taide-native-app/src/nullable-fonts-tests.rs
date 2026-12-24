use objc2_app_kit::{NSFontWeightBold, NSFontWeightRegular};

use super::*;

const SIZE: f64 = 12.0;
const THREADS: usize = 16;
const REQUESTS: usize = 200;
const HANGUL: &str = "한";
const EMOJI: &str = "🤖";
const MENLO: &str = "Menlo";
const MENLO_POST_SCRIPT: &str = "Menlo-Regular";

#[test]
fn 여러_thread가_동시에_시스템_글꼴을_요청해도_panic하지_않는다() {
    std::thread::scope(|scope| {
        let workers: Vec<_> = (0..THREADS)
            .map(|worker| {
                scope.spawn(move || {
                    for request in 0..REQUESTS {
                        let weight = if request % 2 == 0 {
                            unsafe { NSFontWeightRegular }
                        } else {
                            unsafe { NSFontWeightBold }
                        };
                        drop(system_font(SIZE, weight, worker % 2 == 0));
                    }
                })
            })
            .collect();
        assert!(workers.into_iter().all(|worker| worker.join().is_ok()));
    });
}

#[test]
fn 이름과_글자로_찾은_글꼴은_coretext가_고른_글꼴의_이름을_돌려준다() {
    let base = named_font(MENLO, SIZE).unwrap();
    assert_eq!(post_script_name(&base).as_deref(), Some(MENLO_POST_SCRIPT));
    let hangul = font_for_text(&base, HANGUL, Some("ko")).unwrap();
    assert_ne!(
        post_script_name(&hangul).as_deref(),
        Some(MENLO_POST_SCRIPT)
    );
    let emoji = font_for_text(&base, EMOJI, None).unwrap();
    assert_eq!(post_script_name(&emoji).as_deref(), Some("AppleColorEmoji"));
}
