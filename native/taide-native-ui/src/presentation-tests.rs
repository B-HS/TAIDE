use super::*;

const PREVIOUS_EGUI_BODY_SIZE: f32 = 12.5;
const CSS_BODY_SIZE: f32 = 13.0;
const THEME_COLOR: &str = "#102030";
const MALFORMED_COLOR: &str = "red";
const ROOT_TAB_BORDER: Color32 = Color32::from_rgb(0x31, 0x32, 0x44);
const ROOT_FIRST_LANE: Color32 = Color32::from_rgb(0xf5, 0xe0, 0xdc);
const REMOTE_REQUIRED_SHELL_TOKENS: [&str; 11] = [
    "app.background",
    "app.foreground",
    "appSidebar.background",
    "appSidebar.iconDefault",
    "app.border",
    "app.focusBorder",
    "tabBar.tabActiveBackground",
    "tabBar.tabInactiveBackground",
    "tabBar.tabActiveIndicator",
    "editor.background",
    "editor.foreground",
];

fn synthetic_theme<'a>(colors: impl IntoIterator<Item = (&'a str, &'a str)>) -> ResolvedTheme {
    let colors: serde_json::Map<String, serde_json::Value> = colors
        .into_iter()
        .map(|(key, value)| (key.into(), value.into()))
        .collect();
    serde_json::from_value(serde_json::json!({
        "id": "synthetic",
        "name": "synthetic",
        "type": "dark",
        "colors": colors,
        "syntax": {},
        "terminal": {}
    }))
    .unwrap()
}

fn root_default_fields(colors: &ShellColors) -> Vec<Color32> {
    let rail = colors.rail;
    [
        rail.accent,
        rail.item_hover,
        rail.item_active,
        rail.agent_working,
        rail.agent_awaiting,
        rail.agent_idle,
        rail.agent_unknown,
        colors.tab_border,
        colors.drop_target,
        colors.active_tab_foreground,
        colors.inactive_tab_foreground,
        colors.preview_tab_foreground,
        colors.dirty_dot,
        colors.list_hover,
        colors.section_header,
        colors.explorer,
        colors.tab_bar,
    ]
    .into_iter()
    .chain(rail.lanes)
    .collect()
}

#[test]
fn shell_colors는_동결뒤_추가된_색이_없을때만_root_기본색을_쓴다() {
    let theme_color = parse_color(THEME_COLOR, "synthetic").unwrap();
    let partial = synthetic_theme(REMOTE_REQUIRED_SHELL_TOKENS.map(|key| (key, THEME_COLOR)));
    let colors = shell_colors(&partial).unwrap();
    let root_defaults: Vec<_> = ROOT_DEFAULT_COLORS
        .iter()
        .map(|(key, value)| parse_color(value, key).unwrap())
        .collect();
    assert_eq!(root_default_fields(&colors), root_defaults);
    assert_eq!(colors.tab_border, ROOT_TAB_BORDER);
    assert_eq!(colors.rail.lanes[0], ROOT_FIRST_LANE);
    for required in [
        colors.background,
        colors.foreground,
        colors.sidebar,
        colors.muted,
        colors.border,
        colors.focus_border,
        colors.active_tab,
        colors.inactive_tab,
        colors.active_indicator,
        colors.editor_background,
        colors.editor_foreground,
    ] {
        assert_eq!(required, theme_color);
    }

    let complete = synthetic_theme(
        REMOTE_REQUIRED_SHELL_TOKENS
            .into_iter()
            .chain(ROOT_DEFAULT_COLORS.iter().map(|(key, _)| *key))
            .map(|key| (key, THEME_COLOR)),
    );
    let colors = shell_colors(&complete).unwrap();
    assert!(
        root_default_fields(&colors)
            .into_iter()
            .all(|color| color == theme_color)
    );

    let malformed = synthetic_theme(
        REMOTE_REQUIRED_SHELL_TOKENS
            .map(|key| (key, THEME_COLOR))
            .into_iter()
            .chain([("tabBar.tabBorder", MALFORMED_COLOR)]),
    );
    assert!(shell_colors(&malformed).is_err());
    let missing_required = synthetic_theme(
        REMOTE_REQUIRED_SHELL_TOKENS[1..]
            .iter()
            .map(|key| (*key, THEME_COLOR)),
    );
    assert!(shell_colors(&missing_required).is_err());
}

#[test]
fn apply_text_styles는_모든_테마_style의_body를_원본_본문_13px_비례_글꼴로_둔다() {
    let context = egui::Context::default();
    context.all_styles_mut(|style| {
        style.text_styles.insert(
            egui::TextStyle::Body,
            FontId::monospace(PREVIOUS_EGUI_BODY_SIZE),
        );
    });
    let heading = context.global_style().text_styles[&egui::TextStyle::Heading].clone();

    apply_text_styles(&context);

    assert_eq!(BODY_FONT_SIZE, CSS_BODY_SIZE);
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let style = context.style_of(theme);
        assert_eq!(
            style.text_styles[&egui::TextStyle::Body],
            FontId::proportional(CSS_BODY_SIZE)
        );
        assert_eq!(style.text_styles[&egui::TextStyle::Heading], heading);
    }
    let visuals = Visuals::light();
    apply_visuals(&context, &visuals);
    assert_eq!(
        context.global_style().text_styles[&egui::TextStyle::Body],
        FontId::proportional(CSS_BODY_SIZE)
    );
}

#[test]
fn disable_label_text_selection은_모든_테마_style의_label_선택을_끄고_테마가_바뀌어도_유지한다() {
    let context = egui::Context::default();
    assert!(context.global_style().interaction.selectable_labels);

    disable_label_text_selection(&context);

    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        assert!(!context.style_of(theme).interaction.selectable_labels);
    }
    apply_visuals(&context, &Visuals::light());
    assert!(!context.global_style().interaction.selectable_labels);
}

#[test]
fn disable_scroll_fade는_원본_scroll_container처럼_스크롤_영역_가장자리를_흐리지_않게_한다() {
    let context = egui::Context::default();
    disable_scroll_fade(&context);
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        assert_eq!(context.style_of(theme).spacing.scroll.fade.strength, 0.0);
    }
}

const EDITOR_BASE_TOKENS: [(&str, &str); 12] = [
    ("editor.background", "#010203"),
    ("editor.foreground", "#111213"),
    ("editor.selection", "#212223"),
    ("editor.inactiveSelection", "#313233"),
    ("editor.cursor", "#414243"),
    ("editor.lineHighlight", "#515253"),
    ("editor.lineNumber", "#616263"),
    ("editor.lineNumberActive", "#717273"),
    ("editor.whitespace", "#818283"),
    ("scrollbar.thumb", "#919293"),
    ("scrollbar.thumbHover", "#a1a2a3"),
    ("app.shadow", "#b1b2b3"),
];

fn editor_base_color(token: &str) -> Color32 {
    let (_, value) = EDITOR_BASE_TOKENS
        .iter()
        .find(|(key, _)| *key == token)
        .unwrap();
    parse_color(value, token).unwrap()
}

#[test]
fn 편집기_기본_색은_원본_monaco_theme_매핑의_토큰에서_읽는다() {
    let theme = synthetic_theme(EDITOR_BASE_TOKENS);
    let appearance = editor_appearance(&theme, &Settings::default()).unwrap();
    assert_eq!(
        [
            appearance.background,
            appearance.foreground,
            appearance.selection,
            appearance.cursor,
            appearance.current_line,
            appearance.muted,
        ],
        [
            "editor.background",
            "editor.foreground",
            "editor.selection",
            "editor.cursor",
            "editor.lineHighlight",
            "editor.lineNumber",
        ]
        .map(editor_base_color)
    );
    #[cfg(feature = "native-host")]
    {
        let display = editor_display_colors(&theme).unwrap();
        assert_eq!(
            [
                display.inactive_selection,
                display.active_line_number,
                display.shadow
            ],
            [
                "editor.inactiveSelection",
                "editor.lineNumberActive",
                "app.shadow"
            ]
            .map(editor_base_color)
        );
    }
}

#[test]
fn 모든_내장_테마와_가져온_테마의_글자는_원본_antialiased처럼_덮인_만큼만_칠한다() {
    let state = taide_runtime::AppState::new(taide_model::paths::AppPaths::new(
        std::env::temp_dir().join(format!(
            "taide-text-weight-{}",
            taide_model::ids::ProjectId::new()
        )),
    ));
    let themes = taide_runtime::theme_actions::theme_list(&state).unwrap();
    let types = themes
        .iter()
        .map(|summary| {
            let theme =
                taide_runtime::theme_actions::theme_get(&state, summary.id.clone()).unwrap();
            let visuals = visuals(&theme).unwrap();
            assert_eq!(
                visuals.text_options.color_transfer_function,
                egui::epaint::FontColorTransferFunction::Off,
                "{}",
                summary.id
            );
            assert!(visuals.text_options.font_hinting, "{}", summary.id);
            matches!(theme.theme_type, ThemeType::Dark)
        })
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(types.len(), 2);
}
