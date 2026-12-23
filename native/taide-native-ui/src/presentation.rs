use egui::epaint::FontColorTransferFunction;
use egui::style::Selection;
use egui::{Color32, CornerRadius, FontId, Stroke, Visuals};
use taide_model::error::{AppError, AppResult};
use taide_model::file::FileSizeTier;
use taide_model::locale::ResolvedLocale;
use taide_model::settings::Settings;
use taide_model::theme::{ResolvedTheme, ThemeType};

use crate::conflict_banner::BannerAppearance;
use crate::editor_surface::{EditorAppearance, EditorDisplayOptions, EditorPresentation};
use crate::shell::ShellColors;

const HEX_RGB: usize = 6;
const HEX_RGBA: usize = 8;
const HEX_SHORT: usize = 3;
const HEX_SHORT_CHANNEL_FACTOR: u8 = 17;
const HEX_CHANNEL: usize = 2;
pub const BODY_FONT_SIZE: f32 = 13.0;
pub const EDITOR_LINE_HEIGHT_FACTOR: f32 = 1.5;
const EDITOR_MIN_LINE_HEIGHT: f32 = 8.0;
pub const EDITOR_PADDING: f32 = 8.0;
pub const MIN_CODE_FONT_SIZE: u32 = 6;
pub const MAX_CODE_FONT_SIZE: u32 = 48;
const CODE_FONT_SIZE_STEP: u32 = 1;
const BORDER_WIDTH: f32 = 1.0;
const WIDGET_CORNER_RADIUS: u8 = 6;
const DIALOG_CORNER_RADIUS: u8 = 8;
const OVERLAY_SHADOW_OFFSET: [i8; 2] = [0, 2];
const OVERLAY_SHADOW_BLUR: u8 = 8;
const DIALOG_SHADOW_OFFSET: [i8; 2] = [0, 8];
const DIALOG_SHADOW_BLUR: u8 = 24;
const ROOT_DEFAULT_COLORS: &[(&str, &str)] = &[
    ("app.accent", "#89b4fa"),
    ("appSidebar.itemHover", "#313244"),
    ("appSidebar.itemActive", "#45475a"),
    ("appSidebar.iconAgentWorking", "#89b4fa"),
    ("appSidebar.iconAgentAwaiting", "#f9e2af"),
    ("appSidebar.iconAgentIdle", "#a6e3a1"),
    ("appSidebar.iconAgentUnknown", "#6c7086"),
    ("tabBar.tabBorder", "#313244"),
    ("tabBar.dropTarget", "#89b4fa"),
    ("tabBar.tabActiveForeground", "#cdd6f4"),
    ("tabBar.tabInactiveForeground", "#7f849c"),
    ("tabBar.previewForeground", "#7f849c"),
    ("tabBar.dirtyDot", "#f9e2af"),
    ("list.hoverBackground", "#313244"),
    ("panel.sectionHeader", "#a6adc8"),
    ("explorer.background", "#181825"),
    ("tabBar.background", "#181825"),
    ("graph.lane1", "#f5e0dc"),
    ("graph.lane2", "#f2cdcd"),
    ("graph.lane3", "#f5c2e7"),
    ("graph.lane4", "#cba6f7"),
    ("graph.lane5", "#f38ba8"),
    ("graph.lane6", "#eba0ac"),
    ("graph.lane7", "#fab387"),
    ("graph.lane8", "#f9e2af"),
    ("graph.lane9", "#a6e3a1"),
    ("graph.lane10", "#94e2d5"),
    ("graph.lane11", "#89dceb"),
    ("graph.lane12", "#74c7ec"),
];

pub fn next_editor_font_size(current: u32, increase: bool) -> u32 {
    let next = if increase {
        current.saturating_add(CODE_FONT_SIZE_STEP)
    } else {
        current.saturating_sub(CODE_FONT_SIZE_STEP)
    };
    next.clamp(MIN_CODE_FONT_SIZE, MAX_CODE_FONT_SIZE)
}

fn editor_line_height(font_size: f32) -> f32 {
    (font_size * EDITOR_LINE_HEIGHT_FACTOR)
        .round()
        .max(EDITOR_MIN_LINE_HEIGHT)
}

pub fn update_editor_font_size(appearance: &mut EditorAppearance, size: u32) -> bool {
    let size = size as f32;
    let line_height = editor_line_height(size);
    if appearance.font.size == size && appearance.line_height == line_height {
        return false;
    }
    appearance.font.size = size;
    appearance.line_height = line_height;
    true
}

pub fn color(theme: &ResolvedTheme, key: &str) -> AppResult<Color32> {
    let value = theme
        .colors
        .get(key)
        .ok_or_else(|| AppError::Internal(format!("native theme color is unavailable: {key}")))?;
    parse_color(value, key)
}

fn color_or_root_default(theme: &ResolvedTheme, key: &str) -> AppResult<Color32> {
    if !theme.colors.contains_key(key)
        && let Some((_, value)) = ROOT_DEFAULT_COLORS.iter().find(|(token, _)| *token == key)
    {
        return parse_color(value, key);
    }
    color(theme, key)
}

pub fn parse_color(value: &str, key: &str) -> AppResult<Color32> {
    let value = value.trim();
    if value.eq_ignore_ascii_case("transparent") {
        return Ok(Color32::TRANSPARENT);
    }
    let value = value.strip_prefix('#').ok_or_else(|| {
        AppError::Internal(format!("native theme color format is unsupported: {key}"))
    })?;
    if !value.is_ascii() || !matches!(value.len(), HEX_SHORT | HEX_RGB | HEX_RGBA) {
        return Err(AppError::Internal(format!(
            "native theme color format is unsupported: {key}"
        )));
    }
    let mut channels = [u8::MAX; 4];
    if value.len() == HEX_SHORT {
        for (channel, digit) in channels.iter_mut().zip(value.as_bytes()) {
            *channel = char::from(*digit)
                .to_digit(16)
                .and_then(|digit| u8::try_from(digit).ok())
                .map(|digit| digit * HEX_SHORT_CHANNEL_FACTOR)
                .ok_or_else(|| AppError::Internal(format!("invalid native theme color: {key}")))?;
        }
        return Ok(Color32::from_rgb(channels[0], channels[1], channels[2]));
    }
    for (channel, chunk) in channels
        .iter_mut()
        .zip(value.as_bytes().as_chunks::<HEX_CHANNEL>().0)
    {
        let hex = std::str::from_utf8(chunk)
            .map_err(|_| AppError::Internal("invalid native color encoding".into()))?;
        *channel = u8::from_str_radix(hex, 16)
            .map_err(|_| AppError::Internal(format!("invalid native theme color: {key}")))?;
    }
    Ok(Color32::from_rgba_unmultiplied(
        channels[0],
        channels[1],
        channels[2],
        channels[3],
    ))
}

pub fn shell_colors(theme: &ResolvedTheme) -> AppResult<ShellColors> {
    Ok(ShellColors {
        background: color(theme, "app.background")?,
        foreground: color(theme, "app.foreground")?,
        sidebar: color(theme, "appSidebar.background")?,
        explorer: color_or_root_default(theme, "explorer.background")?,
        muted: color(theme, "appSidebar.iconDefault")?,
        section_header: color_or_root_default(theme, "panel.sectionHeader")?,
        border: color(theme, "app.border")?,
        focus_border: color(theme, "app.focusBorder")?,
        tab_border: color_or_root_default(theme, "tabBar.tabBorder")?,
        tab_bar: color_or_root_default(theme, "tabBar.background")?,
        active_tab: color(theme, "tabBar.tabActiveBackground")?,
        inactive_tab: color(theme, "tabBar.tabInactiveBackground")?,
        active_indicator: color(theme, "tabBar.tabActiveIndicator")?,
        active_tab_foreground: color_or_root_default(theme, "tabBar.tabActiveForeground")?,
        inactive_tab_foreground: color_or_root_default(theme, "tabBar.tabInactiveForeground")?,
        preview_tab_foreground: color_or_root_default(theme, "tabBar.previewForeground")?,
        dirty_dot: color_or_root_default(theme, "tabBar.dirtyDot")?,
        list_hover: color_or_root_default(theme, "list.hoverBackground")?,
        editor_background: color(theme, "editor.background")?,
        editor_foreground: color(theme, "editor.foreground")?,
        drop_target: color_or_root_default(theme, "tabBar.dropTarget")?,
        rail: crate::project_rail::RailColors {
            item_hover: color_or_root_default(theme, "appSidebar.itemHover")?,
            item_active: color_or_root_default(theme, "appSidebar.itemActive")?,
            accent: color_or_root_default(theme, "app.accent")?,
            agent_working: color_or_root_default(theme, "appSidebar.iconAgentWorking")?,
            agent_awaiting: color_or_root_default(theme, "appSidebar.iconAgentAwaiting")?,
            agent_idle: color_or_root_default(theme, "appSidebar.iconAgentIdle")?,
            agent_unknown: color_or_root_default(theme, "appSidebar.iconAgentUnknown")?,
            lanes: crate::project_rail::PROJECT_COLOR_TOKENS
                .iter()
                .map(|token| color_or_root_default(theme, &format!("graph.{token}")))
                .collect::<AppResult<Vec<_>>>()?
                .try_into()
                .map_err(|_| {
                    AppError::Internal("native theme lane colors are incomplete".into())
                })?,
        },
    })
}

pub fn visuals(theme: &ResolvedTheme) -> AppResult<Visuals> {
    let mut visuals = match theme.theme_type {
        ThemeType::Dark => Visuals::dark(),
        ThemeType::Light => Visuals::light(),
    };
    visuals.text_options.color_transfer_function = FontColorTransferFunction::Off;
    let foreground = color(theme, "app.foreground")?;
    let background = color(theme, "app.background")?;
    let button_foreground = color(theme, "button.foreground")?;
    let button_hover = color(theme, "button.hoverBackground")?;
    let input_background = color(theme, "panel.inputBackground")?;
    let input_border = Stroke::new(BORDER_WIDTH, color(theme, "panel.inputBorder")?);
    let shadow = color(theme, "app.shadow")?;
    let corner_radius = CornerRadius::same(WIDGET_CORNER_RADIUS);

    let widgets = &mut visuals.widgets;
    widgets.noninteractive.bg_fill = background;
    widgets.noninteractive.weak_bg_fill = background;
    widgets.noninteractive.bg_stroke = Stroke::new(BORDER_WIDTH, color(theme, "app.border")?);
    widgets.noninteractive.fg_stroke.color = foreground;
    widgets.noninteractive.corner_radius = corner_radius;
    for (state, fill, stroke, text) in [
        (
            &mut widgets.inactive,
            color(theme, "button.background")?,
            input_border,
            button_foreground,
        ),
        (
            &mut widgets.hovered,
            button_hover,
            input_border,
            button_foreground,
        ),
        (
            &mut widgets.active,
            button_hover,
            Stroke::new(BORDER_WIDTH, color(theme, "app.focusBorder")?),
            button_foreground,
        ),
        (
            &mut widgets.open,
            color(theme, "menu.itemHover")?,
            input_border,
            foreground,
        ),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.bg_stroke = stroke;
        state.fg_stroke.color = text;
        state.corner_radius = corner_radius;
    }

    visuals.weak_text_color = Some(color(theme, "appSidebar.iconDefault")?);
    visuals.selection = Selection {
        bg_fill: color(theme, "list.activeBackground")?,
        stroke: Stroke::new(BORDER_WIDTH, color(theme, "list.foreground")?),
    };
    visuals.hyperlink_color = color(theme, "app.accent")?;
    visuals.extreme_bg_color = input_background;
    visuals.text_edit_bg_color = Some(input_background);
    visuals.text_cursor.stroke.color = foreground;
    visuals.warn_fg_color = color(theme, "statusIndicator.warning")?;
    visuals.error_fg_color = color(theme, "statusIndicator.error")?;
    visuals.panel_fill = background;
    visuals.window_fill = color(theme, "menu.background")?;
    visuals.window_stroke = Stroke::new(BORDER_WIDTH, color(theme, "menu.border")?);
    visuals.window_corner_radius = CornerRadius::same(DIALOG_CORNER_RADIUS);
    visuals.window_shadow =
        crate::ui_tokens::css_shadow(DIALOG_SHADOW_OFFSET, DIALOG_SHADOW_BLUR, shadow);
    visuals.menu_corner_radius = corner_radius;
    visuals.popup_shadow =
        crate::ui_tokens::css_shadow(OVERLAY_SHADOW_OFFSET, OVERLAY_SHADOW_BLUR, shadow);
    Ok(visuals)
}

pub fn apply_visuals(context: &egui::Context, visuals: &Visuals) {
    context.all_styles_mut(|style| style.visuals = visuals.clone());
}

/// Sets the body text size to the original `body { font-size: 13px }` (`global.css` 316); other
/// sizes stay with the primitives that state them.
pub fn apply_text_styles(context: &egui::Context) {
    context.all_styles_mut(|style| {
        style
            .text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(BODY_FONT_SIZE));
    });
}

/// Makes label text unselectable like the original `body { user-select: none }` (`global.css`
/// 318), so a click on a row's name reaches the row; labels the original lets the user select
/// opt back in with `Label::selectable(true)`.
pub fn disable_label_text_selection(context: &egui::Context) {
    context.all_styles_mut(|style| style.interaction.selectable_labels = false);
}

/// Leaves the edges of scrolled content as they are: CSS overflow has no fade, egui shades the
/// cut edges of every `ScrollArea` by default.
pub fn disable_scroll_fade(context: &egui::Context) {
    context.all_styles_mut(|style| style.spacing.scroll.fade.strength = 0.0);
}

pub fn editor_appearance(
    theme: &ResolvedTheme,
    settings: &Settings,
) -> AppResult<EditorAppearance> {
    let font_size = settings.editor_font_size as f32;
    Ok(EditorAppearance {
        font: FontId::monospace(font_size),
        line_height: editor_line_height(font_size),
        horizontal_padding: EDITOR_PADDING,
        background: color(theme, "editor.background")?,
        foreground: color(theme, "editor.foreground")?,
        muted: color(theme, "editor.lineNumber")?,
        selection: color(theme, "editor.selection")?,
        cursor: color(theme, "editor.cursor")?,
        current_line: color(theme, "editor.lineHighlight")?,
        line_numbers: settings.editor_line_numbers,
        indent: if settings.editor_insert_spaces {
            " ".repeat(settings.editor_tab_size as usize)
        } else {
            "\t".into()
        },
    })
}

pub fn editor_presentation(settings: &Settings) -> EditorPresentation {
    use crate::editor_surface::{CursorBlinking, CursorStyle, RenderWhitespace};
    use taide_model::settings::{EditorCursorBlinking, EditorCursorStyle, EditorRenderWhitespace};
    EditorPresentation {
        options: EditorDisplayOptions {
            word_wrap: settings.editor_word_wrap,
            suggest_preview: settings.editor_suggest_preview,
            render_whitespace: match settings.editor_render_whitespace {
                EditorRenderWhitespace::None => RenderWhitespace::None,
                EditorRenderWhitespace::Boundary => RenderWhitespace::Boundary,
                EditorRenderWhitespace::Selection => RenderWhitespace::Selection,
                EditorRenderWhitespace::All => RenderWhitespace::All,
            },
            rulers: settings.editor_rulers.clone(),
            cursor_style: match settings.editor_cursor_style {
                EditorCursorStyle::Line => CursorStyle::Line,
                EditorCursorStyle::Block => CursorStyle::Block,
                EditorCursorStyle::Underline => CursorStyle::Underline,
            },
            cursor_blinking: match settings.editor_cursor_blinking {
                EditorCursorBlinking::Blink => CursorBlinking::Blink,
                EditorCursorBlinking::Smooth => CursorBlinking::Smooth,
                EditorCursorBlinking::Phase => CursorBlinking::Phase,
                EditorCursorBlinking::Expand => CursorBlinking::Expand,
                EditorCursorBlinking::Solid => CursorBlinking::Solid,
            },
            smooth_caret: settings.editor_cursor_smooth_caret_animation,
            scroll_beyond_last_line: settings.editor_scroll_beyond_last_line,
            smooth_scrolling: settings.editor_smooth_scrolling,
            bracket_pair_colorization: settings.editor_bracket_pair_colorization,
            bracket_pair_guides: settings.editor_bracket_pair_guides,
            sticky_scroll: settings.editor_sticky_scroll_enabled,
            minimap: settings.editor_minimap,
            ..Default::default()
        },
    }
}

/// Builds the editor presentation of `settings` with the display, bracket, sticky, minimap and
/// overview colors of `theme`, for hosts that do not assemble the presentation themselves.
pub fn editor_presentation_with_colors(
    theme: &ResolvedTheme,
    settings: &Settings,
) -> AppResult<EditorPresentation> {
    let mut presentation = editor_presentation(settings);
    presentation.options.colors = Some(editor_display_colors(theme)?);
    presentation.options.bracket_colors = Some(editor_bracket_colors(theme)?);
    presentation.options.sticky_colors = Some(editor_sticky_colors(theme)?);
    presentation.options.minimap_colors = Some(editor_minimap_colors(theme)?);
    presentation.options.overview_colors = Some(editor_overview_colors(theme)?);
    Ok(presentation)
}

pub fn editor_folding(tier: FileSizeTier) -> bool {
    !matches!(tier, FileSizeTier::Large | FileSizeTier::ReadOnly)
}

pub fn editor_display_colors(
    theme: &ResolvedTheme,
) -> AppResult<crate::editor_display::EditorDisplayColors> {
    const DARK_RULER: Color32 = Color32::from_rgb(90, 90, 90);
    const LIGHT_RULER: Color32 = Color32::from_rgb(211, 211, 211);
    Ok(crate::editor_display::EditorDisplayColors {
        whitespace: color(theme, "editor.whitespace")?,
        ruler: match theme.theme_type {
            ThemeType::Dark => DARK_RULER,
            ThemeType::Light => LIGHT_RULER,
        },
        scrollbar: color(theme, "scrollbar.thumb")?,
        scrollbar_hover: color(theme, "scrollbar.thumbHover")?,
        inactive_selection: color(theme, "editor.inactiveSelection")?,
        active_line_number: color(theme, "editor.lineNumberActive")?,
        shadow: color(theme, "app.shadow")?,
    })
}

pub fn editor_bracket_colors(
    theme: &ResolvedTheme,
) -> AppResult<crate::editor_brackets::EditorBracketColors> {
    const DARK_PALETTE: [Color32; 3] = [
        Color32::from_rgb(255, 215, 0),
        Color32::from_rgb(218, 112, 214),
        Color32::from_rgb(23, 159, 255),
    ];
    const LIGHT_PALETTE: [Color32; 3] = [
        Color32::from_rgb(4, 49, 250),
        Color32::from_rgb(49, 147, 49),
        Color32::from_rgb(123, 56, 20),
    ];
    const UNEXPECTED_ALPHA: u8 = 204;
    const MATCH_BACKGROUND: [u8; 4] = [0, 100, 0, 26];
    Ok(crate::editor_brackets::EditorBracketColors {
        palette: match theme.theme_type {
            ThemeType::Dark => DARK_PALETTE,
            ThemeType::Light => LIGHT_PALETTE,
        },
        unexpected: Color32::from_rgba_unmultiplied(255, 18, 18, UNEXPECTED_ALPHA),
        indent: color(theme, "editor.indentGuide")?,
        active_indent: color(theme, "editor.whitespace")?,
        match_background: Color32::from_rgba_unmultiplied(
            MATCH_BACKGROUND[0],
            MATCH_BACKGROUND[1],
            MATCH_BACKGROUND[2],
            MATCH_BACKGROUND[3],
        ),
        match_border: color(theme, "editor.bracketMatch")?,
    })
}

pub fn editor_sticky_colors(
    theme: &ResolvedTheme,
) -> AppResult<crate::editor_sticky_scroll::EditorStickyColors> {
    const DARK_HOVER: Color32 = Color32::from_rgb(42, 45, 46);
    const LIGHT_HOVER: Color32 = Color32::from_rgb(240, 240, 240);
    Ok(crate::editor_sticky_scroll::EditorStickyColors {
        background: color(theme, "editor.widgetBackground")?,
        border: color(theme, "editor.widgetBorder")?,
        hover: match theme.theme_type {
            ThemeType::Dark => DARK_HOVER,
            ThemeType::Light => LIGHT_HOVER,
        },
        shadow: color(theme, "app.shadow")?,
    })
}

pub fn editor_minimap_colors(
    theme: &ResolvedTheme,
) -> AppResult<crate::editor_minimap::EditorMinimapColors> {
    Ok(crate::editor_minimap::EditorMinimapColors {
        background: color(theme, "editor.background")?,
        selection: color(theme, "editor.selection")?,
        slider: color(theme, "scrollbar.thumb")?,
        slider_hover: color(theme, "scrollbar.thumbHover")?,
        slider_active: color(theme, "scrollbar.thumbHover")?,
    })
}

pub fn editor_diagnostic_colors(
    theme: &ResolvedTheme,
) -> AppResult<crate::editor_diagnostics::DiagnosticColors> {
    const DARK_HINT: [u8; 4] = [238, 238, 238, 179];
    const LIGHT_HINT: Color32 = Color32::from_rgb(108, 108, 108);
    Ok(crate::editor_diagnostics::DiagnosticColors {
        error: color(theme, "statusIndicator.error")?,
        warning: color(theme, "statusIndicator.warning")?,
        information: color(theme, "statusIndicator.info")?,
        hint: match theme.theme_type {
            ThemeType::Dark => Color32::from_rgba_unmultiplied(
                DARK_HINT[0],
                DARK_HINT[1],
                DARK_HINT[2],
                DARK_HINT[3],
            ),
            ThemeType::Light => LIGHT_HINT,
        },
        background: color(theme, "editor.hoverBackground")?,
        foreground: color(theme, "editor.foreground")?,
        border: color(theme, "editor.widgetBorder")?,
    })
}

pub fn editor_overview_colors(
    theme: &ResolvedTheme,
) -> AppResult<crate::editor_overview::OverviewColors> {
    const ERROR_RGBA: [u8; 4] = [255, 18, 18, 179];
    const FIND_RGBA: [u8; 4] = [209, 134, 22, 126];
    const BORDER_RGBA: [u8; 4] = [127, 127, 127, 77];
    let rgba = |channels: [u8; 4]| {
        Color32::from_rgba_unmultiplied(channels[0], channels[1], channels[2], channels[3])
    };
    Ok(crate::editor_overview::OverviewColors {
        error: rgba(ERROR_RGBA),
        warning: color(theme, "statusIndicator.warning")?,
        information: color(theme, "statusIndicator.info")?,
        find: rgba(FIND_RGBA),
        minimap_find: color(theme, "editor.findMatchHighlight")?,
        bracket: Color32::from_gray(160),
        border: rgba(BORDER_RGBA),
    })
}

pub fn editor_problem_colors(theme: &ResolvedTheme) -> AppResult<crate::editor_problems::Colors> {
    Ok(crate::editor_problems::Colors {
        diagnostics: editor_diagnostic_colors(theme)?,
        background: color(theme, "editor.widgetBackground")?,
        heading: color(theme, "app.foreground")?,
        detail: color(theme, "panel.sectionHeader")?,
        hover: color(theme, "list.hoverBackground")?,
        focus: color(theme, "app.focusBorder")?,
    })
}

pub fn editor_location_colors(theme: &ResolvedTheme) -> AppResult<crate::editor_locations::Colors> {
    Ok(crate::editor_locations::Colors {
        border: color(theme, "app.accent")?,
        background: color(theme, "editor.background")?,
        heading_background: color(theme, "editor.widgetBackground")?,
        heading: color(theme, "app.foreground")?,
        detail: color(theme, "panel.sectionHeader")?,
        foreground: color(theme, "editor.foreground")?,
        tree_background: color(theme, "list.background")?,
        selection_background: color(theme, "list.activeBackground")?,
        selection_foreground: color(theme, "list.foreground")?,
        hover_background: color(theme, "list.hoverBackground")?,
        focus: color(theme, "app.focusBorder")?,
        badge: color(theme, "appSidebar.badge")?,
        badge_foreground: color(theme, "button.primaryForeground")?,
        highlight: color(theme, "editor.findMatchHighlight")?,
        highlight_border: color(theme, "editor.findMatch")?,
        link: color(theme, "terminal.linkForeground")?,
    })
}

pub fn editor_documentation_colors(
    theme: &ResolvedTheme,
) -> AppResult<crate::editor_documentation::Colors> {
    Ok(crate::editor_documentation::Colors {
        background: color(theme, "editor.hoverBackground")?,
        foreground: color(theme, "editor.foreground")?,
        border: color(theme, "editor.widgetBorder")?,
        highlight: color(theme, "app.accent")?,
        link: color(theme, "terminal.linkForeground")?,
        code_background: color(theme, "panel.background")?,
        shadow: color(theme, "app.shadow")?,
    })
}

pub fn editor_markdown_colors(theme: &ResolvedTheme) -> AppResult<crate::editor_markup::Colors> {
    Ok(crate::editor_markup::Colors {
        background: color(theme, "editor.background")?,
        foreground: color(theme, "editor.foreground")?,
        border: color(theme, "app.border")?,
        highlight: color(theme, "app.accent")?,
        link: color(theme, "app.accent")?,
        code_background: color(theme, "appSidebar.itemHover")?,
        shadow: color(theme, "app.shadow")?,
    })
}

pub fn banner_appearance(theme: &ResolvedTheme) -> AppResult<BannerAppearance> {
    Ok(BannerAppearance {
        error: color(theme, "statusIndicator.error")?,
        warning: color(theme, "statusIndicator.warning")?,
    })
}

pub fn editor_completion_colors(
    theme: &ResolvedTheme,
) -> AppResult<crate::editor_completion::Colors> {
    let fallback =
        crate::editor_completion::PreviewColors::for_dark_mode(theme.theme_type == ThemeType::Dark);
    let optional = |key: &str| {
        theme
            .colors
            .get(key)
            .map(|value| parse_color(value, key))
            .transpose()
    };
    let preview = crate::editor_completion::PreviewColors {
        foreground: optional("editorGhostText.foreground")?.unwrap_or(fallback.foreground),
        background: optional("editorGhostText.background")?,
        border: optional("editorGhostText.border")?,
    };
    let mut documentation = editor_documentation_colors(theme)?;
    documentation.background = color(theme, "editor.widgetBackground")?;
    Ok(crate::editor_completion::Colors {
        background: documentation.background,
        foreground: color(theme, "editor.foreground")?,
        border: color(theme, "editor.widgetBorder")?,
        selected_background: color(theme, "list.activeBackground")?,
        hover_background: color(theme, "list.hoverBackground")?,
        selected_foreground: color(theme, "list.foreground")?,
        selected_icon: color(theme, "list.foreground")?,
        highlight: color(theme, "app.accent")?,
        selected_highlight: color(theme, "app.accent")?,
        resize: optional("sash.hoverBorder")?
            .or(optional("focusBorder")?)
            .unwrap_or(color(theme, "app.focusBorder")?),
        focus: color(theme, "app.focusBorder")?,
        documentation,
        preview,
    })
}

pub fn message(locale: &ResolvedLocale, key: &str, arguments: &[(&str, &str)]) -> String {
    let mut text = locale
        .messages
        .get(key)
        .cloned()
        .unwrap_or_else(|| key.into());
    for (name, value) in arguments {
        text = text.replace(&format!("{{{{{name}}}}}"), value);
    }
    text
}

#[cfg(test)]
#[path = "presentation-tests.rs"]
mod tests;
