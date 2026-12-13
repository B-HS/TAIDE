use std::borrow::Cow;
use std::fs::Metadata;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::SystemTime;

use eframe::egui::FontData;
use resvg::usvg::fontdb::{Database, ID, Source, Weight};

static FONTS: OnceLock<Arc<Database>> = OnceLock::new();
static SHARED_FILES: Mutex<Vec<SharedFile>> = Mutex::new(Vec::new());

pub(crate) const FONT_BYTES: usize = 64 * 1024 * 1024;
pub(crate) const CJK_FONT_FALLBACKS: [(&str, &str); 3] = [
    ("ko", "Apple SD Gothic Neo"),
    ("ja", "Hiragino Sans"),
    ("zh-Hans", "Hiragino Sans GB"),
];
const CJK_LANGUAGES: [&str; 4] = ["ja", "ko", "zh-Hans", "zh-Hant"];
const SHARED_FONT_BYTES: usize = 384 * 1024 * 1024;
#[cfg(target_os = "macos")]
const CJK_SAMPLES: [char; 5] = ['あ', '検', '한', '简', '這'];
#[cfg(target_os = "macos")]
const CASCADE_FONT_SIZE: f64 = 12.0;

pub(crate) fn database() -> Arc<Database> {
    FONTS
        .get_or_init(|| {
            let mut fonts = Database::new();
            fonts.load_system_fonts();
            Arc::new(fonts)
        })
        .clone()
}

fn is_system(database: &Database) -> bool {
    FONTS
        .get()
        .is_some_and(|fonts| std::ptr::eq(Arc::as_ptr(fonts), database))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FileKey {
    path: PathBuf,
    len: u64,
    modified: Option<SystemTime>,
    node: Option<(u64, u64)>,
}

impl FileKey {
    pub(crate) fn new(path: &Path, metadata: &Metadata) -> Self {
        #[cfg(unix)]
        let node = {
            use std::os::unix::fs::MetadataExt;
            Some((metadata.dev(), metadata.ino()))
        };
        #[cfg(not(unix))]
        let node = None;
        Self {
            path: path.to_owned(),
            len: metadata.len(),
            modified: metadata.modified().ok(),
            node,
        }
    }
}

struct SharedFile {
    key: FileKey,
    bytes: &'static [u8],
}

fn shared_files() -> std::sync::MutexGuard<'static, Vec<SharedFile>> {
    SHARED_FILES.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) fn shared_file(key: &FileKey) -> Option<&'static [u8]> {
    shared_files()
        .iter()
        .find(|file| file.key == *key)
        .map(|file| file.bytes)
}

pub(crate) fn share_file(key: FileKey, bytes: Vec<u8>) -> Cow<'static, [u8]> {
    let mut files = shared_files();
    if let Some(file) = files.iter().find(|file| file.key == key) {
        return Cow::Borrowed(file.bytes);
    }
    let held: usize = files.iter().map(|file| file.bytes.len()).sum();
    if held.saturating_add(bytes.len()) > SHARED_FONT_BYTES {
        return Cow::Owned(bytes);
    }
    let bytes: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    files.push(SharedFile { key, bytes });
    Cow::Borrowed(bytes)
}

pub(crate) type Budget<'a> = (&'a mut usize, &'a mut Ledger);

#[derive(Default)]
pub(crate) struct Ledger(Vec<usize>);

impl Ledger {
    pub(crate) fn is_charged(&self, bytes: &[u8]) -> bool {
        self.0.contains(&bytes.as_ptr().addr())
    }

    pub(crate) fn charge(&mut self, data: &FontData, remaining: &mut usize) -> bool {
        let (bytes, shared) = match &data.font {
            Cow::Borrowed(bytes) if self.is_charged(bytes) => return true,
            Cow::Borrowed(bytes) => (bytes.len(), Some(bytes.as_ptr().addr())),
            Cow::Owned(bytes) => (bytes.capacity(), None),
        };
        let Some(left) = remaining.checked_sub(bytes) else {
            return false;
        };
        *remaining = left;
        self.0.extend(shared);
        true
    }
}

pub(crate) fn is_charged_face(database: &Database, id: ID, ledger: &Ledger) -> bool {
    let Some((Source::File(path), _)) = database.face_source(id) else {
        return false;
    };
    std::fs::symlink_metadata(&path).is_ok_and(|metadata| {
        shared_file(&FileKey::new(&path, &metadata)).is_some_and(|bytes| ledger.is_charged(bytes))
    })
}

pub(crate) fn languages(app: &str, preferred: impl IntoIterator<Item = String>) -> Vec<String> {
    let app =
        (!app.is_empty() && app != taide_model::settings::DEFAULT_LANGUAGE).then(|| app.to_owned());
    let mut languages: Vec<String> = Vec::new();
    for language in app
        .into_iter()
        .chain(preferred)
        .chain(CJK_LANGUAGES.map(String::from))
    {
        if !languages.contains(&language) {
            languages.push(language);
        }
    }
    languages
}

fn primary(language: &str) -> &str {
    language.split(['-', '_']).next().unwrap_or(language)
}

fn fits(database: &Database, name: &str) -> bool {
    let Some(id) = crate::terminal_fonts::named(database, name, Weight::NORMAL) else {
        return false;
    };
    match database.face_source(id) {
        Some((Source::File(path), _)) => std::fs::symlink_metadata(path).is_ok_and(|metadata| {
            metadata.is_file() && usize::try_from(metadata.len()).is_ok_and(|len| len <= FONT_BYTES)
        }),
        Some((Source::Binary(data), _)) => data.as_ref().as_ref().len() <= FONT_BYTES,
        None => false,
    }
}

type Resolved = Vec<(String, Option<PathBuf>)>;

pub(crate) fn cjk_fallbacks(database: &Database, languages: &[String]) -> Vec<String> {
    let resolved = if is_system(database) {
        os_fallbacks(languages)
    } else {
        Vec::new()
    };
    ordered_fallbacks(database, resolved, languages)
}

fn ordered_fallbacks(database: &Database, resolved: Resolved, languages: &[String]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for (name, path) in resolved {
        let is_known = database.faces().any(|face| {
            face.post_script_name == name
                && matches!(&face.source, Source::File(source) if Some(source) == path.as_ref())
        });
        if is_known && !names.contains(&name) && fits(database, &name) {
            names.push(name);
        }
    }
    if !names.is_empty() {
        return names;
    }
    for language in languages {
        for (tag, name) in CJK_FONT_FALLBACKS {
            if primary(tag) == primary(language)
                && !names.iter().any(|known| known == name)
                && fits(database, name)
            {
                names.push(name.into());
            }
        }
    }
    names
}

#[cfg(target_os = "macos")]
fn os_fallbacks(languages: &[String]) -> Resolved {
    use objc2_app_kit::{NSFont, NSFontWeightRegular};
    use objc2_core_foundation::{CFIndex, CFRange, CFString, CFURL};
    use objc2_core_text::{CTFont, kCTFontURLAttribute};

    let base = NSFont::systemFontOfSize_weight(CASCADE_FONT_SIZE, unsafe { NSFontWeightRegular });
    let base: &CTFont = base.as_ref();
    let mut resolved = Vec::new();
    for language in languages {
        let language = CFString::from_str(language);
        for sample in CJK_SAMPLES {
            let text = CFString::from_str(&sample.to_string());
            let Ok(length) = CFIndex::try_from(sample.len_utf16()) else {
                continue;
            };
            let font = unsafe {
                base.for_string_with_language(
                    &text,
                    CFRange {
                        location: 0,
                        length,
                    },
                    Some(&language),
                )
            };
            let name = unsafe { font.post_script_name() }.to_string();
            let path = unsafe { font.attribute(kCTFontURLAttribute) }.and_then(|attribute| {
                attribute
                    .downcast_ref::<CFURL>()
                    .and_then(CFURL::to_file_path)
            });
            resolved.push((name, path));
        }
    }
    resolved
}

#[cfg(not(target_os = "macos"))]
fn os_fallbacks(_: &[String]) -> Resolved {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{FontDefinitions, FontFamily};
    use resvg::usvg::fontdb::Language;
    use taide_model::settings::DEFAULT_LANGUAGE;

    #[test]
    fn system_fonts는_cjk_대체_언어를_앱_로케일_사용자_선호_언어_기본_cjk_언어_순서로_중복없이_세운다()
     {
        assert_eq!(
            languages("ja", ["en-KR".to_owned(), "ko-KR".into(), "ja".into()]),
            ["ja", "en-KR", "ko-KR", "ko", "zh-Hans", "zh-Hant"]
        );
        assert_eq!(
            languages(DEFAULT_LANGUAGE, ["ko-KR".to_owned()]),
            ["ko-KR", "ja", "ko", "zh-Hans", "zh-Hant"]
        );
    }

    #[test]
    fn system_fonts는_os가_고른_대체_face를_그_순서대로_쓰고_db에_없는_face는_건너뛰며_하나도_없으면_이름_목록을_쓴다()
     {
        const JAPANESE_FIXTURE: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../taide-remote-web/web/fonts/NotoSansJP-Variable.ttf"
        );
        const KOREAN_FIXTURE: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../taide-remote-web/web/fonts/NotoSansKR-Variable.ttf"
        );
        let [(_, korean_family), _, _] = CJK_FONT_FALLBACKS;
        let mut database = Database::new();
        let japanese_id = database.load_font_source(Source::File(JAPANESE_FIXTURE.into()))[0];
        let japanese = database.face(japanese_id).unwrap().post_script_name.clone();
        let korean_id = database.load_font_source(Source::File(KOREAN_FIXTURE.into()))[0];
        let mut info = database.face(korean_id).unwrap().clone();
        database.remove_face(korean_id);
        info.families = vec![(korean_family.into(), Language::English_UnitedStates)];
        let korean = info.post_script_name.clone();
        database.push_face_info(info);
        let missing = std::env::temp_dir().join(format!(
            "taide-missing-font-{}.ttc",
            taide_model::ids::ProjectId::new()
        ));
        let resolved = vec![
            ("Missing-Regular".to_owned(), Some(missing)),
            (japanese.clone(), Some(JAPANESE_FIXTURE.into())),
            (korean.clone(), Some(JAPANESE_FIXTURE.into())),
            (korean.clone(), Some(KOREAN_FIXTURE.into())),
            (japanese.clone(), Some(JAPANESE_FIXTURE.into())),
        ];
        let languages = languages("ko", []);
        assert_eq!(
            ordered_fallbacks(&database, resolved, &languages),
            [japanese, korean]
        );
        assert_eq!(
            ordered_fallbacks(
                &database,
                vec![("Missing-Regular".into(), None)],
                &languages
            ),
            [korean_family]
        );
    }

    #[test]
    fn system_fonts는_face_한도를_넘는_대체_글꼴을_건너뛰고_다음_후보를_앱_로케일_언어_순서로_고른다()
     {
        let defaults = FontDefinitions::default();
        let font = defaults.font_data[&defaults.families[&FontFamily::Proportional][0]]
            .font
            .to_vec();
        let mut oversized = font.clone();
        oversized.resize(FONT_BYTES + 1, 0);
        let [(_, korean), (_, japanese), (_, chinese)] = CJK_FONT_FALLBACKS;
        let mut database = Database::new();
        for (bytes, family) in [
            (oversized, japanese),
            (font.clone(), korean),
            (font, chinese),
        ] {
            let id = database.load_font_source(Source::Binary(Arc::new(bytes)))[0];
            let mut info = database.face(id).unwrap().clone();
            database.remove_face(id);
            info.families = vec![(family.into(), Language::English_UnitedStates)];
            database.push_face_info(info);
        }
        assert_eq!(
            cjk_fallbacks(&database, &languages("ja", [])),
            [korean, chinese]
        );
        assert_eq!(
            cjk_fallbacks(&database, &languages("zh-Hans", [])),
            [chinese, korean]
        );
    }
}
