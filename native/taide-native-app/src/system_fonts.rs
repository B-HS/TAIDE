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
const CJK_SAMPLES: [char; 5] = ['あ', '検', HANGUL_SAMPLE, '简', '這'];
const HANGUL_SAMPLE: char = '한';
const KANJI_SAMPLES: [char; 3] = ['検', '简', '這'];
const LINE_GAP_FIELDS: [([u8; 4], usize); 2] = [(*b"hhea", 8), (*b"OS/2", 72)];
#[cfg(target_os = "macos")]
const CASCADE_FONT_SIZE: f64 = 12.0;

pub(crate) fn database() -> Arc<Database> {
    FONTS.get_or_init(|| Arc::new(system_database())).clone()
}

#[cfg(target_os = "macos")]
fn system_database() -> Database {
    scanned(&scan::roots())
}

#[cfg(not(target_os = "macos"))]
fn system_database() -> Database {
    let mut fonts = Database::new();
    fonts.load_system_fonts();
    fonts
}

#[cfg(target_os = "macos")]
pub(crate) use scan::scanned;

#[cfg(target_os = "macos")]
mod scan {
    use std::collections::HashSet;
    use std::fs::{DirEntry, File, FileType};
    use std::io;
    use std::os::unix::fs::FileExt;
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use resvg::usvg::fontdb::{Database, FaceInfo, Source};

    const FONT_EXTENSIONS: [&str; 8] = ["ttf", "ttc", "TTF", "TTC", "otf", "otc", "OTF", "OTC"];
    const ROOTS: [&str; 2] = ["/Library/Fonts", "/System/Library/Fonts"];
    const ASSET_ROOT: &str = "/System/Library/AssetsV2";
    const ASSET_PREFIX: &str = "com_apple_MobileAsset_Font";
    const NETWORK_ROOT: &str = "/Network/Library/Fonts";
    const USER_ROOT: &str = "Library/Fonts";
    const COLLECTION_MAGIC: [u8; 4] = *b"ttcf";
    const FACE_MAGICS: [[u8; 4]; 3] = [[0, 1, 0, 0], *b"true", *b"OTTO"];
    const HEADER_BYTES: usize = 12;
    const COUNT_AT: u64 = 8;
    const OFFSET_BYTES: usize = 4;
    const RECORD_BYTES: usize = 16;
    const RECORD_OFFSET_AT: usize = 8;
    const RECORD_LENGTH_AT: usize = 12;
    const METADATA_TABLES: [[u8; 4]; 3] = [*b"name", *b"OS/2", *b"post"];
    const POST_TABLE: [u8; 4] = *b"post";
    const POST_FIELDS_BYTES: u32 = 16;
    const MISSING_TABLE: u32 = u32::MAX;

    enum Face {
        Malformed,
        Tables(Vec<u8>),
        Oversized,
    }

    pub(crate) fn roots() -> Vec<PathBuf> {
        let mut roots: Vec<PathBuf> = ROOTS.iter().map(PathBuf::from).collect();
        if let Ok(assets) = std::fs::read_dir(ASSET_ROOT) {
            roots.extend(
                assets
                    .flatten()
                    .filter(|entry| {
                        entry
                            .file_name()
                            .to_string_lossy()
                            .starts_with(ASSET_PREFIX)
                    })
                    .map(|entry| entry.path()),
            );
        }
        roots.push(NETWORK_ROOT.into());
        if let Ok(home) = std::env::var("HOME") {
            roots.push(Path::new(&home).join(USER_ROOT));
        }
        roots
    }

    pub(crate) fn scanned(roots: &[PathBuf]) -> Database {
        let mut database = Database::new();
        let mut seen = HashSet::new();
        for root in roots {
            directory(&mut database, root, &mut seen);
        }
        database
    }

    fn directory(database: &mut Database, path: &Path, seen: &mut HashSet<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(path) else {
            return;
        };
        for entry in entries.flatten() {
            let Some((path, kind)) = canonical(&entry, seen) else {
                continue;
            };
            if kind.is_file() {
                let is_font = path
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| FONT_EXTENSIONS.contains(&extension));
                if !is_font {
                    continue;
                }
                match faces(&path) {
                    Ok(faces) => {
                        for face in faces {
                            database.push_face_info(face);
                        }
                    }
                    Err(error) => log::warn!("Failed to load '{}' cause {error}.", path.display()),
                }
            } else if kind.is_dir() {
                directory(database, &path, seen);
            }
        }
    }

    fn canonical(entry: &DirEntry, seen: &mut HashSet<PathBuf>) -> Option<(PathBuf, FileType)> {
        let path = entry.path();
        let kind = entry.file_type().ok()?;
        if !kind.is_symlink() {
            if !seen.is_empty() && !seen.insert(path.clone()) {
                return None;
            }
            return Some((path, kind));
        }
        let kind = std::fs::metadata(&path).ok()?.file_type();
        let path = std::fs::canonicalize(path).ok()?;
        seen.insert(path.clone()).then_some((path, kind))
    }

    fn faces(path: &Path) -> io::Result<Vec<FaceInfo>> {
        let file = File::open(path)?;
        let len = file.metadata()?.len();
        let mut faces = Vec::new();
        for (index, offset) in offsets(&file, len)? {
            let font = match tables(&file, len, offset)? {
                Face::Tables(font) => font,
                Face::Malformed => {
                    log::warn!(
                        "Failed to load a font face {index} from '{}' cause malformed font.",
                        path.display()
                    );
                    continue;
                }
                Face::Oversized => return whole(path),
            };
            let mut parsed = Database::new();
            for id in parsed.load_font_source(Source::Binary(Arc::new(font))) {
                if let Some(face) = parsed.face(id) {
                    faces.push(FaceInfo {
                        source: Source::File(path.to_owned()),
                        index,
                        ..face.clone()
                    });
                }
            }
        }
        Ok(faces)
    }

    fn whole(path: &Path) -> io::Result<Vec<FaceInfo>> {
        let mut parsed = Database::new();
        parsed.load_font_source(Source::Binary(Arc::new(std::fs::read(path)?)));
        Ok(parsed
            .faces()
            .map(|face| FaceInfo {
                source: Source::File(path.to_owned()),
                ..face.clone()
            })
            .collect())
    }

    fn offsets(file: &File, len: u64) -> io::Result<Vec<(u32, u64)>> {
        let mut magic = [0; OFFSET_BYTES];
        if len < magic.len() as u64 {
            return Ok(Vec::new());
        }
        file.read_exact_at(&mut magic, 0)?;
        if magic != COLLECTION_MAGIC {
            return Ok(vec![(0, 0)]);
        }
        if len < HEADER_BYTES as u64 {
            return Ok(Vec::new());
        }
        let mut count = [0; OFFSET_BYTES];
        file.read_exact_at(&mut count, COUNT_AT)?;
        let count = u64::from(u32::from_be_bytes(count));
        let first = HEADER_BYTES as u64 + count * OFFSET_BYTES as u64;
        if first > len {
            return Ok(Vec::new());
        }
        let mut table = vec![0; usize::try_from(first).map_err(io::Error::other)? - HEADER_BYTES];
        file.read_exact_at(&mut table, HEADER_BYTES as u64)?;
        Ok(table
            .as_chunks::<OFFSET_BYTES>()
            .0
            .iter()
            .zip(0..)
            .filter_map(|(offset, index)| {
                let offset = u64::from(u32::from_be_bytes(*offset));
                (offset >= first).then_some((index, offset))
            })
            .collect())
    }

    fn word(bytes: &[u8], at: usize) -> u32 {
        u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
    }

    fn tables(file: &File, len: u64, offset: u64) -> io::Result<Face> {
        let mut prefix = [0; OFFSET_BYTES + 2];
        if offset + prefix.len() as u64 > len {
            return Ok(Face::Malformed);
        }
        file.read_exact_at(&mut prefix, offset)?;
        let [magic @ .., high, low] = prefix;
        let directory = HEADER_BYTES + usize::from(u16::from_be_bytes([high, low])) * RECORD_BYTES;
        if !FACE_MAGICS.contains(&magic) || offset + directory as u64 > len {
            return Ok(Face::Malformed);
        }
        let mut font = Vec::with_capacity(directory);
        font.extend_from_slice(&prefix);
        font.resize(directory, 0);
        file.read_exact_at(&mut font[HEADER_BYTES..], offset + HEADER_BYTES as u64)?;
        let mut kept = Vec::new();
        let mut end = directory as u64;
        for record in (HEADER_BYTES..directory).step_by(RECORD_BYTES) {
            let tag = word(&font, record).to_be_bytes();
            if !METADATA_TABLES.contains(&tag) {
                continue;
            }
            let table = word(&font, record + RECORD_OFFSET_AT);
            let length = word(&font, record + RECORD_LENGTH_AT);
            if u64::from(table) + u64::from(length) > len {
                font[record + RECORD_OFFSET_AT..record + RECORD_LENGTH_AT]
                    .copy_from_slice(&MISSING_TABLE.to_be_bytes());
                continue;
            }
            let length = if tag == POST_TABLE {
                length.min(POST_FIELDS_BYTES)
            } else {
                length
            };
            kept.push((record, table, length));
            end += u64::from(length);
        }
        if end > len + directory as u64 || end >= u64::from(MISSING_TABLE) {
            return Ok(Face::Oversized);
        }
        font.reserve_exact(usize::try_from(end).map_err(io::Error::other)? - directory);
        for (record, table, length) in kept {
            let start = font.len();
            font.resize(start + length as usize, 0);
            file.read_exact_at(&mut font[start..], u64::from(table))?;
            let placed = u32::try_from(start).map_err(io::Error::other)?;
            font[record + RECORD_OFFSET_AT..record + RECORD_LENGTH_AT]
                .copy_from_slice(&placed.to_be_bytes());
            font[record + RECORD_LENGTH_AT..record + RECORD_BYTES]
                .copy_from_slice(&length.to_be_bytes());
        }
        Ok(Face::Tables(font))
    }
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

/// Zeroes the line gap of each Japanese or Chinese face in the bytes read from a font file. epaint
/// counts the gap in a font's height and centers a fallback glyph on that height, so a large gap
/// (half an em in Hiragino Sans) lifts Japanese off the baseline of the text beside it. CSS leaves
/// the gap out when it centers a font in its `line-height`, and so does the cell height xterm
/// measures. Faces with Hangul keep theirs, so Korean text stays where it is.
pub(crate) fn drop_kanji_line_gaps(font: &mut [u8]) {
    use skrifa::MetadataProvider;
    let Ok(file) = skrifa::raw::FileRef::new(font) else {
        return;
    };
    let gaps = file
        .fonts()
        .flatten()
        .filter(|face| {
            let characters = face.charmap();
            characters.map(HANGUL_SAMPLE).is_none()
                && KANJI_SAMPLES
                    .into_iter()
                    .any(|sample| characters.map(sample).is_some())
        })
        .flat_map(|face| {
            let tables = face.table_directory().table_records();
            LINE_GAP_FIELDS.into_iter().filter_map(move |(tag, field)| {
                let table = tables
                    .iter()
                    .find(|table| table.tag().to_be_bytes() == tag)?;
                Some(usize::try_from(table.offset()).ok()? + field)
            })
        })
        .collect::<Vec<_>>();
    for gap in gaps {
        if let Some(bytes) = font.get_mut(gap..gap + size_of::<i16>()) {
            bytes.fill(0);
        }
    }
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
            "/tests/fixtures/fonts/NotoSansJP-Variable.ttf"
        );
        const KOREAN_FIXTURE: &str = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/fixtures/fonts/NotoSansKR-Variable.ttf"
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

    #[cfg(target_os = "macos")]
    const SFNT_RECORDS_AT: usize = 12;
    #[cfg(target_os = "macos")]
    const SFNT_RECORD_BYTES: usize = 16;
    #[cfg(target_os = "macos")]
    const RECORD_OFFSET_AT: usize = 8;
    #[cfg(target_os = "macos")]
    const RECORD_LENGTH_AT: usize = 12;

    #[cfg(target_os = "macos")]
    fn patched(font: &[u8], tag: &[u8; 4], field: usize, value: u32) -> Vec<u8> {
        let tables = usize::from(u16::from_be_bytes([font[4], font[5]]));
        let record = (0..tables)
            .map(|table| SFNT_RECORDS_AT + table * SFNT_RECORD_BYTES)
            .find(|record| font[*record..*record + 4] == *tag)
            .unwrap();
        let mut bytes = font.to_vec();
        bytes[record + field..record + field + 4].copy_from_slice(&value.to_be_bytes());
        bytes
    }

    #[cfg(target_os = "macos")]
    fn collection(font: &[u8], offsets: &[Option<u32>]) -> Vec<u8> {
        let header = SFNT_RECORDS_AT + offsets.len() * 4;
        let mut bytes = b"ttcf\x00\x01\x00\x00".to_vec();
        bytes.extend_from_slice(&u32::try_from(offsets.len()).unwrap().to_be_bytes());
        for offset in offsets {
            let offset = offset.unwrap_or(u32::try_from(header).unwrap());
            bytes.extend_from_slice(&offset.to_be_bytes());
        }
        bytes.extend_from_slice(font);
        let tables = usize::from(u16::from_be_bytes([font[4], font[5]]));
        for table in 0..tables {
            let at = header + SFNT_RECORDS_AT + table * SFNT_RECORD_BYTES + RECORD_OFFSET_AT;
            let value = u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
            bytes[at..at + 4]
                .copy_from_slice(&(value + u32::try_from(header).unwrap()).to_be_bytes());
        }
        bytes
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn system_fonts는_시작_글꼴_스캔이_fontdb_디렉터리_적재와_같은_face를_같은_순서와_경로_index로_db에_넣는다()
     {
        let defaults = FontDefinitions::default();
        let mut builtin: Vec<Vec<u8>> = Vec::new();
        for data in defaults.font_data.values() {
            let bytes = data.font.to_vec();
            if !builtin.contains(&bytes) {
                builtin.push(bytes);
            }
        }
        let font = &builtin[0];
        let root = std::env::temp_dir().join(format!(
            "taide-native-font-scan-{}",
            taide_model::ids::ProjectId::new()
        ));
        let nested = root.join("nested");
        std::fs::create_dir_all(&nested).unwrap();
        for (index, (bytes, extension)) in builtin
            .iter()
            .zip(["ttf", "TTF", "otf", "OTC", "ttc"].iter().cycle())
            .enumerate()
        {
            std::fs::write(root.join(format!("builtin-{index}.{extension}")), bytes).unwrap();
        }
        let beyond = u32::try_from(font.len() * 2).unwrap();
        let whole_file = u32::try_from(font.len()).unwrap();
        let oversized = patched(font, b"OS/2", RECORD_OFFSET_AT, 0);
        let files: [(&str, Vec<u8>); 11] = [
            (
                "collection.ttc",
                collection(font, &[None, Some(4), None, Some(beyond), None]),
            ),
            ("truncated.ttc", b"ttcf\x00\x01".to_vec()),
            ("tiny.ttf", b"\x00\x01".to_vec()),
            ("unknown.ttf", [b"wOFF".as_slice(), &font[4..]].concat()),
            (
                "records.ttf",
                b"\x00\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00".to_vec(),
            ),
            (
                "nameless.ttf",
                patched(font, b"name", RECORD_OFFSET_AT, u32::MAX - 1),
            ),
            (
                "short-post.ttf",
                patched(font, b"post", RECORD_LENGTH_AT, 8),
            ),
            (
                "oversized.ttf",
                patched(&oversized, b"OS/2", RECORD_LENGTH_AT, whole_file),
            ),
            ("notes.txt", font.clone()),
            ("nested/inner.otf", builtin[1].clone()),
            (
                "nested/collection.ttc",
                collection(&builtin[1], &[None, None]),
            ),
        ];
        for (name, bytes) in &files {
            std::fs::write(root.join(name), bytes).unwrap();
        }
        std::os::unix::fs::symlink(root.join("builtin-0.ttf"), root.join("link.ttf")).unwrap();
        std::os::unix::fs::symlink(&nested, root.join("linked")).unwrap();
        let mut expected = Database::new();
        expected.load_fonts_dir(&root);
        let actual = scanned(std::slice::from_ref(&root));
        std::fs::remove_dir_all(&root).unwrap();
        let faces = |database: &Database| {
            database
                .faces()
                .map(|face| {
                    let Source::File(path) = &face.source else {
                        panic!("scanned face is not file backed");
                    };
                    (
                        path.strip_prefix(&root).unwrap_or(path).to_owned(),
                        face.index,
                        face.families.clone(),
                        face.post_script_name.clone(),
                        face.style,
                        face.weight,
                        face.stretch,
                        face.monospaced,
                    )
                })
                .collect::<Vec<_>>()
        };
        let expected = faces(&expected);
        let collected = |name: &str| {
            expected
                .iter()
                .filter(|face| face.0 == Path::new(name))
                .map(|face| face.1)
                .collect::<Vec<_>>()
        };
        assert_eq!(collected("collection.ttc"), [0, 2, 4]);
        assert!(collected("short-post.ttf").len() == 1 && collected("nameless.ttf").is_empty());
        assert_eq!(collected("oversized.ttf"), [0]);
        assert!(expected.len() > builtin.len());
        assert_eq!(faces(&actual), expected);
    }
}
