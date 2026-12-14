use super::*;
use eframe::egui::FontDefinitions;
use resvg::usvg::fontdb::{Language, Source};

#[test]
fn 알림_설정_열기는_macos에서만_원본_url을_열고_그밖은_지역화_오류로_거절한다() {
    let mut opened = Vec::new();
    open_notification_settings(true, |url| {
        opened.push(url.to_string());
        Ok(())
    })
    .unwrap();
    assert_eq!(
        opened,
        ["x-apple.systempreferences:com.apple.Notifications-Settings.extension"]
    );
    let refused = open_notification_settings(false, |_| panic!("other systems open nothing"));
    let Err(AppError::Localized(error)) = refused else {
        panic!("unsupported system must be refused: {refused:?}");
    };
    assert_eq!(error.kind, AppErrorKind::InvalidArgument);
    assert_eq!(error.key, "error.notification.settingsUnsupported");
    let failed = open_notification_settings(true, |_| Err(AppError::Internal("opener".into())));
    assert!(matches!(failed, Err(AppError::Internal(message)) if message == "opener"));
}

fn push_face(database: &mut Database, families: &[(&str, Language)], monospaced: bool) {
    let defaults = FontDefinitions::default();
    let builtin = defaults.font_data
        [&defaults.families[&eframe::egui::FontFamily::Proportional][0]]
        .font
        .to_vec();
    let loaded = database.load_font_source(Source::Binary(Arc::new(builtin)));
    let mut face = database.face(loaded[0]).unwrap().clone();
    database.remove_face(loaded[0]);
    face.families = families
        .iter()
        .map(|(name, language)| ((*name).into(), *language))
        .collect();
    face.monospaced = monospaced;
    database.push_face_info(face);
}

#[test]
fn 설정_글꼴_목록은_db_face의_모든_family_이름을_바이트_순서로_한번씩_세우고_같은_이름의_face가_하나라도_고정폭이면_고정폭이다()
 {
    let mut database = Database::new();
    push_face(
        &mut database,
        &[
            ("Zeta", Language::English_UnitedStates),
            ("제타", Language::Korean_Korea),
        ],
        false,
    );
    push_face(
        &mut database,
        &[("Alpha", Language::English_UnitedStates)],
        true,
    );
    push_face(
        &mut database,
        &[("Zeta", Language::English_UnitedStates)],
        true,
    );
    push_face(
        &mut database,
        &[("alpha", Language::English_UnitedStates)],
        false,
    );
    push_face(
        &mut database,
        &[("Alpha", Language::English_UnitedStates)],
        false,
    );
    let listed = font_families(&database)
        .into_iter()
        .map(|family| (family.name, family.monospaced))
        .collect::<Vec<_>>();
    assert_eq!(
        listed,
        [
            ("Alpha".to_owned(), true),
            ("Zeta".to_owned(), true),
            ("alpha".to_owned(), false),
            ("제타".to_owned(), false),
        ]
    );
    assert!(font_families(&Database::new()).is_empty());
}

#[cfg(target_os = "macos")]
struct FontFixtureDirectory(std::path::PathBuf);

#[cfg(target_os = "macos")]
impl Drop for FontFixtureDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[cfg(target_os = "macos")]
#[test]
fn 설정_글꼴_목록은_넘겨받은_글꼴_db의_face에서_만들고_글꼴_파일을_다시_읽지_않는다() {
    const LIST_BYTES: usize = 1024 * 1024;
    const FIXTURES: [&str; 2] = [
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/fonts/NotoSansKR-Variable.ttf"
        ),
        concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/fonts/NotoSansJP-Variable.ttf"
        ),
    ];
    let root = FontFixtureDirectory(std::env::temp_dir().join(format!(
        "taide-native-font-list-{}",
        taide_model::ids::ProjectId::new()
    )));
    std::fs::create_dir(&root.0).unwrap();
    let sizes = FIXTURES.map(|fixture| {
        let path = root.0.join(Path::new(fixture).file_name().unwrap());
        std::fs::copy(fixture, &path).unwrap();
        usize::try_from(std::fs::metadata(&path).unwrap().len()).unwrap()
    });
    let database = crate::system_fonts::scanned(std::slice::from_ref(&root.0));
    let (listed, usage) = crate::ui_fonts::tests::allocation::measured(|| font_families(&database));
    assert!(sizes.iter().all(|bytes| *bytes > LIST_BYTES));
    assert!(
        usage.total <= LIST_BYTES && usage.peak <= LIST_BYTES,
        "font list allocated {} bytes and held {} bytes at once",
        usage.total,
        usage.peak
    );
    let names = database
        .faces()
        .flat_map(|face| face.families.iter().map(|(name, _)| name.clone()))
        .collect::<std::collections::BTreeSet<_>>();
    assert!(!names.is_empty());
    assert_eq!(
        listed
            .iter()
            .map(|family| family.name.clone())
            .collect::<std::collections::BTreeSet<_>>(),
        names
    );
}
