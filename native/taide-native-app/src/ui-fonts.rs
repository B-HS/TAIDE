use std::sync::Arc;

use eframe::egui::{FontData, FontDefinitions, FontFamily};
#[cfg(target_os = "macos")]
use objc2::rc::Retained;
#[cfg(target_os = "macos")]
use objc2_app_kit::NSFont;
use resvg::usvg::fontdb::{Database, Family, ID, Query, Weight};
#[cfg(target_os = "macos")]
use taide_model::error::{AppError, AppResult};

use crate::system_fonts::{Budget, Ledger};

pub(crate) use taide_native_ui::font_families::medium;
use taide_native_ui::font_families::{
    BOLD_FAMILY, CODE_BOLD_FAMILY, CODE_SEMIBOLD_FAMILY, MEDIUM_FAMILY, SEMIBOLD_FAMILY,
};
const MEDIUM_WEIGHT: u16 = 500;
const CODICON_FONT: &[u8] = include_bytes!("../assets/codicons/codicon.ttf");
const CODE_FONT_STACK: [&str; 6] = [
    "SFMono-Regular",
    "Menlo",
    "Monaco",
    "Consolas",
    "Liberation Mono",
    "Courier New",
];
const UI_FONT_STACK: [&str; 5] = [
    "Segoe UI",
    "Roboto",
    "Helvetica Neue",
    "Arial",
    "Noto Sans KR",
];
#[cfg(target_os = "macos")]
const SYSTEM_FONT_SIZE: f64 = 12.0;
#[cfg(target_os = "macos")]
const FONT_HEAD_BYTES: usize = 54;
pub(crate) const UI_FONT_BYTES: usize = 64 * 1024 * 1024;

type SystemFace<'a> = dyn Fn(&Database, Weight, (usize, &Ledger), bool) -> Option<FontData> + 'a;

struct Loaded {
    id: ID,
    instance: Option<Weight>,
    name: String,
}

pub(crate) fn prepare(
    database: &Database,
    definitions: &mut FontDefinitions,
    budget: Budget<'_>,
    shared: &[(ID, String)],
    cjk: &[String],
) -> Vec<String> {
    #[cfg(target_os = "macos")]
    let system: &SystemFace<'_> = &|database, weight, budget, is_monospace| {
        let font = system_font(weight, is_monospace)?;
        system_face(database, &font, budget, is_monospace).ok()
    };
    #[cfg(not(target_os = "macos"))]
    let system: &SystemFace<'_> = &|_, _, _, _| None;
    prepare_with(database, definitions, budget, (shared, cjk), system)
}

fn face_name(is_monospace: bool, weight: Weight, index: usize) -> String {
    let role = if is_monospace { "mono" } else { "sans" };
    format!("taide-ui/{role}/{}/{index}", weight.0)
}

fn reused(loaded: &[Loaded], id: ID, weight: Weight) -> Option<String> {
    loaded
        .iter()
        .find(|face| face.id == id && face.instance.is_none_or(|instance| instance == weight))
        .map(|face| face.name.clone())
}

fn nearest(database: &Database, loaded: &[Loaded], id: ID, weight: Weight) -> Option<String> {
    let family = &database.face(id)?.families.first()?.0;
    loaded
        .iter()
        .filter_map(|face| {
            let info = database.face(face.id)?;
            (info.families.first()?.0 == *family).then(|| {
                (
                    face.instance.unwrap_or(info.weight).0.abs_diff(weight.0),
                    face,
                )
            })
        })
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, face)| face.name.clone())
}

fn budgeted(
    definitions: &mut FontDefinitions,
    (remaining, ledger): Budget<'_>,
    name: &str,
    data: FontData,
    warnings: &mut Vec<String>,
) -> bool {
    if !ledger.charge(&data, remaining) {
        warnings.push("native UI fonts exceed their byte budget; using fallback fonts".into());
        return false;
    }
    definitions.font_data.insert(name.into(), Arc::new(data));
    true
}

fn load(
    database: &Database,
    definitions: &mut FontDefinitions,
    (remaining, ledger): Budget<'_>,
    loaded: &mut Vec<Loaded>,
    (id, weight, name): (ID, Weight, String),
    warnings: &mut Vec<String>,
) -> Option<String> {
    let Ok(mut data) = crate::terminal_fonts::face_data(database, id, *remaining, ledger) else {
        warnings.push("native UI font was refused; using fallback fonts".into());
        return None;
    };
    let is_variable = crate::editor_fonts::has_weight_axis(&data);
    if is_variable {
        data.tweak
            .coords
            .push(crate::editor_fonts::WEIGHT_AXIS, f32::from(weight.0));
    }
    if !budgeted(definitions, (remaining, ledger), &name, data, warnings) {
        return None;
    }
    loaded.push(Loaded {
        id,
        instance: is_variable.then_some(weight),
        name: name.clone(),
    });
    Some(name)
}

fn prepare_with(
    database: &Database,
    definitions: &mut FontDefinitions,
    (remaining, ledger): Budget<'_>,
    (shared, cjk): (&[(ID, String)], &[String]),
    system: &SystemFace<'_>,
) -> Vec<String> {
    let mut warnings = Vec::new();
    if let Some(next) = remaining.checked_sub(CODICON_FONT.len()) {
        *remaining = next;
        let name = taide_native_ui::editor_find_widget::ICON_FAMILY;
        definitions
            .font_data
            .insert(name.into(), Arc::new(FontData::from_static(CODICON_FONT)));
        definitions
            .families
            .insert(FontFamily::Name(name.into()), vec![name.into()]);
    } else {
        definitions.families.insert(
            FontFamily::Name(taide_native_ui::editor_find_widget::ICON_FAMILY.into()),
            definitions.families[&FontFamily::Proportional].clone(),
        );
        warnings.push("native find icons exceed their font byte budget".into());
    }
    let mut loaded: Vec<Loaded> = shared
        .iter()
        .filter(|(_, name)| {
            definitions
                .font_data
                .get(name)
                .is_some_and(|data| !crate::editor_fonts::has_weight_axis(data))
        })
        .map(|(id, name)| Loaded {
            id: *id,
            instance: None,
            name: name.clone(),
        })
        .collect();
    let mut chains = Vec::new();
    for (weight, family, is_monospace) in [
        (Weight::NORMAL, FontFamily::Proportional, false),
        (
            Weight(MEDIUM_WEIGHT),
            FontFamily::Name(MEDIUM_FAMILY.into()),
            false,
        ),
        (
            Weight::SEMIBOLD,
            FontFamily::Name(SEMIBOLD_FAMILY.into()),
            false,
        ),
        (Weight::BOLD, FontFamily::Name(BOLD_FAMILY.into()), false),
        (Weight::NORMAL, FontFamily::Monospace, true),
        (
            Weight::SEMIBOLD,
            FontFamily::Name(CODE_SEMIBOLD_FAMILY.into()),
            true,
        ),
        (
            Weight::BOLD,
            FontFamily::Name(CODE_BOLD_FAMILY.into()),
            true,
        ),
    ] {
        let mut chain = Vec::new();
        if let Some(data) = system(database, weight, (*remaining, ledger), is_monospace) {
            let name = face_name(is_monospace, weight, chain.len());
            if budgeted(
                definitions,
                (&mut *remaining, &mut *ledger),
                &name,
                data,
                &mut warnings,
            ) {
                chain.push(name);
            }
        } else if cfg!(target_os = "macos") {
            warnings.push("native system UI font is unavailable; using font stack".into());
        }
        let stack: &[&str] = if is_monospace {
            &CODE_FONT_STACK
        } else {
            &UI_FONT_STACK
        };
        let generic = database.query(&Query {
            families: &[if is_monospace {
                Family::Monospace
            } else {
                Family::SansSerif
            }],
            weight,
            ..Default::default()
        });
        let selected = stack
            .iter()
            .filter_map(|name| crate::terminal_fonts::named(database, name, weight))
            .chain(generic);
        for id in selected {
            let name = face_name(is_monospace, weight, chain.len());
            let face = reused(&loaded, id, weight).or_else(|| {
                load(
                    database,
                    definitions,
                    (&mut *remaining, &mut *ledger),
                    &mut loaded,
                    (id, weight, name),
                    &mut warnings,
                )
            });
            if let Some(face) = face
                && !chain.contains(&face)
            {
                chain.push(face);
            }
        }
        chains.push((family, weight, is_monospace, chain));
    }
    for (_, weight, is_monospace, chain) in &mut chains {
        let fallbacks = cjk
            .iter()
            .filter_map(|name| crate::terminal_fonts::named(database, name, *weight));
        for id in fallbacks {
            let name = face_name(*is_monospace, *weight, chain.len());
            let face = reused(&loaded, id, *weight)
                .or_else(|| {
                    crate::system_fonts::is_charged_face(database, id, ledger)
                        .then(|| {
                            load(
                                database,
                                definitions,
                                (&mut *remaining, &mut *ledger),
                                &mut loaded,
                                (id, *weight, name.clone()),
                                &mut warnings,
                            )
                        })
                        .flatten()
                })
                .or_else(|| nearest(database, &loaded, id, *weight))
                .or_else(|| {
                    load(
                        database,
                        definitions,
                        (&mut *remaining, &mut *ledger),
                        &mut loaded,
                        (id, *weight, name),
                        &mut warnings,
                    )
                });
            if let Some(face) = face
                && !chain.contains(&face)
            {
                chain.push(face);
            }
        }
    }
    for (family, _, is_monospace, mut chain) in chains {
        let fallback_family = if is_monospace {
            FontFamily::Monospace
        } else {
            FontFamily::Proportional
        };
        for name in &definitions.families[&fallback_family] {
            if !chain.contains(name) {
                chain.push(name.clone());
            }
        }
        definitions.families.insert(family, chain);
    }
    warnings
}

#[cfg(target_os = "macos")]
fn system_font(weight: Weight, is_monospace: bool) -> Option<Retained<NSFont>> {
    use objc2_app_kit::{
        NSFontWeightBold, NSFontWeightMedium, NSFontWeightRegular, NSFontWeightSemibold,
    };

    let weight = match weight {
        Weight::NORMAL => unsafe { NSFontWeightRegular },
        Weight(MEDIUM_WEIGHT) => unsafe { NSFontWeightMedium },
        Weight::SEMIBOLD => unsafe { NSFontWeightSemibold },
        Weight::BOLD => unsafe { NSFontWeightBold },
        _ => return None,
    };
    crate::nullable_fonts::system_font(SYSTEM_FONT_SIZE, weight, is_monospace)
}

#[cfg(target_os = "macos")]
fn system_face(
    database: &Database,
    font: &NSFont,
    (remaining, ledger): (usize, &Ledger),
    is_monospace: bool,
) -> AppResult<FontData> {
    use objc2_core_foundation::{CFDictionary, CFNumber, CFRetained, CFType, CFURL};
    use objc2_core_text::{CTFont, CTFontTableOptions, kCTFontURLAttribute};
    use resvg::usvg::fontdb::Source;

    let font: &CTFont = font.as_ref();
    let path = unsafe { font.attribute(kCTFontURLAttribute) }
        .map(|attribute| {
            attribute
                .downcast_ref::<CFURL>()
                .and_then(CFURL::to_file_path)
                .ok_or_else(|| AppError::InvalidArgument("system UI font URL is invalid".into()))
        })
        .transpose()?;
    let head = unsafe { font.table(u32::from_be_bytes(*b"head"), CTFontTableOptions::empty()) }
        .ok_or_else(|| AppError::InvalidArgument("system UI font has no head table".into()))?;
    if head.len() != FONT_HEAD_BYTES {
        return Err(AppError::InvalidArgument(
            "system UI font head size is invalid".into(),
        ));
    }
    let head = head.to_vec();
    let mut tables = vec![(*b"head", head)];
    if path.is_none() {
        for tag in [*b"maxp", *b"hhea"] {
            let table = unsafe { font.table(u32::from_be_bytes(tag), CTFontTableOptions::empty()) }
                .ok_or_else(|| {
                    AppError::InvalidArgument(
                        "system UI font identification table is missing".into(),
                    )
                })?;
            tables.push((tag, table.to_vec()));
        }
    }
    let mut selected = None;
    for face in database.faces() {
        let matches_source = if let Some(path) = &path {
            matches!(&face.source, Source::File(source) if source == path)
        } else {
            face.monospaced == is_monospace
        };
        if !matches_source {
            continue;
        }
        let data = match crate::terminal_fonts::face_data(database, face.id, remaining, ledger) {
            Ok(data) => data,
            Err(error) if path.is_some() => return Err(error),
            Err(_) => continue,
        };
        let parsed = skrifa::FontRef::from_index(&data.font, data.index)
            .map_err(|_| AppError::InvalidArgument("system UI font data is invalid".into()))?;
        if tables.iter().all(|(tag, bytes)| {
            parsed
                .table_data(skrifa::raw::types::Tag::new(tag))
                .is_some_and(|table| table.as_bytes() == bytes)
        }) {
            selected = Some(data);
            break;
        }
    }
    let mut data = selected
        .ok_or_else(|| AppError::InvalidArgument("system UI font face was not found".into()))?;
    if let Some(variation) = unsafe { font.variation() } {
        let variation: CFRetained<CFDictionary<CFType, CFType>> =
            unsafe { CFRetained::cast_unchecked(variation) };
        let (keys, values) = variation.to_vecs();
        for (key, value) in keys.iter().zip(&values) {
            let tag = key
                .downcast_ref::<CFNumber>()
                .and_then(CFNumber::as_i64)
                .and_then(|tag| u32::try_from(tag).ok())
                .ok_or_else(|| {
                    AppError::InvalidArgument("system UI variation tag is invalid".into())
                })?;
            let value = value
                .downcast_ref::<CFNumber>()
                .and_then(CFNumber::as_f64)
                .filter(|value| value.is_finite())
                .ok_or_else(|| {
                    AppError::InvalidArgument("system UI variation value is invalid".into())
                })?;
            let value = value as f32;
            let axis = data
                .variation_axes()
                .into_iter()
                .find(|axis| axis.tag.into_bytes() == tag.to_be_bytes());
            if !value.is_finite() || !axis.is_some_and(|axis| axis.range.contains(value)) {
                return Err(AppError::InvalidArgument(
                    "system UI variation is outside its font axis".into(),
                ));
            }
            data.tweak.coords.push(tag.to_be_bytes(), value);
        }
    }
    Ok(data)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use eframe::egui;
    use resvg::usvg::fontdb::{Language, Source};
    use skrifa::MetadataProvider;
    use taide_model::settings::DEFAULT_LANGUAGE;

    #[cfg(target_os = "macos")]
    const FONT_BUDGET: usize = 128 * 1024 * 1024;
    #[cfg(target_os = "macos")]
    const FONT_SIZE: f32 = 12.0;

    const HANGUL: char = '한';
    const GLYPH_SIZE: f32 = 13.0;
    const SYSTEM_UNAVAILABLE: &str = "native system UI font is unavailable; using font stack";
    const CJK_FIXTURE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/fonts/NotoSansKR-Variable.ttf"
    );
    const JAPANESE_FIXTURE: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/fonts/NotoSansJP-Variable.ttf"
    );
    const KOREAN_FALLBACK: &str = "Apple SD Gothic Neo";
    const JAPANESE_FALLBACK: &str = "Hiragino Sans";
    const JAPANESE_KANJI: char = '検';
    const SYSTEM_UI_SYMBOLS: [char; 2] = ['⌃', '⌥'];

    fn renamed(database: &mut Database, source: Source, family: &str) -> ID {
        let loaded = database.load_font_source(source);
        let mut info = database.face(loaded[0]).unwrap().clone();
        database.remove_face(loaded[0]);
        info.families = vec![(family.into(), Language::English_UnitedStates)];
        database.push_face_info(info)
    }

    fn hangul_database() -> Database {
        let defaults = FontDefinitions::default();
        let builtin = &defaults.font_data[&defaults.families[&FontFamily::Proportional][0]];
        let mut database = Database::new();
        renamed(
            &mut database,
            Source::Binary(Arc::new(builtin.font.to_vec())),
            UI_FONT_STACK[1],
        );
        renamed(
            &mut database,
            Source::File(CJK_FIXTURE.into()),
            KOREAN_FALLBACK,
        );
        database
    }

    fn ui_families() -> [FontFamily; 7] {
        [
            FontFamily::Proportional,
            FontFamily::Name(MEDIUM_FAMILY.into()),
            FontFamily::Name(SEMIBOLD_FAMILY.into()),
            FontFamily::Name(BOLD_FAMILY.into()),
            FontFamily::Monospace,
            FontFamily::Name(CODE_SEMIBOLD_FAMILY.into()),
            FontFamily::Name(CODE_BOLD_FAMILY.into()),
        ]
    }

    fn unresolved_hangul_families(definitions: FontDefinitions) -> Vec<FontFamily> {
        let context = egui::Context::default();
        context.set_fonts(definitions);
        let mut unresolved = Vec::new();
        let mut output = context.run_ui(Default::default(), |ui| {
            unresolved = ui_families()
                .into_iter()
                .filter(|family| {
                    !ui.fonts_mut(|fonts| {
                        fonts.has_glyph(&egui::FontId::new(GLYPH_SIZE, family.clone()), HANGUL)
                    })
                })
                .collect();
        });
        output.textures_delta.clear();
        unresolved
    }

    #[test]
    fn ui_fonts는_시스템_글꼴_적재가_실패해도_ui_굵기_family마다_한글을_cjk_대체_글꼴로_그린다() {
        let prepared =
            crate::terminal_fonts::prepare_requested(&hangul_database(), &default_families())
                .unwrap();
        #[cfg(target_os = "macos")]
        assert!(
            prepared
                .warnings
                .iter()
                .any(|warning| warning == SYSTEM_UNAVAILABLE)
        );
        assert_eq!(
            unresolved_hangul_families(prepared.definitions),
            Vec::<FontFamily>::new()
        );
    }

    #[test]
    fn ui_fonts는_시스템_글꼴을_적재해도_시스템_face_뒤에_cjk_대체_글꼴을_붙여_한글을_그린다() {
        let defaults = FontDefinitions::default();
        let builtin = defaults.font_data[&defaults.families[&FontFamily::Proportional][0]].clone();
        let mut definitions = defaults.clone();
        let mut budget = UI_FONT_BYTES;
        let database = hangul_database();
        let cjk = crate::system_fonts::cjk_fallbacks(
            &database,
            &crate::system_fonts::languages(DEFAULT_LANGUAGE, []),
        );
        let warnings = prepare_with(
            &database,
            &mut definitions,
            (&mut budget, &mut Ledger::default()),
            (&[], &cjk),
            &|_, _, _, _| Some(builtin.as_ref().clone()),
        );
        assert!(!warnings.iter().any(|warning| warning == SYSTEM_UNAVAILABLE));
        for family in ui_families() {
            let system = &definitions.families[&family][0];
            assert!(system.starts_with("taide-ui/") && system.ends_with("/0"));
            assert_eq!(definitions.font_data[system].as_ref(), builtin.as_ref());
        }
        assert_eq!(
            unresolved_hangul_families(definitions),
            Vec::<FontFamily>::new()
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn 시스템_ui_글꼴의_한글은_line_text로_그리면_원본_css처럼_라틴_글자와_같은_baseline에_놓인다()
    {
        const SIZES: [(f32, f32); 7] = [
            (10.0, 15.0),
            (11.0, 16.5),
            (12.0, 16.0),
            (13.0, 19.5),
            (14.0, 20.0),
            (18.0, 18.0),
            (18.0, 28.0),
        ];
        const SAMPLE: &str = "x\u{AC00}";
        let prepared = crate::terminal_fonts::load(&default_families()).unwrap();
        let mut failures = Vec::new();
        for scale in [1.0, 2.0] {
            let context = egui::Context::default();
            context.set_pixels_per_point(scale);
            context.set_fonts(prepared.definitions.clone());
            context
                .run_ui(egui::RawInput::default(), |_| ())
                .textures_delta
                .clear();
            let mut output = context.run_ui(egui::RawInput::default(), |ui| {
                let families = [
                    FontFamily::Proportional,
                    medium(ui),
                    taide_native_ui::font_families::semibold(ui),
                ];
                for (family, (size, line_height)) in families
                    .into_iter()
                    .flat_map(|family| SIZES.map(|line| (family.clone(), line)))
                {
                    let mut job = egui::text::LayoutJob::simple_singleline(
                        SAMPLE.into(),
                        egui::FontId::new(size, family.clone()),
                        egui::Color32::WHITE,
                    );
                    job.sections[0].format.line_height = Some(line_height);
                    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
                    let glyphs = &taide_native_ui::line_text::centered(galley).rows[0].glyphs;
                    let [latin, hangul] = &glyphs[..] else {
                        panic!("two glyphs");
                    };
                    let baseline =
                        (line_height - latin.font_height) / 2.0 + latin.font_ascent;
                    if latin.pos.y != hangul.pos.y
                        || (latin.pos.y - baseline).abs() > 0.5 / scale + f32::EPSILON
                    {
                        failures.push(format!(
                            "{family:?} {size}/{line_height} at {scale}: latin {} hangul {} css {baseline}",
                            latin.pos.y, hangul.pos.y
                        ));
                    }
                }
            });
            output.textures_delta.clear();
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn 시스템_대체_글꼴의_가나와_한자는_line_text_없이_그려도_라틴_글자의_baseline에서_화소_하나나_한글의_자리_안에_놓인다()
     {
        const SIZES: [f32; 7] = [10.0, 11.0, 12.0, 13.0, 14.0, 16.0, 18.0];
        const SAMPLE: [char; 4] = ['x', HANGUL, 'ア', JAPANESE_KANJI];
        let mut failures = Vec::new();
        for language in ["en", "ko", "ja"] {
            let families = crate::editor_fonts::Families {
                language: language.into(),
                ..default_families()
            };
            let definitions = crate::terminal_fonts::load(&families).unwrap().definitions;
            for scale in [1.0, 2.0] {
                let context = egui::Context::default();
                context.set_pixels_per_point(scale);
                context.set_fonts(definitions.clone());
                context
                    .run_ui(egui::RawInput::default(), |_| ())
                    .textures_delta
                    .clear();
                let mut output = context.run_ui(egui::RawInput::default(), |ui| {
                    let chains = ui_families().into_iter().chain([
                        crate::terminal_fonts::family(),
                        crate::editor_fonts::family(),
                    ]);
                    for (family, size) in
                        chains.flat_map(|family| SIZES.map(|size| (family.clone(), size)))
                    {
                        let galley = ui.fonts_mut(|fonts| {
                            fonts.layout_no_wrap(
                                SAMPLE.iter().collect(),
                                egui::FontId::new(size, family.clone()),
                                egui::Color32::WHITE,
                            )
                        });
                        let [latin, hangul, japanese @ ..] = &galley.rows[0].glyphs[..] else {
                            panic!("four glyphs");
                        };
                        let offset =
                            |glyph: &egui::epaint::text::Glyph| (glyph.pos.y - latin.pos.y) * scale;
                        let bound = offset(hangul).abs().max(1.0);
                        failures.extend(
                            japanese
                                .iter()
                                .filter(|glyph| offset(glyph).abs() > bound)
                                .map(|glyph| {
                                    format!(
                                        "{language} {family:?} {size}pt at {scale}: {} {}px",
                                        glyph.chr,
                                        offset(glyph)
                                    )
                                }),
                        );
                    }
                });
                output.textures_delta.clear();
            }
        }
        assert!(failures.is_empty(), "{}: {failures:#?}", failures.len());
    }

    const HHEA_LINE_GAP_AT: usize = 8;
    const JAPANESE_LINE_GAP: i16 = 500;

    fn line_gap(font: &[u8], index: u32) -> f32 {
        skrifa::FontRef::from_index(font, index)
            .unwrap()
            .metrics(
                skrifa::instance::Size::unscaled(),
                skrifa::instance::LocationRef::default(),
            )
            .leading
    }

    fn with_line_gap(mut font: Vec<u8>, gap: i16) -> Vec<u8> {
        let table = {
            let face = skrifa::FontRef::from_index(&font, 0).unwrap();
            let hhea = face
                .table_directory()
                .table_records()
                .iter()
                .find(|record| record.tag().to_be_bytes() == *b"hhea")
                .unwrap();
            hhea.offset() as usize
        };
        font[table + HHEA_LINE_GAP_AT..][..size_of::<i16>()].copy_from_slice(&gap.to_be_bytes());
        font
    }

    #[test]
    fn 줄_간격_값이_큰_일본어_대체_글꼴은_파일을_고치지_않고_적재한_글꼴에서만_그_값을_빼고_라틴과_한글_글꼴은_그대로_둔다()
     {
        let defaults = FontDefinitions::default();
        let latin = with_line_gap(
            defaults.font_data[&defaults.families[&FontFamily::Proportional][0]]
                .font
                .to_vec(),
            JAPANESE_LINE_GAP,
        );
        let japanese = with_line_gap(std::fs::read(JAPANESE_FIXTURE).unwrap(), JAPANESE_LINE_GAP);
        assert_eq!(line_gap(&japanese, 0), f32::from(JAPANESE_LINE_GAP));
        let korean = with_line_gap(std::fs::read(CJK_FIXTURE).unwrap(), JAPANESE_LINE_GAP);
        let path = std::env::temp_dir().join(format!(
            "taide-native-line-gap-{}.ttf",
            taide_model::ids::ProjectId::new()
        ));
        std::fs::write(&path, &japanese).unwrap();
        for source in [
            Source::File(path.clone()),
            Source::Binary(Arc::new(japanese.clone())),
        ] {
            let mut database = Database::new();
            renamed(
                &mut database,
                Source::Binary(Arc::new(latin.clone())),
                UI_FONT_STACK[1],
            );
            renamed(&mut database, source, JAPANESE_FALLBACK);
            renamed(
                &mut database,
                Source::Binary(Arc::new(korean.clone())),
                KOREAN_FALLBACK,
            );
            let definitions =
                crate::terminal_fonts::prepare_requested(&database, &default_families())
                    .unwrap()
                    .definitions;
            let fonts = definitions.font_data.values().collect::<Vec<_>>();
            let fallback = fonts
                .iter()
                .filter(|data| data.font.len() == japanese.len())
                .map(|data| line_gap(&data.font, data.index))
                .collect::<Vec<_>>();
            assert!(!fallback.is_empty());
            assert!(fallback.iter().all(|gap| *gap == 0.0), "{fallback:?}");
            for untouched in [&latin, &korean] {
                assert!(fonts.iter().any(|data| data.font == *untouched));
            }
        }
        assert_eq!(std::fs::read(&path).unwrap(), japanese);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn ui_fonts는_터미널이_적재한_정적_cjk_face를_다시_읽지_않고_가까운_굵기로_ui_family에_공유한다()
     {
        const CJK_FACES: [(u16, usize); 4] = [(400, 1), (500, 2), (600, 3), (700, 4)];
        let defaults = FontDefinitions::default();
        let builtin = defaults.font_data[&defaults.families[&FontFamily::Proportional][0]]
            .font
            .to_vec();
        let mut database = Database::new();
        for (weight, padding) in CJK_FACES {
            let mut bytes = builtin.clone();
            bytes.resize(builtin.len() + padding, 0);
            let id = renamed(
                &mut database,
                Source::Binary(Arc::new(bytes)),
                KOREAN_FALLBACK,
            );
            let mut info = database.face(id).unwrap().clone();
            database.remove_face(id);
            info.weight = Weight(weight);
            info.post_script_name = format!("SyntheticCjk-{weight}");
            database.push_face_info(info);
        }
        let prepared =
            crate::terminal_fonts::prepare_requested(&database, &default_families()).unwrap();
        let definitions = &prepared.definitions;
        let terminal = |family: FontFamily| definitions.families[&family][0].clone();
        let regular = terminal(crate::terminal_fonts::family());
        let bold = terminal(crate::terminal_fonts::styled_family(true, false));
        let padding = |name: &str| definitions.font_data[name].font.len() - builtin.len();
        assert_eq!((padding(&regular), padding(&bold)), (1, 4));
        for (family, shared) in ui_families()
            .into_iter()
            .zip([&regular, &regular, &bold, &bold, &regular, &bold, &bold])
        {
            assert!(definitions.families[&family].contains(shared), "{family:?}");
        }
        assert!(
            definitions
                .font_data
                .iter()
                .filter(|(name, _)| name.starts_with("taide-ui/"))
                .all(|(_, data)| data.font.len() <= builtin.len())
        );
    }

    fn default_families() -> crate::editor_fonts::Families {
        crate::editor_fonts::Families {
            terminal: crate::terminal_fonts::Requested::Default,
            editor: crate::terminal_fonts::Requested::Default,
            language: DEFAULT_LANGUAGE.into(),
        }
    }

    fn weights(data: &FontData) -> Vec<f32> {
        data.tweak
            .coords
            .as_ref()
            .iter()
            .filter(|(tag, _)| tag.into_bytes() == *crate::editor_fonts::WEIGHT_AXIS)
            .map(|(_, value)| *value)
            .collect()
    }

    #[test]
    fn ui_fonts는_터미널이_적재한_가변_cjk_글꼴_파일을_ui_굵기마다_다시_읽지_않고_같은_버퍼에_굵기_tweak만_달리_쓴다()
     {
        const UI_WEIGHTS: [u16; 7] = [400, 500, 600, 700, 400, 600, 700];
        let mut database = Database::new();
        renamed(
            &mut database,
            Source::File(CJK_FIXTURE.into()),
            KOREAN_FALLBACK,
        );
        let fixture = std::fs::read(CJK_FIXTURE).unwrap();
        let prepared =
            crate::terminal_fonts::prepare_requested(&database, &default_families()).unwrap();
        let definitions = &prepared.definitions;
        let shared: Vec<_> = definitions
            .font_data
            .values()
            .filter(|data| data.font.len() == fixture.len())
            .collect();
        assert!(shared.len() > 1);
        assert!(
            shared
                .iter()
                .all(|data| std::ptr::eq(data.font.as_ptr(), shared[0].font.as_ptr()))
        );
        for (family, weight) in ui_families().into_iter().zip(UI_WEIGHTS) {
            let face = definitions.families[&family]
                .iter()
                .map(|name| &definitions.font_data[name])
                .find(|data| data.font.len() == fixture.len())
                .unwrap();
            assert_eq!(weights(face), [f32::from(weight)], "{family:?}");
        }
    }

    #[test]
    fn ui_fonts는_cjk_대체_목록의_일본어_글꼴까지_붙여_ja와_ko_로케일의_시스템_ui_글꼴_기호를_뺀_모든_글자를_ui_굵기_family마다_글리프로_해석한다()
     {
        let mut database = hangul_database();
        renamed(
            &mut database,
            Source::File(JAPANESE_FIXTURE.into()),
            JAPANESE_FALLBACK,
        );
        let mut glyphs = std::collections::BTreeSet::new();
        for catalog in [
            include_str!("../../../crates/taide-locale/resources/locales/ja.json"),
            include_str!("../../../crates/taide-locale/resources/locales/ko.json"),
        ] {
            let messages: std::collections::BTreeMap<String, String> =
                serde_json::from_str(catalog).unwrap();
            glyphs.extend(
                messages
                    .values()
                    .flat_map(|message| message.chars())
                    .filter(|glyph| {
                        !glyph.is_whitespace()
                            && !glyph.is_control()
                            && !SYSTEM_UI_SYMBOLS.contains(glyph)
                    }),
            );
        }
        assert!(glyphs.contains(&HANGUL) && glyphs.contains(&JAPANESE_KANJI));
        let prepared =
            crate::terminal_fonts::prepare_requested(&database, &default_families()).unwrap();
        let context = egui::Context::default();
        context.set_fonts(prepared.definitions);
        let mut unresolved = Vec::new();
        let mut output = context.run_ui(Default::default(), |ui| {
            for family in ui_families() {
                let missing: String = glyphs
                    .iter()
                    .copied()
                    .filter(|glyph| {
                        !ui.fonts_mut(|fonts| {
                            fonts.has_glyph(&egui::FontId::new(GLYPH_SIZE, family.clone()), *glyph)
                        })
                    })
                    .collect();
                if !missing.is_empty() {
                    unresolved.push((family, missing));
                }
            }
        });
        output.textures_delta.clear();
        assert_eq!(unresolved, Vec::new());
    }

    #[test]
    fn ui_fonts는_cjk_예산이_모자라면_앱_로케일_언어의_대체_글꼴을_먼저_적재하고_나머지는_건너뛴다()
    {
        let mut database = Database::new();
        renamed(
            &mut database,
            Source::File(CJK_FIXTURE.into()),
            KOREAN_FALLBACK,
        );
        renamed(
            &mut database,
            Source::File(JAPANESE_FIXTURE.into()),
            JAPANESE_FALLBACK,
        );
        let korean = std::fs::read(CJK_FIXTURE).unwrap().len();
        let japanese = std::fs::read(JAPANESE_FIXTURE).unwrap().len();
        for (app, loaded, skipped) in [("ja", japanese, korean), ("ko", korean, japanese)] {
            let cjk = crate::system_fonts::cjk_fallbacks(
                &database,
                &crate::system_fonts::languages(app, ["en-KR".to_owned()]),
            );
            let mut definitions = FontDefinitions::default();
            let mut budget = CODICON_FONT.len() + korean.max(japanese);
            prepare_with(
                &database,
                &mut definitions,
                (&mut budget, &mut Ledger::default()),
                (&[], &cjk),
                &|_, _, _, _| None,
            );
            for family in ui_families() {
                let sizes: Vec<usize> = definitions.families[&family]
                    .iter()
                    .map(|name| definitions.font_data[name].font.len())
                    .collect();
                assert!(
                    sizes.contains(&loaded) && !sizes.contains(&skipped),
                    "{app} {family:?}"
                );
            }
        }
    }

    #[test]
    fn ui_fonts는_실제_weight_face선택과_공유budget_거절을_보존한다() {
        let defaults = FontDefinitions::default();
        let builtin = &defaults.font_data[&defaults.families[&FontFamily::Proportional][0]];
        let mut database = Database::new();
        database.load_font_data(builtin.font.to_vec());
        let mut regular = database.faces().next().unwrap().clone();
        regular.families[0].0 = "Roboto".into();
        regular.weight = Weight::NORMAL;
        let regular_id = database.push_face_info(regular.clone());
        let mut bold = regular.clone();
        bold.weight = Weight::BOLD;
        bold.post_script_name = "SyntheticBold".into();
        let bold_id = database.push_face_info(bold);
        assert_eq!(
            crate::terminal_fonts::named(&database, "SyntheticBold", Weight::NORMAL),
            Some(bold_id)
        );
        regular.weight = Weight(MEDIUM_WEIGHT);
        regular.post_script_name = "SyntheticMedium".into();
        let medium_id = database.push_face_info(regular.clone());
        regular.weight = Weight::SEMIBOLD;
        regular.post_script_name = "SyntheticSemibold".into();
        let semibold_id = database.push_face_info(regular);
        assert_eq!(
            crate::terminal_fonts::named(&database, "roboto", Weight::NORMAL),
            Some(regular_id)
        );
        assert_eq!(
            crate::terminal_fonts::named(&database, "Roboto", Weight(MEDIUM_WEIGHT)),
            Some(medium_id)
        );
        assert_eq!(
            crate::terminal_fonts::named(&database, "SyntheticMedium", Weight(MEDIUM_WEIGHT)),
            Some(medium_id)
        );
        assert_eq!(
            crate::terminal_fonts::named(&database, "Roboto", Weight::SEMIBOLD),
            Some(semibold_id)
        );
        let mut definitions = defaults.clone();
        let mut budget = builtin.font.len() * 3 + CODICON_FONT.len();
        prepare(
            &database,
            &mut definitions,
            (&mut budget, &mut Ledger::default()),
            &[],
            &[],
        );
        assert_eq!(budget, 0);
        assert!(
            definitions.families[&FontFamily::Proportional][0].starts_with("taide-ui/sans/400/")
        );
        assert!(
            definitions.families[&FontFamily::Name(MEDIUM_FAMILY.into())][0]
                .starts_with("taide-ui/sans/500/")
        );
        assert!(
            definitions.families[&FontFamily::Name(SEMIBOLD_FAMILY.into())][0]
                .starts_with("taide-ui/sans/600/")
        );
        let medium_font = &definitions.font_data
            [&definitions.families[&FontFamily::Name(MEDIUM_FAMILY.into())][0]];
        let parsed = skrifa::FontRef::from_index(&medium_font.font, medium_font.index).unwrap();
        assert!(parsed.charmap().map('M').is_some());
        let mut refused = defaults.clone();
        let mut budget = 0;
        let warnings = prepare(
            &database,
            &mut refused,
            (&mut budget, &mut Ledger::default()),
            &[],
            &[],
        );
        assert!(!warnings.is_empty());
        assert_eq!(budget, 0);
        assert_eq!(
            refused.families[&FontFamily::Proportional],
            defaults.families[&FontFamily::Proportional]
        );
        assert_eq!(refused.font_data, defaults.font_data);
        let icon_family = FontFamily::Name(taide_native_ui::editor_find_widget::ICON_FAMILY.into());
        assert_eq!(
            refused.families[&icon_family],
            defaults.families[&FontFamily::Proportional]
        );
        let context = egui::Context::default();
        context.set_fonts(refused.clone());
        let mut output = context.run_ui(Default::default(), |ui| {
            ui.label(egui::RichText::new('\u{eab1}').family(icon_family.clone()));
        });
        output.textures_delta.clear();
        assert_eq!(
            refused.families[&FontFamily::Name(MEDIUM_FAMILY.into())],
            defaults.families[&FontFamily::Proportional]
        );
        assert_eq!(
            refused.families[&FontFamily::Name(SEMIBOLD_FAMILY.into())],
            defaults.families[&FontFamily::Proportional]
        );
        assert_eq!(
            refused.families[&FontFamily::Name(BOLD_FAMILY.into())],
            defaults.families[&FontFamily::Proportional]
        );
        assert_eq!(
            refused.families[&FontFamily::Monospace],
            defaults.families[&FontFamily::Monospace]
        );
        for name in [CODE_SEMIBOLD_FAMILY, CODE_BOLD_FAMILY] {
            assert_eq!(
                refused.families[&FontFamily::Name(name.into())],
                defaults.families[&FontFamily::Monospace]
            );
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn ui_fonts는_os가_선택한_regular_medium_semibold_face와_variation을_실제_renderer에_연결한다()
    {
        let database = crate::system_fonts::database();
        let ledger = Ledger::default();
        let budget = (FONT_BUDGET, &ledger);
        let system_face = |weight, is_monospace| {
            let font = system_font(weight, is_monospace).unwrap();
            system_face(&database, &font, budget, is_monospace).unwrap()
        };
        let regular = system_face(Weight::NORMAL, false);
        let medium_font = system_face(Weight(MEDIUM_WEIGHT), false);
        let semibold_font = system_face(Weight::SEMIBOLD, false);
        let bold_font = system_face(Weight::BOLD, false);
        let code_regular = system_face(Weight::NORMAL, true);
        let code_semibold = system_face(Weight::SEMIBOLD, true);
        let code_bold = system_face(Weight::BOLD, true);
        assert_ne!(regular, code_regular);
        assert_ne!(regular, bold_font);
        assert_ne!(code_regular, code_semibold);
        assert_ne!(code_regular, code_bold);
        assert!(!regular.tweak.coords.as_ref().is_empty());
        assert_ne!(regular.tweak.coords, medium_font.tweak.coords);
        assert_ne!(medium_font.tweak.coords, semibold_font.tweak.coords);
        let mut definitions = FontDefinitions::default();
        let mut budget = FONT_BUDGET;
        let warnings = prepare(
            &database,
            &mut definitions,
            (&mut budget, &mut Ledger::default()),
            &[],
            &[],
        );
        assert!(
            !warnings
                .iter()
                .any(|warning| warning.contains("system UI font is unavailable"))
        );
        let regular_prepared =
            &definitions.font_data[&definitions.families[&FontFamily::Proportional][0]];
        let medium_prepared = &definitions.font_data
            [&definitions.families[&FontFamily::Name(MEDIUM_FAMILY.into())][0]];
        let semibold_prepared = &definitions.font_data
            [&definitions.families[&FontFamily::Name(SEMIBOLD_FAMILY.into())][0]];
        assert_eq!(regular_prepared.as_ref(), &regular);
        assert_eq!(medium_prepared.as_ref(), &medium_font);
        assert_eq!(semibold_prepared.as_ref(), &semibold_font);
        assert_eq!(
            definitions.font_data[&definitions.families[&FontFamily::Name(BOLD_FAMILY.into())][0]]
                .as_ref(),
            &bold_font
        );
        assert_eq!(
            definitions.font_data[&definitions.families[&FontFamily::Monospace][0]].as_ref(),
            &code_regular
        );
        assert_eq!(
            definitions.font_data
                [&definitions.families[&FontFamily::Name(CODE_SEMIBOLD_FAMILY.into())][0]]
                .as_ref(),
            &code_semibold
        );
        assert_eq!(
            definitions.font_data
                [&definitions.families[&FontFamily::Name(CODE_BOLD_FAMILY.into())][0]]
                .as_ref(),
            &code_bold
        );
        let context = egui::Context::default();
        context.set_fonts(definitions);
        let state = taide_runtime::AppState::new(taide_model::paths::AppPaths::new(
            std::env::temp_dir().join(format!("taide-ui-fonts-{}", uuid::Uuid::new_v4())),
        ));
        let appearance = crate::problems::Appearance::new(
            &taide_runtime::theme_actions::theme_get(&state, "vscode-dark-modern".into()).unwrap(),
        )
        .unwrap();
        let locale = taide_model::locale::ResolvedLocale {
            id: "en".into(),
            name: "English".into(),
            warnings: Vec::new(),
            messages: serde_json::from_str(include_str!(
                "../../../crates/taide-locale/resources/locales/en.json"
            ))
            .unwrap(),
        };
        let mut problems = crate::problems::Views::new("en-US").unwrap();
        let slot = taide_model::ids::ShellSlotId::new();
        problems.toggle(&slot);
        let mut output = context.run_ui(Default::default(), |ui| {
            let medium = medium(ui);
            assert_eq!(medium, FontFamily::Name(MEDIUM_FAMILY.into()));
            let semibold = taide_native_ui::font_families::semibold(ui);
            assert_eq!(semibold, FontFamily::Name(SEMIBOLD_FAMILY.into()));
            ui.label(
                egui::RichText::new("Semibold fixture")
                    .size(FONT_SIZE)
                    .family(semibold),
            );
            assert!(
                problems
                    .paint_panel(
                        ui,
                        &slot,
                        &crate::diagnostics::Store::default(),
                        &locale,
                        &appearance
                    )
                    .unwrap()
                    .opens
                    .is_empty()
            );
        });
        let galley = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == "Problems" => Some(&text.galley),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            galley.job.sections[0].format.font_id.family,
            FontFamily::Name(MEDIUM_FAMILY.into())
        );
        assert_eq!(galley.job.sections[0].format.font_id.size, FONT_SIZE);
        assert!(
            galley
                .rows
                .iter()
                .any(|row| !row.row.visuals.mesh.indices.is_empty())
        );
        let semibold_galley = output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text) if text.galley.text() == "Semibold fixture" => {
                    Some(&text.galley)
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(
            semibold_galley.job.sections[0].format.font_id.family,
            FontFamily::Name(SEMIBOLD_FAMILY.into())
        );
        assert!(
            semibold_galley
                .rows
                .iter()
                .any(|row| !row.row.visuals.mesh.indices.is_empty())
        );
        output.textures_delta.clear();
    }

    #[cfg(target_os = "macos")]
    pub(crate) mod allocation {
        use std::alloc::{GlobalAlloc, Layout, System};
        use std::cell::Cell;

        thread_local! {
            static HELD: Cell<isize> = const { Cell::new(0) };
            static PEAK: Cell<isize> = const { Cell::new(0) };
            static TOTAL: Cell<usize> = const { Cell::new(0) };
        }

        struct ThreadCounting;

        fn allocated(size: usize) {
            let _ = HELD.try_with(|held| {
                let now = held.get().saturating_add_unsigned(size);
                held.set(now);
                let _ = PEAK.try_with(|peak| peak.set(peak.get().max(now)));
            });
            let _ = TOTAL.try_with(|total| total.set(total.get().saturating_add(size)));
        }

        fn released(size: usize) {
            let _ = HELD.try_with(|held| held.set(held.get().saturating_sub_unsigned(size)));
        }

        unsafe impl GlobalAlloc for ThreadCounting {
            unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
                let pointer = unsafe { System.alloc(layout) };
                if !pointer.is_null() {
                    allocated(layout.size());
                }
                pointer
            }

            unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
                let pointer = unsafe { System.alloc_zeroed(layout) };
                if !pointer.is_null() {
                    allocated(layout.size());
                }
                pointer
            }

            unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
                unsafe { System.dealloc(pointer, layout) };
                released(layout.size());
            }

            unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, size: usize) -> *mut u8 {
                let moved = unsafe { System.realloc(pointer, layout, size) };
                if !moved.is_null() {
                    released(layout.size());
                    allocated(size);
                }
                moved
            }
        }

        #[global_allocator]
        static THREAD_COUNTING: ThreadCounting = ThreadCounting;

        pub(crate) struct Usage {
            pub(crate) peak: usize,
            pub(crate) total: usize,
        }

        pub(crate) fn measured<T>(run: impl FnOnce() -> T) -> (T, Usage) {
            let base = HELD.with(Cell::get);
            PEAK.with(|peak| peak.set(base));
            let before = TOTAL.with(Cell::get);
            let output = run();
            let peak = PEAK.with(Cell::get).saturating_sub(base);
            let usage = Usage {
                peak: usize::try_from(peak).unwrap_or_default(),
                total: TOTAL.with(Cell::get) - before,
            };
            (output, usage)
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn ui_fonts는_시작_글꼴_db를_만들_때_글꼴_파일_전체를_읽지_않고_시작_경로는_선택한_ui_글꼴_파일만_한_번_읽어_순간_보유량이_그_크기_안이다()
     {
        const SCAN_BYTES: usize = 1024 * 1024;
        const STARTUP_OVERHEAD_BYTES: usize = 1024 * 1024;
        let root = std::env::temp_dir().join(format!(
            "taide-native-font-scan-{}",
            taide_model::ids::ProjectId::new()
        ));
        std::fs::create_dir(&root).unwrap();
        let fixtures = [CJK_FIXTURE, JAPANESE_FIXTURE].map(|fixture| {
            let path = root.join(std::path::Path::new(fixture).file_name().unwrap());
            std::fs::copy(fixture, &path).unwrap();
            usize::try_from(std::fs::metadata(&path).unwrap().len()).unwrap()
        });
        let (database, scan) =
            allocation::measured(|| crate::system_fonts::scanned(std::slice::from_ref(&root)));
        let (prepared, startup) = allocation::measured(|| {
            crate::terminal_fonts::prepare_requested(&database, &default_families()).unwrap()
        });
        std::fs::remove_dir_all(&root).unwrap();
        let [selected, _] = fixtures;
        assert!(fixtures.iter().all(|bytes| *bytes > SCAN_BYTES));
        assert_eq!(database.len(), fixtures.len());
        assert!(
            scan.total <= SCAN_BYTES && scan.peak <= SCAN_BYTES,
            "font scan allocated {} bytes and held {} bytes at once",
            scan.total,
            scan.peak
        );
        assert!(
            prepared
                .definitions
                .font_data
                .values()
                .any(|data| data.font.len() == selected)
        );
        assert!(
            startup.total <= selected + STARTUP_OVERHEAD_BYTES
                && startup.peak <= selected + STARTUP_OVERHEAD_BYTES,
            "font preparation allocated {} bytes and held {} bytes at once for a {selected} byte font",
            startup.total,
            startup.peak
        );
    }
}
