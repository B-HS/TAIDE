use egui::{Context, FontFamily, Ui};

pub const MEDIUM_FAMILY: &str = "taide-ui-medium";
pub const SEMIBOLD_FAMILY: &str = "taide-ui-semibold";
pub const BOLD_FAMILY: &str = "taide-ui-bold";
pub const CODE_BOLD_FAMILY: &str = "taide-ui-code-bold";
pub const CODE_SEMIBOLD_FAMILY: &str = "taide-ui-code-semibold";
pub const EDITOR_FAMILY: &str = "taide-editor";
pub const EDITOR_BOLD_FAMILY: &str = "taide-editor-bold";
/// Monaco's own editor font (Menlo), which the diff surfaces keep whatever the editor font is.
pub const DIFF_FAMILY: &str = "taide-diff";
pub const DIFF_BOLD_FAMILY: &str = "taide-diff-bold";
pub const CODICON_FAMILY: &str = "taide-monaco-codicons";

pub fn codicons(ui: &Ui) -> FontFamily {
    available(ui.ctx(), CODICON_FAMILY)
}

pub fn medium(ui: &Ui) -> FontFamily {
    medium_in(ui.ctx())
}

pub fn medium_in(context: &Context) -> FontFamily {
    available(context, MEDIUM_FAMILY)
}

pub fn semibold(ui: &Ui) -> FontFamily {
    available(ui.ctx(), SEMIBOLD_FAMILY)
}

pub fn bold(ui: &Ui) -> FontFamily {
    available(ui.ctx(), BOLD_FAMILY)
}

pub fn editor_bold(ui: &Ui) -> FontFamily {
    let family = FontFamily::Name(EDITOR_BOLD_FAMILY.into());
    if ui.fonts(|fonts| fonts.definitions().families.contains_key(&family)) {
        return family;
    }
    FontFamily::Monospace
}

pub fn diff(ui: &Ui) -> FontFamily {
    let family = FontFamily::Name(DIFF_FAMILY.into());
    if ui.fonts(|fonts| fonts.definitions().families.contains_key(&family)) {
        return family;
    }
    FontFamily::Monospace
}

pub fn code_bold(ui: &Ui) -> FontFamily {
    let family = FontFamily::Name(CODE_BOLD_FAMILY.into());
    if ui.fonts(|fonts| fonts.definitions().families.contains_key(&family)) {
        return family;
    }
    FontFamily::Monospace
}

pub fn code_semibold(ui: &Ui) -> FontFamily {
    let family = FontFamily::Name(CODE_SEMIBOLD_FAMILY.into());
    if ui.fonts(|fonts| fonts.definitions().families.contains_key(&family)) {
        return family;
    }
    FontFamily::Monospace
}

fn available(context: &Context, name: &str) -> FontFamily {
    let family = FontFamily::Name(name.into());
    if context.fonts(|fonts| fonts.definitions().families.contains_key(&family)) {
        family
    } else {
        FontFamily::Proportional
    }
}
