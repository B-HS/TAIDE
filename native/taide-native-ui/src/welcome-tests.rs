use super::*;

fn locale(id: &str, messages: &str) -> ResolvedLocale {
    ResolvedLocale {
        id: id.into(),
        name: id.into(),
        messages: serde_json::from_str(messages).unwrap(),
        warnings: Vec::new(),
    }
}

#[test]
fn 단축키_설명은_원본처럼_언어를_바꾸면_바로_새_언어로_바뀌고_같은_언어면_캐시를_쓴다() {
    let english = locale(
        "en",
        include_str!("../../../crates/taide-locale/resources/locales/en.json"),
    );
    let korean = locale(
        "ko",
        include_str!("../../../crates/taide-locale/resources/locales/ko.json"),
    );
    let mut shortcuts = Shortcuts::default();
    let first = shortcuts.rows(None, &english, true).unwrap();
    let changed = shortcuts.rows(None, &korean, true).unwrap();
    assert_eq!(first.len(), changed.len());
    for (row, shortcut) in changed
        .iter()
        .zip(welcome_shortcuts(&Overrides::parse(None), true).unwrap())
    {
        assert_eq!(
            row.description,
            presentation::message(&korean, &shortcut.description_key, &[])
        );
    }
    assert!(
        first
            .iter()
            .zip(changed.iter())
            .all(|(before, after)| before.description != after.description)
    );
    assert!(Arc::ptr_eq(
        &changed,
        &shortcuts.rows(None, &korean, true).unwrap()
    ));
    let mut edited = korean.clone();
    for shortcut in welcome_shortcuts(&Overrides::parse(None), true).unwrap() {
        edited
            .messages
            .insert(shortcut.description_key.clone(), "수정한 문구".into());
    }
    let reloaded = shortcuts.rows(None, &edited, true).unwrap();
    assert!(reloaded.iter().all(|row| row.description == "수정한 문구"));
}
