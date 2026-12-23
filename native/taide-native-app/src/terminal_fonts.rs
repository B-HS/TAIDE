use std::borrow::Cow;
use std::fs::File;
use std::io::Read;
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use resvg::usvg::fontdb::{Database, Family, ID, Query, Source, Style, Weight};
use taide_model::error::{AppError, AppResult};
use taide_runtime::TaskSupervisor;
use tokio::sync::oneshot;

use crate::editor_fonts::Families;
use crate::system_fonts::{FONT_BYTES, FileKey, Ledger};

const TERMINAL_FAMILY: &str = "taide-terminal";
const BOLD_FAMILY: &str = "taide-terminal-bold";
const ITALIC_FAMILY: &str = "taide-terminal-italic";
const BOLD_ITALIC_FAMILY: &str = "taide-terminal-bold-italic";
pub(crate) const STYLES: [(bool, bool); 3] = [(true, false), (false, true), (true, true)];
const TOTAL_FONT_BYTES: usize = 128 * 1024 * 1024;
const FAMILY_BYTES: usize = 512;
const MONOSPACE_FALLBACKS: [&str; 3] = ["SFMono-Regular", "Menlo", "Apple SD Gothic Neo"];

pub(crate) fn fallback_names() -> impl Iterator<Item = &'static str> {
    MONOSPACE_FALLBACKS.into_iter()
}

pub(crate) fn family() -> FontFamily {
    FontFamily::Name(TERMINAL_FAMILY.into())
}

pub(crate) struct Prepared {
    pub definitions: FontDefinitions,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Requested {
    Default,
    Named(String),
    Invalid,
}

pub(crate) fn requested(family: Option<&str>) -> Requested {
    match family.filter(|name| !name.is_empty()) {
        None => Requested::Default,
        Some(name) if name.len() > FAMILY_BYTES || name.chars().any(char::is_control) => {
            Requested::Invalid
        }
        Some(name) => Requested::Named(name.into()),
    }
}

struct Pending {
    families: Families,
    cancelled: bool,
    reply: oneshot::Receiver<AppResult<Prepared>>,
}

pub(crate) type FontSource = Arc<dyn Fn() -> Arc<Database> + Send + Sync>;

pub(crate) struct Loader {
    attempted: Option<Families>,
    pending: Option<Pending>,
    source: FontSource,
}

impl Loader {
    pub fn new(families: Families) -> Self {
        Self::with_source(families, Arc::new(crate::system_fonts::database))
    }

    pub fn with_source(families: Families, source: FontSource) -> Self {
        Self {
            attempted: Some(families),
            pending: None,
            source,
        }
    }

    pub fn update(
        &mut self,
        families: Families,
        context: &egui::Context,
        tasks: &TaskSupervisor,
    ) -> Option<AppResult<Vec<String>>> {
        let mut completed = None;
        if let Some(pending) = &mut self.pending {
            let result = match pending.reply.try_recv() {
                Ok(result) => Some(result),
                Err(oneshot::error::TryRecvError::Empty) => None,
                Err(oneshot::error::TryRecvError::Closed) => Some(Err(AppError::Internal(
                    "native terminal font worker stopped".into(),
                ))),
            };
            if let Some(result) = result {
                if !pending.cancelled && pending.families == families {
                    completed = Some(result.map(|prepared| {
                        context.set_fonts(prepared.definitions);
                        context.request_repaint();
                        prepared.warnings
                    }));
                }
                self.pending = None;
            }
        }
        if self.pending.is_some() || self.attempted.as_ref() == Some(&families) {
            return completed;
        }
        self.attempted = Some(families.clone());
        let (sender, reply) = oneshot::channel();
        let requested = families.clone();
        let repaint = context.clone();
        let supervisor = tasks.clone();
        let source = self.source.clone();
        if !tasks.spawn_transient("native-terminal-font-request", async move {
            let result = supervisor
                .run_blocking_result("native-terminal-font-load", move || {
                    prepare_shown(&source(), &requested)
                })
                .await;
            drop(sender.send(result));
            repaint.request_repaint();
        }) {
            return Some(Err(AppError::Forbidden(
                "native terminal font worker is stopping".into(),
            )));
        }
        self.pending = Some(Pending {
            families,
            reply,
            cancelled: false,
        });
        completed
    }

    pub fn cancel(&mut self) {
        self.attempted = None;
        if let Some(pending) = &mut self.pending {
            pending.cancelled = true;
            if !matches!(
                pending.reply.try_recv(),
                Err(oneshot::error::TryRecvError::Empty)
            ) {
                self.pending = None;
            }
        }
    }
}

pub(crate) fn load(families: &Families) -> AppResult<Prepared> {
    prepare_shown(&crate::system_fonts::database(), families)
}

fn prepare_shown(database: &Database, families: &Families) -> AppResult<Prepared> {
    let prepared = prepare_requested(database, families)?;
    #[cfg(target_os = "macos")]
    let prepared = {
        let mut prepared = prepared;
        crate::emoji_glyphs::install(&mut prepared.definitions);
        prepared
    };
    Ok(prepared)
}

pub(crate) fn named(database: &Database, name: &str, weight: Weight) -> Option<ID> {
    if let Some(id) = database.query(&Query {
        families: &[Family::Name(name)],
        weight,
        ..Default::default()
    }) {
        return Some(id);
    }
    let face = database.faces().find(|face| {
        face.families
            .iter()
            .any(|family| family.0.eq_ignore_ascii_case(name))
    });
    if let Some(face) = face {
        return database.query(&Query {
            families: &[Family::Name(&face.families.first()?.0)],
            weight,
            ..Default::default()
        });
    }
    let face = database
        .faces()
        .find(|face| face.post_script_name.eq_ignore_ascii_case(name))?;
    if weight == Weight::NORMAL {
        return Some(face.id);
    }
    database.query(&Query {
        families: &[Family::Name(&face.families.first()?.0)],
        weight,
        ..Default::default()
    })
}

pub(crate) fn ui_monospace(database: &Database) -> Option<ID> {
    #[cfg(target_os = "macos")]
    const NAMES: [&str; 3] = ["SFMono-Regular", "SF Mono", "Menlo"];
    #[cfg(target_os = "windows")]
    const NAMES: [&str; 1] = ["Consolas"];
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    const NAMES: [&str; 2] = ["DejaVu Sans Mono", "Liberation Mono"];
    NAMES
        .iter()
        .find_map(|name| named(database, name, Weight::NORMAL))
}

pub(crate) fn prepare_requested(database: &Database, requested: &Families) -> AppResult<Prepared> {
    let languages = crate::system_fonts::languages(&requested.language, sys_locale::get_locales());
    let cjk = crate::system_fonts::cjk_fallbacks(database, &languages);
    let mut ledger = Ledger::default();
    let mut warnings = Vec::new();
    let mut selected = Vec::new();
    match &requested.terminal {
        Requested::Default => {}
        Requested::Invalid => {
            warnings.push("native terminal font family is invalid; using fallback fonts".into())
        }
        Requested::Named(name) => {
            if let Some(id) = named(database, name, Weight::NORMAL) {
                selected.push(id);
            } else {
                warnings.push(
                    "native terminal requested font is unavailable; using fallback fonts".into(),
                );
            }
        }
    }
    selected.extend(ui_monospace(database));
    selected.extend(fallback_names().filter_map(|name| named(database, name, Weight::NORMAL)));
    selected.extend(database.query(&Query {
        families: &[Family::Monospace],
        ..Default::default()
    }));
    selected.extend(
        cjk.iter()
            .filter_map(|name| named(database, name, Weight::NORMAL)),
    );
    let mut definitions = FontDefinitions::default();
    let mut chain = Vec::new();
    let mut loaded = Vec::new();
    let mut faces = Vec::new();
    let mut remaining = TOTAL_FONT_BYTES;
    for id in selected {
        if loaded.contains(&id) {
            continue;
        }
        loaded.push(id);
        match face_data(database, id, remaining, &ledger) {
            Ok(data) => {
                if !ledger.charge(&data, &mut remaining) {
                    return Err(invalid("native terminal fonts exceed their byte budget"));
                }
                let name = format!("{TERMINAL_FAMILY}/{}", chain.len());
                definitions.font_data.insert(name.clone(), Arc::new(data));
                faces.push((id, name.clone()));
                chain.push(name);
            }
            Err(_) => warnings
                .push("native terminal system font was refused; using fallback fonts".into()),
        }
    }
    let fallback = definitions
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    let regular: Vec<String> = faces.iter().map(|(_, name)| name.clone()).collect();
    let mut bold = regular.clone();
    let mut shared = faces.clone();
    for (is_bold, is_italic) in STYLES {
        let substitutes = if is_bold && is_italic {
            &bold
        } else {
            &regular
        };
        match styled_chain(
            database,
            &mut definitions,
            (&mut remaining, &mut ledger),
            (&faces, substitutes, &mut shared),
            (is_bold, is_italic),
        ) {
            Ok(Some(mut styled)) => {
                if is_bold && !is_italic {
                    bold.clone_from(&styled);
                }
                styled.extend(fallback.clone());
                definitions
                    .families
                    .insert(styled_family(is_bold, is_italic), styled);
            }
            Ok(None) => {}
            Err(_) => warnings
                .push("native terminal styled font was refused; using regular weight".into()),
        }
    }
    chain.extend(fallback);
    definitions.families.insert(family(), chain);
    let mut ui_remaining = crate::ui_fonts::UI_FONT_BYTES;
    warnings.extend(crate::ui_fonts::prepare(
        database,
        &mut definitions,
        (&mut ui_remaining, &mut ledger),
        &shared,
        &cjk,
    ));
    warnings.extend(crate::editor_fonts::prepare(
        database,
        &mut definitions,
        (&mut remaining, &mut ledger),
        &requested.editor,
        (&shared, &cjk),
    ));
    Ok(Prepared {
        definitions,
        warnings,
    })
}

fn invalid(message: &str) -> AppError {
    AppError::InvalidArgument(message.into())
}

pub(crate) fn styled_family(is_bold: bool, is_italic: bool) -> FontFamily {
    match (is_bold, is_italic) {
        (true, false) => FontFamily::Name(BOLD_FAMILY.into()),
        (false, true) => FontFamily::Name(ITALIC_FAMILY.into()),
        (true, true) => FontFamily::Name(BOLD_ITALIC_FAMILY.into()),
        (false, false) => family(),
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn is_terminal(shown: &FontFamily) -> bool {
    *shown == family()
        || STYLES
            .into_iter()
            .any(|(is_bold, is_italic)| *shown == styled_family(is_bold, is_italic))
}

fn styled_face(
    database: &Database,
    regular: ID,
    (is_bold, is_italic): (bool, bool),
) -> Option<(ID, bool)> {
    let face = database.face(regular)?;
    let name = face.families.first()?;
    let id = database.query(&Query {
        families: &[Family::Name(&name.0)],
        weight: if is_bold { Weight::BOLD } else { face.weight },
        stretch: face.stretch,
        style: if is_italic { Style::Italic } else { face.style },
    })?;
    let found = database.face(id)?;
    if is_italic && found.style == Style::Normal {
        return None;
    }
    Some((id, is_bold && found.weight.0 < Weight::SEMIBOLD.0))
}

fn styled_data(
    database: &Database,
    (id, is_instance): (ID, bool),
    is_italic: bool,
    (remaining, ledger): (usize, &Ledger),
) -> AppResult<Option<(FontData, bool)>> {
    let mut data = face_data(database, id, remaining, ledger)?;
    if !is_instance {
        return Ok(Some((data, false)));
    }
    if !crate::editor_fonts::has_weight_axis(&data) {
        return Ok(is_italic.then_some((data, false)));
    }
    data.tweak
        .coords
        .push(crate::editor_fonts::WEIGHT_AXIS, f32::from(Weight::BOLD.0));
    Ok(Some((data, true)))
}

fn is_static_styled(is_instance: bool, is_italic: bool, data: &FontData) -> bool {
    !is_instance || (is_italic && !crate::editor_fonts::has_weight_axis(data))
}

type StyledFaces<'a> = (&'a [(ID, String)], &'a [String], &'a mut Vec<(ID, String)>);

fn styled_chain(
    database: &Database,
    definitions: &mut FontDefinitions,
    (remaining, ledger): crate::system_fonts::Budget<'_>,
    (faces, substitutes, shared): StyledFaces<'_>,
    style: (bool, bool),
) -> AppResult<Option<Vec<String>>> {
    let FontFamily::Name(prefix) = styled_family(style.0, style.1) else {
        return Ok(None);
    };
    let mut chain: Vec<String> = Vec::new();
    let mut refused = None;
    for ((regular, _), substitute) in faces.iter().zip(substitutes) {
        let styled = format!("{prefix}/{}", chain.len());
        let Some((id, is_instance)) = styled_face(database, *regular, style) else {
            chain.push(substitute.clone());
            continue;
        };
        let reused = shared
            .iter()
            .find(|(loaded, _)| *loaded == id)
            .and_then(|(_, name)| definitions.font_data.get(name).cloned())
            .filter(|data| is_static_styled(is_instance, style.1, data));
        if let Some(data) = reused {
            definitions.font_data.insert(styled.clone(), data);
            chain.push(styled);
            continue;
        }
        let loaded = styled_data(database, (id, is_instance), style.1, (*remaining, ledger))
            .unwrap_or_else(|error| {
                refused.get_or_insert(error);
                None
            });
        let budgeted = loaded.filter(|(data, _)| ledger.charge(data, remaining));
        let Some((data, is_weight_instance)) = budgeted else {
            chain.push(substitute.clone());
            continue;
        };
        definitions.font_data.insert(styled.clone(), Arc::new(data));
        if !is_weight_instance {
            shared.push((id, styled.clone()));
        }
        chain.push(styled);
    }
    if !chain.iter().any(|name| is_styled_name(&prefix, name)) {
        return refused.map_or(Ok(None), Err);
    }
    Ok(Some(chain))
}

fn is_styled_name(prefix: &str, name: &str) -> bool {
    name.strip_prefix(prefix)
        .is_some_and(|rest| rest.starts_with('/'))
}

pub(crate) fn is_styled_glyph(
    definitions: &FontDefinitions,
    family: &FontFamily,
    glyph: char,
) -> bool {
    use skrifa::MetadataProvider;
    let FontFamily::Name(prefix) = family else {
        return false;
    };
    definitions
        .families
        .get(family)
        .into_iter()
        .flatten()
        .find(|name| {
            definitions.font_data.get(*name).is_some_and(|data| {
                skrifa::FontRef::from_index(&data.font, data.index).is_ok_and(|face| {
                    face.charmap()
                        .map(glyph)
                        .is_some_and(|id| id != skrifa::GlyphId::NOTDEF)
                })
            })
        })
        .is_some_and(|name| is_styled_name(prefix, name))
}

pub(crate) fn face_data(
    database: &Database,
    id: ID,
    remaining: usize,
    ledger: &Ledger,
) -> AppResult<FontData> {
    let (source, index) = database
        .face_source(id)
        .ok_or_else(|| invalid("native terminal font face is unavailable"))?;
    let font = match source {
        Source::File(path) => {
            #[cfg(unix)]
            let mut file = {
                use rustix::fs::{Mode, OFlags};
                File::from(
                    rustix::fs::open(
                        &path,
                        OFlags::RDONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW | OFlags::CLOEXEC,
                        Mode::empty(),
                    )
                    .map_err(std::io::Error::from)?,
                )
            };
            #[cfg(not(unix))]
            let mut file = File::open(&path)?;
            let metadata = file.metadata()?;
            let size = usize::try_from(metadata.len())
                .map_err(|_| invalid("native terminal font size is invalid"))?;
            let key = FileKey::new(&path, &metadata);
            let shared = crate::system_fonts::shared_file(&key);
            let limit = if shared.is_some_and(|bytes| ledger.is_charged(bytes)) {
                FONT_BYTES
            } else {
                remaining.min(FONT_BYTES)
            };
            if !metadata.is_file() || size == 0 || size > limit {
                return Err(invalid("native terminal font exceeds its byte budget"));
            }
            match shared {
                Some(bytes) => Cow::Borrowed(bytes),
                None => {
                    let mut bytes = vec![0; size];
                    file.read_exact(&mut bytes)?;
                    let mut extra = [0];
                    if file.read(&mut extra)? != 0 {
                        return Err(invalid("native terminal font changed during read"));
                    }
                    allocated(&bytes, limit)?;
                    crate::system_fonts::drop_kanji_line_gaps(&mut bytes);
                    crate::system_fonts::share_file(key, bytes)
                }
            }
        }
        Source::Binary(data) => {
            let limit = remaining.min(FONT_BYTES);
            let data = data.as_ref().as_ref();
            if data.is_empty() || data.len() > limit {
                return Err(invalid("native terminal font exceeds its byte budget"));
            }
            let mut bytes = data.to_vec();
            allocated(&bytes, limit)?;
            crate::system_fonts::drop_kanji_line_gaps(&mut bytes);
            Cow::Owned(bytes)
        }
    };
    skrifa::FontRef::from_index(&font, index)
        .map_err(|_| invalid("native terminal font data is invalid"))?;
    Ok(FontData {
        font,
        index,
        tweak: Default::default(),
    })
}

fn allocated(bytes: &Vec<u8>, limit: usize) -> AppResult<()> {
    if bytes.capacity() > limit {
        return Err(invalid(
            "native terminal font allocation exceeds its byte budget",
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use skrifa::MetadataProvider;

    const FONT_SIZE: f32 = 13.0;
    const TTC_HEADER_BYTES: usize = 20;
    const TTC_FIXED_HEADER_BYTES: usize = 12;
    const TTC_FACES: usize = 2;
    const TTF_HEADER_BYTES: usize = 12;
    const TABLE_RECORD_BYTES: usize = 16;
    const TABLE_OFFSET_BYTES: usize = 8;
    const COUNT_BYTES: usize = 4;

    fn families(family: Option<&str>) -> Families {
        Families {
            terminal: requested(family),
            editor: Requested::Default,
            language: taide_model::settings::DEFAULT_LANGUAGE.into(),
        }
    }

    fn prepare(database: &Database, family: Option<&str>) -> AppResult<Prepared> {
        prepare_requested(database, &families(family))
    }

    fn read(database: &Database, id: ID, remaining: usize) -> AppResult<FontData> {
        face_data(database, id, remaining, &Ledger::default())
    }

    fn terminal_warnings(warnings: &[String]) -> Vec<&str> {
        warnings
            .iter()
            .map(String::as_str)
            .filter(|warning| *warning != "native system UI font is unavailable; using font stack")
            .collect()
    }

    fn collection(font: &[u8]) -> Vec<u8> {
        padded_collection(font, TTC_FACES, TTC_HEADER_BYTES + font.len())
    }

    fn padded_collection(font: &[u8], faces: usize, size: usize) -> Vec<u8> {
        let header = TTC_FIXED_HEADER_BYTES + faces * COUNT_BYTES;
        let mut bytes = b"ttcf\x00\x01\x00\x00".to_vec();
        bytes.extend_from_slice(&(faces as u32).to_be_bytes());
        for _ in 0..faces {
            bytes.extend_from_slice(&(header as u32).to_be_bytes());
        }
        bytes.extend_from_slice(font);
        let tables = u16::from_be_bytes([font[COUNT_BYTES], font[COUNT_BYTES + 1]]);
        for table in 0..usize::from(tables) {
            let offset =
                header + TTF_HEADER_BYTES + table * TABLE_RECORD_BYTES + TABLE_OFFSET_BYTES;
            let value = u32::from_be_bytes(bytes[offset..offset + COUNT_BYTES].try_into().unwrap());
            bytes[offset..offset + COUNT_BYTES]
                .copy_from_slice(&(value + header as u32).to_be_bytes());
        }
        bytes.resize(size, 0);
        bytes
    }

    fn frame(context: &egui::Context) {
        let mut output = context.run_ui(Default::default(), |ui| {
            let font = egui::FontId::new(FONT_SIZE, family());
            ui.fonts(|fonts| {
                let definitions = fonts.definitions();
                let data = &definitions.font_data[&definitions.families[&family()][0]];
                let face = skrifa::FontRef::from_index(&data.font, data.index).unwrap();
                assert!(
                    "Mtest"
                        .chars()
                        .all(|glyph| face.charmap().map(glyph).is_some())
                );
            });
            let galley = ui.fonts_mut(|fonts| {
                fonts.layout_no_wrap("Mtest".into(), font, egui::Color32::WHITE)
            });
            assert!(
                galley
                    .rows
                    .iter()
                    .any(|row| !row.row.visuals.mesh.indices.is_empty())
            );
            ui.painter()
                .galley(ui.cursor().min, galley, egui::Color32::WHITE);
        });
        output.textures_delta.clear();
    }

    #[tokio::test]
    async fn terminal_fonts는_합성_binary_file_ttc_상한_fallback과_오래된_reply를_보존한다() {
        let defaults = FontDefinitions::default();
        let builtin = &defaults.font_data[&defaults.families[&FontFamily::Monospace][0]];
        let font_bytes = builtin.font.to_vec();
        let mut database = Database::new();
        database.load_font_data(font_bytes.clone());
        let face = database.faces().next().unwrap().clone();
        let name = face.families[0].0.clone();
        assert_eq!(
            named(&database, &name.to_lowercase(), Weight::NORMAL),
            Some(face.id)
        );
        assert_eq!(
            named(&database, &face.post_script_name, Weight::NORMAL),
            Some(face.id)
        );
        assert!(read(&database, face.id, font_bytes.len() - 1).is_err());
        let prepared = prepare(&database, Some(&name)).unwrap();
        assert!(terminal_warnings(&prepared.warnings).is_empty());
        assert_eq!(
            prepared.definitions.families[&FontFamily::Monospace],
            defaults.families[&FontFamily::Monospace]
        );
        assert_eq!(
            prepared.definitions.families[&FontFamily::Proportional],
            defaults.families[&FontFamily::Proportional]
        );
        assert_eq!(prepared.definitions.font_data["taide-terminal/0"].index, 0);
        let context = egui::Context::default();
        context.set_fonts(prepared.definitions);
        frame(&context);

        let mut ttc = Database::new();
        ttc.load_font_data(collection(&font_bytes));
        assert_eq!(ttc.faces().count(), 2);
        let mut second = ttc.faces().find(|face| face.index == 1).unwrap().clone();
        second.families[0].0 = "Synthetic TTC".into();
        let second_id = ttc.push_face_info(second.clone());
        let prepared = prepare(&ttc, Some("Synthetic TTC")).unwrap();
        assert!(terminal_warnings(&prepared.warnings).is_empty());
        assert_eq!(prepared.definitions.font_data["taide-terminal/0"].index, 1);
        context.set_fonts(prepared.definitions);
        frame(&context);
        let mut invalid_index = second.clone();
        invalid_index.index = u32::MAX;
        let id = ttc.push_face_info(invalid_index);
        assert!(read(&ttc, id, TOTAL_FONT_BYTES).is_err());
        let mut invalid_bytes = second;
        invalid_bytes.index = 0;
        invalid_bytes.source = Source::Binary(Arc::new(vec![0]));
        let id = ttc.push_face_info(invalid_bytes);
        assert!(read(&ttc, id, TOTAL_FONT_BYTES).is_err());
        assert_eq!(read(&ttc, second_id, TOTAL_FONT_BYTES).unwrap().index, 1);

        let path = std::env::temp_dir().join(format!(
            "taide-native-font-{}.ttf",
            taide_model::ids::ProjectId::new()
        ));
        std::fs::write(&path, &font_bytes).unwrap();
        let mut file_face = face.clone();
        file_face.source = Source::File(path.clone());
        let id = database.push_face_info(file_face);
        assert_eq!(
            read(&database, id, font_bytes.len()).unwrap().font.as_ref(),
            font_bytes
        );
        assert!(read(&database, id, font_bytes.len() - 1).is_err());
        std::fs::write(&path, [0]).unwrap();
        assert!(read(&database, id, TOTAL_FONT_BYTES).is_err());
        std::fs::remove_file(path).unwrap();

        let empty = Database::new();
        let missing = prepare(&empty, Some("Synthetic missing font")).unwrap();
        assert_eq!(terminal_warnings(&missing.warnings).len(), 1);
        assert_eq!(
            missing.definitions.families[&family()],
            defaults.families[&FontFamily::Monospace]
        );
        assert_eq!(
            terminal_warnings(
                &prepare(&empty, Some(&"x".repeat(FAMILY_BYTES + 1)))
                    .unwrap()
                    .warnings
            )
            .len(),
            1
        );
        assert_eq!(
            terminal_warnings(&prepare(&empty, Some("invalid\nfont")).unwrap().warnings).len(),
            1
        );

        let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
        let mut loader = Loader::new(families(Some(&name)));
        let (sender, reply) = oneshot::channel();
        loader.pending = Some(Pending {
            families: families(Some(&name)),
            reply,
            cancelled: false,
        });
        assert!(sender.send(prepare(&database, Some(&name))).is_ok());
        assert!(
            terminal_warnings(
                &loader
                    .update(families(Some(&name)), &context, &tasks)
                    .unwrap()
                    .unwrap()
            )
            .is_empty()
        );
        frame(&context);
        assert_eq!(
            context.fonts(|fonts| fonts.definitions().font_data["taide-terminal/0"].index),
            0
        );
        let (sender, reply) = oneshot::channel();
        loader.pending = Some(Pending {
            families: families(Some(&name)),
            reply,
            cancelled: false,
        });
        loader.cancel();
        assert!(loader.pending.as_ref().unwrap().cancelled);
        tasks.stop_all();
        assert!(sender.send(prepare(&ttc, Some("Synthetic TTC"))).is_ok());
        assert!(
            loader
                .update(families(Some(&name)), &context, &tasks)
                .unwrap()
                .is_err()
        );
        frame(&context);
        assert_eq!(
            context.fonts(|fonts| fonts.definitions().font_data["taide-terminal/0"].index),
            0
        );
        assert!(loader.pending.is_none());
        assert!(
            loader
                .update(families(Some(&name)), &context, &tasks)
                .is_none()
        );
        tasks.shutdown().await;
        assert_eq!(tasks.tracked_count(), 0);
    }

    fn styled_face(
        database: &mut Database,
        font: &[u8],
        padding: usize,
        (family, weight, style): (&str, Weight, Style),
    ) -> ID {
        let mut bytes = font.to_vec();
        bytes.resize(font.len() + padding, 0);
        let loaded = database.load_font_source(Source::Binary(Arc::new(bytes)));
        let mut info = database.face(loaded[0]).unwrap().clone();
        database.remove_face(loaded[0]);
        info.families[0].0 = family.into();
        info.post_script_name = format!("{family}-{padding}");
        info.weight = weight;
        info.style = style;
        database.push_face_info(info)
    }

    #[test]
    fn terminal_fonts는_첫_face의_굵은_기울임_굵은기울임_face를_스타일별_패밀리로_등록하고_없는_스타일은_등록하지_않는다()
     {
        const FAMILY: &str = "Synthetic Terminal";
        const FACES: [(Weight, Style); 4] = [
            (Weight::NORMAL, Style::Normal),
            (Weight::BOLD, Style::Normal),
            (Weight::NORMAL, Style::Italic),
            (Weight::BOLD, Style::Italic),
        ];
        let defaults = FontDefinitions::default();
        let font = defaults.font_data[&defaults.families[&FontFamily::Monospace][0]]
            .font
            .to_vec();
        let mut database = Database::new();
        for (padding, (weight, style)) in FACES.into_iter().enumerate() {
            styled_face(&mut database, &font, padding, (FAMILY, weight, style));
        }
        let prepared = prepare(&database, Some(FAMILY)).unwrap();
        assert!(terminal_warnings(&prepared.warnings).is_empty());
        let first_padding = |family: &FontFamily| {
            let definitions = &prepared.definitions;
            definitions.font_data[&definitions.families[family][0]]
                .font
                .len()
                - font.len()
        };
        assert_eq!(first_padding(&family()), 0);
        for (padding, (is_bold, is_italic)) in (1..FACES.len()).zip(STYLES) {
            assert_eq!(
                first_padding(&styled_family(is_bold, is_italic)),
                padding,
                "bold={is_bold} italic={is_italic}"
            );
        }
        let context = egui::Context::default();
        context.set_fonts(prepared.definitions);
        frame(&context);

        let mut regular_only = Database::new();
        styled_face(
            &mut regular_only,
            &font,
            0,
            (FAMILY, Weight::NORMAL, Style::Normal),
        );
        let prepared = prepare(&regular_only, Some(FAMILY)).unwrap();
        assert!(terminal_warnings(&prepared.warnings).is_empty());
        for (is_bold, is_italic) in STYLES {
            assert!(
                !prepared
                    .definitions
                    .families
                    .contains_key(&styled_family(is_bold, is_italic)),
                "bold={is_bold} italic={is_italic}"
            );
        }
    }

    #[test]
    fn terminal_fonts는_굵은기울임_face가_없으면_css_글꼴_매칭처럼_굵은기울임_자리를_기울임_face로_채운다()
     {
        const FAMILY: &str = "Synthetic Terminal";
        const FACES: [(Weight, Style); 3] = [
            (Weight::NORMAL, Style::Normal),
            (Weight::BOLD, Style::Normal),
            (Weight::NORMAL, Style::Italic),
        ];
        const ITALIC_PADDING: usize = 2;
        let defaults = FontDefinitions::default();
        let font = defaults.font_data[&defaults.families[&FontFamily::Monospace][0]]
            .font
            .to_vec();
        let mut database = Database::new();
        for (padding, (weight, style)) in FACES.into_iter().enumerate() {
            styled_face(&mut database, &font, padding, (FAMILY, weight, style));
        }
        let definitions = prepare(&database, Some(FAMILY)).unwrap().definitions;
        let first =
            |shown: &FontFamily| definitions.font_data[&definitions.families[shown][0]].clone();
        let bold_italic = first(&styled_family(true, true));

        assert_eq!(bold_italic.font.len() - font.len(), ITALIC_PADDING);
        assert!(Arc::ptr_eq(
            &bold_italic,
            &first(&styled_family(false, true))
        ));
        assert!(is_styled_glyph(
            &definitions,
            &styled_family(true, true),
            'M'
        ));
    }

    #[test]
    fn terminal_fonts는_이미_적재한_정적_face를_스타일_패밀리와_편집기_bold에서_다시_읽지_않고_공유한다()
     {
        const FAMILY: &str = "Synthetic Terminal";
        const BOLD_ONLY: &str = "Synthetic Bold Only";
        let defaults = FontDefinitions::default();
        let font = defaults.font_data[&defaults.families[&FontFamily::Monospace][0]]
            .font
            .to_vec();
        let mut database = Database::new();
        styled_face(
            &mut database,
            &font,
            0,
            (FAMILY, Weight::NORMAL, Style::Normal),
        );
        styled_face(
            &mut database,
            &font,
            1,
            (FAMILY, Weight::BOLD, Style::Normal),
        );
        styled_face(
            &mut database,
            &font,
            2,
            (BOLD_ONLY, Weight::BOLD, Style::Normal),
        );
        let first = |definitions: &FontDefinitions, shown: &FontFamily| {
            definitions.font_data[&definitions.families[shown][0]].clone()
        };
        let editor_bold =
            FontFamily::Name(taide_native_ui::font_families::EDITOR_BOLD_FAMILY.into());
        let definitions = prepare_requested(
            &database,
            &Families {
                editor: requested(Some(FAMILY)),
                ..families(Some(FAMILY))
            },
        )
        .unwrap()
        .definitions;
        let terminal_bold = first(&definitions, &styled_family(true, false));
        assert_eq!(terminal_bold.font.len() - font.len(), 1);
        assert!(Arc::ptr_eq(
            &terminal_bold,
            &first(&definitions, &editor_bold)
        ));
        let definitions = prepare(&database, Some(BOLD_ONLY)).unwrap().definitions;
        let regular = first(&definitions, &family());
        assert_eq!(regular.font.len() - font.len(), 2);
        assert!(Arc::ptr_eq(
            &regular,
            &first(&definitions, &styled_family(true, false))
        ));
    }

    #[test]
    fn terminal_fonts는_터미널_글꼴이_공유_예산을_다_써도_ui_굵기_family를_ui_예산으로_적재한다() {
        use taide_native_ui::font_families::{BOLD_FAMILY, MEDIUM_FAMILY, SEMIBOLD_FAMILY};
        const FAMILY: &str = "Synthetic Terminal";
        const SANS: &str = "Synthetic Sans";
        const UI_WEIGHTS: [u16; 4] = [400, 500, 600, 700];
        let defaults = FontDefinitions::default();
        let builtin = |family: &FontFamily| {
            defaults.font_data[&defaults.families[family][0]]
                .font
                .to_vec()
        };
        let mut padded = builtin(&FontFamily::Monospace);
        padded.resize(FONT_BYTES, 0);
        let mut database = Database::new();
        let loaded = database.load_font_source(Source::Binary(Arc::new(padded)));
        let mut terminal = database.face(loaded[0]).unwrap().clone();
        database.remove_face(loaded[0]);
        terminal.families[0].0 = FAMILY.into();
        database.push_face_info(terminal.clone());
        terminal.weight = Weight::BOLD;
        terminal.post_script_name = format!("{FAMILY}-Bold");
        database.push_face_info(terminal);
        let loaded =
            database.load_font_source(Source::Binary(Arc::new(builtin(&FontFamily::Proportional))));
        let mut sans = database.face(loaded[0]).unwrap().clone();
        database.remove_face(loaded[0]);
        sans.families[0].0 = SANS.into();
        for weight in UI_WEIGHTS {
            sans.weight = Weight(weight);
            sans.post_script_name = format!("{SANS}-{weight}");
            database.push_face_info(sans.clone());
        }
        database.set_sans_serif_family(SANS);
        let prepared = prepare(&database, Some(FAMILY)).unwrap();
        let definitions = &prepared.definitions;
        for shown in [family(), styled_family(true, false)] {
            assert_eq!(
                definitions.font_data[&definitions.families[&shown][0]]
                    .font
                    .len(),
                FONT_BYTES
            );
        }
        for (weight, shown) in UI_WEIGHTS.into_iter().zip([
            FontFamily::Proportional,
            FontFamily::Name(MEDIUM_FAMILY.into()),
            FontFamily::Name(SEMIBOLD_FAMILY.into()),
            FontFamily::Name(BOLD_FAMILY.into()),
        ]) {
            assert!(
                definitions.families[&shown][0].starts_with(&format!("taide-ui/sans/{weight}/")),
                "{shown:?}"
            );
        }
    }

    #[test]
    fn terminal_fonts는_같은_글꼴_파일의_보통_굵은_기울임_face가_한_버퍼를_함께_쓰고_예산을_파일당_한_번만_줄인다()
     {
        const FAMILY: &str = "Synthetic Collection";
        const FACES: [(Weight, Style); 3] = [
            (Weight::NORMAL, Style::Normal),
            (Weight::BOLD, Style::Normal),
            (Weight::NORMAL, Style::Italic),
        ];
        const FILE_BYTES: usize = 48 * 1024 * 1024;
        assert!(FILE_BYTES * FACES.len() > TOTAL_FONT_BYTES && FILE_BYTES <= FONT_BYTES);
        let defaults = FontDefinitions::default();
        let font = defaults.font_data[&defaults.families[&FontFamily::Monospace][0]]
            .font
            .to_vec();
        let path = std::env::temp_dir().join(format!(
            "taide-native-font-collection-{}.ttc",
            taide_model::ids::ProjectId::new()
        ));
        std::fs::write(&path, padded_collection(&font, FACES.len(), FILE_BYTES)).unwrap();
        let mut database = Database::new();
        let loaded = database.load_font_source(Source::File(path.clone()));
        assert_eq!(loaded.len(), FACES.len());
        for (id, (weight, style)) in loaded.into_iter().zip(FACES) {
            let mut info = database.face(id).unwrap().clone();
            database.remove_face(id);
            info.families[0].0 = FAMILY.into();
            info.post_script_name = format!("{FAMILY}-{}-{style:?}", weight.0);
            info.weight = weight;
            info.style = style;
            database.push_face_info(info);
        }
        let prepared = prepare(&database, Some(FAMILY)).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert!(
            terminal_warnings(&prepared.warnings).is_empty(),
            "{:?}",
            prepared.warnings
        );
        let definitions = &prepared.definitions;
        let first =
            |shown: &FontFamily| definitions.font_data[&definitions.families[shown][0]].clone();
        let faces = [
            first(&family()),
            first(&styled_family(true, false)),
            first(&styled_family(false, true)),
        ];
        assert_eq!(faces.each_ref().map(|data| data.index), [0, 1, 2]);
        for data in &faces {
            assert_eq!(data.font.len(), FILE_BYTES);
            assert!(std::ptr::eq(data.font.as_ptr(), faces[0].font.as_ptr()));
        }
        assert!(matches!(faces[0].font, std::borrow::Cow::Borrowed(_)));
    }
}
