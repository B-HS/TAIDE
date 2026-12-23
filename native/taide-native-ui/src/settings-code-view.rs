use super::*;
use crate::settings_code_controls::{
    Change as CodeChange, Font, Selection, Switch as CodeSwitch, Text, TextDraft,
};
use crate::settings_resources::Resources;

const TEXT_WIDTH: f32 = 224.0;
pub(crate) const OPTION_WIDTH: f32 = 128.0;
pub(crate) const COMBO_INSET_X: f32 = 11.0;
pub(crate) const COMBO_ICON_GAP: f32 = 6.0;
pub(crate) const INPUT_PADDING_X: i8 = 8;
const LIST_PADDING: i8 = 4;
const LIST_ROW_HEIGHT: f32 = 28.0;
const SHELL_INSET_X: f32 = 13.0;
const SHELL_INSET_Y: f32 = 7.0;
const SHELL_CHECK_GAP: f32 = 8.0;
const SHELL_GAP: f32 = 4.0;
const HINT_GAP: f32 = 4.0;
const SYSTEM_FONT_VALUE: &str = "system-default";
const FONT_FILTER: &str = "settings.fontFamilyMonospaceOnly";
const PICKER_EVENTS: egui::EventFilter = egui::EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};
const POPUP_EVENTS: egui::EventFilter = egui::EventFilter {
    tab: true,
    ..PICKER_EVENTS
};

pub(super) struct Appearance {
    pub(super) input_background: Color32,
    pub(super) input_border: Color32,
    pub(super) list_foreground: Color32,
}

impl Appearance {
    pub(super) fn new(theme: &ResolvedTheme) -> AppResult<Self> {
        Ok(Self {
            input_background: color(theme, "panel.inputBackground")?,
            input_border: color(theme, "panel.inputBorder")?,
            list_foreground: color(theme, "list.foreground")?,
        })
    }
}

pub struct State {
    editor_font_size: NumericDraft,
    terminal_font_size: NumericDraft,
    auto_save: NumericDraft,
    tab_size: NumericDraft,
    scrollback: NumericDraft,
    rulers: TextDraft,
    shell: TextDraft,
    editor_font: FontPicker,
    terminal_font: FontPicker,
    whitespace: Picker,
    editor_cursor: Picker,
    editor_blinking: Picker,
    terminal_cursor: Picker,
}

impl State {
    pub(super) fn new(settings: &Settings) -> Self {
        Self {
            editor_font_size: NumericDraft::new(settings.editor_font_size),
            terminal_font_size: NumericDraft::new(settings.terminal_font_size),
            auto_save: NumericDraft::new(settings.auto_save_delay_ms),
            tab_size: NumericDraft::new(settings.editor_tab_size),
            scrollback: NumericDraft::new(settings.terminal_scrollback),
            rulers: TextDraft::new(Text::Rulers.value(settings)),
            shell: TextDraft::new(Text::Shell.value(settings)),
            editor_font: FontPicker::default(),
            terminal_font: FontPicker::default(),
            whitespace: Picker::default(),
            editor_cursor: Picker::default(),
            editor_blinking: Picker::default(),
            terminal_cursor: Picker::default(),
        }
    }

    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        section: Section,
        settings: &Settings,
        ViewContext {
            locale,
            appearance,
            output,
        }: ViewContext<'_>,
        resources: &Resources,
        font_previews: &mut crate::font_preview::Previews,
    ) {
        ui.scope(|ui| {
            ui.visuals_mut().extreme_bg_color = appearance.code.input_background;
            ui.visuals_mut().widgets.inactive.bg_stroke =
                Stroke::new(BORDER_WIDTH, appearance.code.input_border);
            if section == Section::Terminal {
                numeric(
                    ui,
                    Numeric::TerminalFontSize,
                    &mut self.terminal_font_size,
                    settings,
                    locale,
                    appearance,
                    output,
                );
                self.terminal_font.show(
                    ui,
                    Font::Terminal,
                    settings,
                    resources,
                    ViewContext {
                        locale,
                        appearance,
                        output,
                    },
                    font_previews,
                );
                text_field(
                    ui,
                    Text::Shell,
                    &mut self.shell,
                    settings,
                    locale,
                    appearance,
                    output,
                );
                shell_profiles(ui, settings, resources, locale, appearance, output);
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = HINT_GAP;
                    numeric(
                        ui,
                        Numeric::TerminalScrollback,
                        &mut self.scrollback,
                        settings,
                        locale,
                        appearance,
                        output,
                    );
                    hint(ui, "settings.terminalScrollbackHint", locale, appearance);
                });
                option(
                    ui,
                    Selection::TerminalCursor(settings.terminal_cursor_style),
                    &mut self.terminal_cursor,
                    locale,
                    appearance,
                    output,
                );
                code_switch(
                    ui,
                    CodeSwitch::TerminalCursorBlink,
                    settings,
                    locale,
                    appearance,
                    output,
                );
                return;
            }
            numeric(
                ui,
                Numeric::EditorFontSize,
                &mut self.editor_font_size,
                settings,
                locale,
                appearance,
                output,
            );
            self.editor_font.show(
                ui,
                Font::Editor,
                settings,
                resources,
                ViewContext {
                    locale,
                    appearance,
                    output,
                },
                font_previews,
            );
            for field in [
                CodeSwitch::FormatOnSave,
                CodeSwitch::OrganizeImportsOnSave,
                CodeSwitch::FixAllOnSave,
                CodeSwitch::TrimTrailingWhitespaceOnSave,
                CodeSwitch::InsertFinalNewlineOnSave,
                CodeSwitch::EditorConfigEnabled,
                CodeSwitch::EditorCodeLens,
            ] {
                code_switch(ui, field, settings, locale, appearance, output);
            }
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = HINT_GAP;
                numeric(
                    ui,
                    Numeric::AutoSaveDelay,
                    &mut self.auto_save,
                    settings,
                    locale,
                    appearance,
                    output,
                );
                hint(ui, "settings.autoSaveDelayHint", locale, appearance);
            });
            for field in [CodeSwitch::EditorWordWrap, CodeSwitch::EditorLineNumbers] {
                code_switch(ui, field, settings, locale, appearance, output);
            }
            numeric(
                ui,
                Numeric::EditorTabSize,
                &mut self.tab_size,
                settings,
                locale,
                appearance,
                output,
            );
            for field in [
                CodeSwitch::EditorInsertSpaces,
                CodeSwitch::EditorDetectIndentation,
            ] {
                code_switch(ui, field, settings, locale, appearance, output);
            }
            option(
                ui,
                Selection::Whitespace(settings.editor_render_whitespace),
                &mut self.whitespace,
                locale,
                appearance,
                output,
            );
            for field in [
                CodeSwitch::EditorBracketPairColorization,
                CodeSwitch::EditorBracketPairGuides,
            ] {
                code_switch(ui, field, settings, locale, appearance, output);
            }
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = HINT_GAP;
                text_field(
                    ui,
                    Text::Rulers,
                    &mut self.rulers,
                    settings,
                    locale,
                    appearance,
                    output,
                );
                hint(ui, "settings.editorRulersHint", locale, appearance);
            });
            code_switch(
                ui,
                CodeSwitch::EditorFontLigatures,
                settings,
                locale,
                appearance,
                output,
            );
            option(
                ui,
                Selection::EditorCursor(settings.editor_cursor_style),
                &mut self.editor_cursor,
                locale,
                appearance,
                output,
            );
            option(
                ui,
                Selection::EditorBlinking(settings.editor_cursor_blinking),
                &mut self.editor_blinking,
                locale,
                appearance,
                output,
            );
            for field in [
                CodeSwitch::EditorCursorSmoothCaretAnimation,
                CodeSwitch::EditorScrollBeyondLastLine,
                CodeSwitch::EditorSmoothScrolling,
                CodeSwitch::EditorStickyScroll,
                CodeSwitch::EditorSemanticHighlighting,
                CodeSwitch::EditorFormatOnType,
                CodeSwitch::EditorFormatOnPaste,
                CodeSwitch::EditorSuggestPreview,
                CodeSwitch::EmmetEnabled,
                CodeSwitch::EditorDiffHideUnchangedRegions,
                CodeSwitch::EditorDiffShowMoves,
            ] {
                code_switch(ui, field, settings, locale, appearance, output);
            }
        });
    }
}

fn code_switch(
    ui: &mut Ui,
    field: CodeSwitch,
    settings: &Settings,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    output: &mut Output,
) {
    let checked = field.value(settings);
    if switch_control(
        ui,
        field.label(),
        field.description(),
        checked,
        locale,
        appearance,
        output,
    ) {
        output
            .changes
            .push(Change::Code(CodeChange::Switch(field, !checked)));
    }
}

fn hint(ui: &mut Ui, key: &str, locale: &ResolvedLocale, appearance: &super::Appearance) {
    small(ui, message(locale, key, &[]), appearance.muted);
}

/// The name at the start of a `<label>` row, drawn in a `ui` as large as that row. The response
/// covers the row up to the control after the name, so its click is the `<label>`'s.
pub(crate) fn left_label(
    ui: &mut Ui,
    width: f32,
    key: &'static str,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
) -> egui::Response {
    let row = ui.max_rect();
    truncated(
        ui,
        egui::vec2(width, LINE_HEIGHT),
        xs_text(message(locale, key, &[]), appearance.foreground),
    );
    let area = Rect::from_min_size(
        row.min,
        egui::vec2(width + ui.spacing().item_spacing.x, row.height()),
    );
    ui.interact(area, ui.id().with((key, "label")), Sense::CLICK)
}

fn text_field(
    ui: &mut Ui,
    field: Text,
    draft: &mut TextDraft,
    settings: &Settings,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    output: &mut Output,
) {
    let placeholder = match field {
        Text::Rulers => message(locale, "settings.editorRulersPlaceholder", &[]),
        Text::Shell => "/bin/zsh".into(),
    };
    if labeled_text(
        ui,
        field.label(),
        placeholder,
        field.value(settings),
        draft,
        ViewContext {
            locale,
            appearance,
            output,
        },
    )
    .lost_focus()
    {
        output.changes.push(Change::Code(draft.commit(field)));
    }
}

pub(crate) fn labeled_text(
    ui: &mut Ui,
    label_key: &'static str,
    placeholder: String,
    stored: String,
    draft: &mut TextDraft,
    ViewContext {
        locale,
        appearance,
        output: _output,
    }: ViewContext<'_>,
) -> egui::Response {
    draft.sync(stored.clone());
    ui.push_id(label_key, |ui| {
        let width = ui.available_width();
        let input_width = rows::control_width(width, TEXT_WIDTH);
        input_row(ui, width, |ui| {
            ui.spacing_mut().item_spacing.x = CONTROL_GAP;
            let name = left_label(
                ui,
                (width - input_width - CONTROL_GAP).max(0.0),
                label_key,
                locale,
                appearance,
            );
            let id = ui.make_persistent_id((label_key, &stored));
            let response = panel_input(
                ui,
                input_width,
                PanelInput {
                    placeholder: &placeholder,
                    ..PanelInput::new(id, &mut draft.text)
                },
                appearance,
            );
            if name.clicked() {
                response.request_focus();
            }
            #[cfg(any(test, feature = "inspection"))]
            _output.traces.push(Trace::capture(label_key, &response));
            response
        })
    })
    .inner
}

fn shell_profiles(
    ui: &mut Ui,
    settings: &Settings,
    resources: &Resources,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    output: &mut Output,
) {
    let Some(profiles) = resources.shells() else {
        hint(ui, "settings.loading", locale, appearance);
        return;
    };
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = SHELL_GAP;
        ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
            node.set_role(egui::accesskit::Role::List);
        });
        for profile in profiles {
            ui.push_id(("shell-profile", &profile.id), |ui| {
                ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                    node.set_role(egui::accesskit::Role::ListItem);
                });
                let active = settings.shell_override.as_deref() == Some(profile.path.as_str());
                let width = ui.available_width();
                let check_width = if active {
                    CHECK_SIZE + SHELL_CHECK_GAP
                } else {
                    0.0
                };
                let text_width = (width - SHELL_INSET_X / HALF - check_width).max(0.0);
                let mut name = egui::text::LayoutJob::simple(
                    profile.name.clone(),
                    FontId::new(TEXT_SIZE, crate::font_families::medium(ui)),
                    appearance.foreground,
                    text_width,
                );
                name.wrap.max_rows = 1;
                name.wrap.break_anywhere = true;
                for section in &mut name.sections {
                    section.format.line_height = Some(LINE_HEIGHT);
                }
                let mut path = egui::text::LayoutJob::simple(
                    profile.path.clone(),
                    FontId::monospace(TEXT_SIZE),
                    appearance.muted,
                    text_width,
                );
                path.wrap.break_anywhere = true;
                for section in &mut path.sections {
                    section.format.line_height = Some(LINE_HEIGHT);
                }
                let name = ui.fonts_mut(|fonts| fonts.layout_job(name));
                let path = ui.fonts_mut(|fonts| fonts.layout_job(path));
                let height = SHELL_INSET_Y / HALF + name.size().y + path.size().y;
                let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
                let response = ui.interact(rect, ui.make_persistent_id("select"), Sense::click());
                response.widget_info(|| {
                    egui::WidgetInfo::selected(
                        egui::WidgetType::Button,
                        ui.is_enabled(),
                        active,
                        format!("{} {}", profile.name, profile.path),
                    )
                });
                ui.painter().rect(
                    rect,
                    ROW_RADIUS,
                    if response.hovered() {
                        appearance.hover
                    } else if active {
                        appearance.active
                    } else {
                        Color32::TRANSPARENT
                    },
                    Stroke::new(
                        BORDER_WIDTH,
                        if active || response.has_focus() {
                            appearance.focus
                        } else {
                            appearance.border
                        },
                    ),
                    egui::StrokeKind::Inside,
                );
                let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
                let position = rect.min + egui::vec2(SHELL_INSET_X, SHELL_INSET_Y);
                let path_position = position + egui::vec2(0.0, name.size().y);
                line_text::paint(&painter, position, name, appearance.foreground);
                line_text::paint(&painter, path_position, path, appearance.muted);
                if active {
                    check(
                        ui,
                        Rect::from_center_size(
                            egui::pos2(
                                rect.right() - SHELL_INSET_X - CHECK_SIZE * HALF,
                                rect.center().y,
                            ),
                            egui::Vec2::splat(CHECK_SIZE),
                        ),
                        appearance.accent,
                    );
                }
                #[cfg(any(test, feature = "inspection"))]
                output
                    .traces
                    .push(Trace::capture("shell-profile", &response));
                if response.clicked() {
                    output
                        .changes
                        .push(Change::Code(CodeChange::Shell(profile.path.clone())));
                }
            });
        }
    });
}

pub(crate) struct Choice<T> {
    pub(crate) identity: String,
    pub(crate) value: T,
    pub(crate) label: String,
    pub(crate) search: String,
    pub(crate) font: Option<String>,
}

#[derive(Default)]
pub struct Picker {
    open: bool,
    cursor: usize,
    search: String,
    focus_content: bool,
    composing: bool,
    motion: Option<crate::tooltips::motion::Motion>,
    layer: Option<(egui::Context, egui::LayerId)>,
    restore_focus: bool,
    content_focused: bool,
    pub(crate) is_placeholder: bool,
}

pub(crate) struct PickerRequest<'a, T> {
    pub(crate) label_key: &'static str,
    pub(crate) active_text: &'a str,
    pub(crate) active: &'a T,
    pub(crate) choices: &'a [Choice<T>],
    pub(crate) active_font: Option<&'a str>,
    pub(crate) font_previews: Option<&'a mut crate::font_preview::Previews>,
    pub(crate) searchable: bool,
    pub(crate) align: egui::emath::RectAlign,
    /// A press on the name beside the trigger, which its `<label>` passes on to the trigger.
    pub(crate) is_label_clicked: bool,
}

impl Drop for Picker {
    fn drop(&mut self) {
        self.clear_layer();
    }
}

impl Picker {
    #[cfg(any(test, feature = "inspection"))]
    pub fn is_open(&self) -> bool {
        self.open
    }

    #[cfg(any(test, feature = "inspection"))]
    pub fn cursor(&self) -> usize {
        self.cursor
    }

    fn clear_layer(&mut self) {
        if let Some((context, layer)) = self.layer.take() {
            context.set_transform_layer(layer, egui::emath::TSTransform::IDENTITY);
            context.unregister_dismissal_layer(layer.id);
        }
    }

    pub(crate) fn show<T: Clone + PartialEq>(
        &mut self,
        ui: &mut Ui,
        PickerRequest {
            label_key,
            active_text,
            active,
            choices,
            active_font,
            mut font_previews,
            searchable,
            align,
            is_label_clicked,
        }: PickerRequest<'_, T>,
        ViewContext {
            locale,
            appearance,
            output: _output,
        }: ViewContext<'_>,
    ) -> Option<T> {
        let id = ui.make_persistent_id((label_key, "picker"));
        let popup_area = id.with(("popup", ui.ctx().viewport_id()));
        let popup_layer = egui::LayerId::new(egui::Order::Foreground, popup_area);
        let now = ui.input(|input| input.time);
        let started = crate::ui_popover::transition_start(ui.ctx());
        let was_present = self.motion.is_some_and(|motion| motion.is_present(now));
        if self.open || was_present {
            ui.ctx().register_dismissal_layer(popup_area);
        }
        let focused = ui.memory(|memory| memory.focused());
        let owns_focus = focused.is_some_and(|id| {
            ui.ctx().viewport(|viewport| {
                [&viewport.this_pass, &viewport.prev_pass]
                    .into_iter()
                    .find_map(|pass| pass.widgets.get(id))
                    .is_some_and(|widget| widget.layer_id == popup_layer)
            })
        });
        if (self.open || self.motion.is_some())
            && self.content_focused
            && focused.is_some()
            && focused != Some(id)
            && !owns_focus
        {
            self.open = false;
            self.restore_focus = false;
        }
        let mut ime_frame = false;
        if ui.is_enabled() && ui.memory(|memory| memory.has_focus(id.with("search"))) {
            ui.input(|input| {
                for event in &input.events {
                    if let egui::Event::Ime(event) = event {
                        ime_frame = true;
                        match event {
                            egui::ImeEvent::Preedit { text, .. } => {
                                self.composing = !text.is_empty()
                            }
                            egui::ImeEvent::Commit(_) => self.composing = false,
                            _ => {}
                        }
                    }
                }
            });
        } else {
            self.composing = false;
        }
        let keyboard_enabled = ui.is_enabled() && !self.composing && !ime_frame;
        let popup_keyboard = keyboard_enabled
            && owns_focus
            && ui.memory(|memory| memory.allows_interaction(popup_layer));
        let guarded_escape =
            !keyboard_enabled && ui.input(|input| input.key_pressed(egui::Key::Escape));
        let enter = (self.open || was_present)
            && popup_keyboard
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        let escape = (self.open || was_present)
            && popup_keyboard
            && ui.ctx().dismissal_layers().last() == Some(&popup_area)
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        let moves = if (self.open || was_present) && popup_keyboard {
            crate::ui_command_list::take(ui.ctx(), |step| {
                !matches!(
                    step,
                    crate::ui_command_list::Navigation::Activate
                        | crate::ui_command_list::Navigation::Dismiss
                )
            })
        } else {
            Vec::new()
        };
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), COMBO_TRIGGER_HEIGHT),
            Sense::hover(),
        );
        let trigger = ui.interact(rect, id, Sense::click());
        trigger.widget_info(|| {
            let mut info = egui::WidgetInfo::labeled(
                egui::WidgetType::ComboBox,
                ui.is_enabled(),
                message(
                    locale,
                    if searchable {
                        "settings.fontFamilySelectPlaceholder"
                    } else {
                        label_key
                    },
                    &[],
                ),
            );
            info.current_text_value = Some(active_text.into());
            info
        });
        #[cfg(any(test, feature = "inspection"))]
        _output.traces.push(Trace::capture(label_key, &trigger));
        let foreground = crate::ui_button::paint_frame(
            ui,
            &trigger,
            crate::ui_button::Variant::Outline,
            None,
            &appearance.tokens,
        );
        let label_rect = Rect::from_min_size(
            rect.min + egui::vec2(COMBO_INSET_X, (COMBO_TRIGGER_HEIGHT - LINE_HEIGHT) * HALF),
            egui::vec2(
                (rect.width() - COMBO_INSET_X / HALF - CHECK_SIZE - COMBO_ICON_GAP).max(0.0),
                LINE_HEIGHT,
            ),
        );
        font_text(
            ui,
            active_text,
            active_font,
            label_rect,
            if self.is_placeholder {
                appearance.muted
            } else {
                foreground
            },
            font_previews.as_deref_mut(),
            _output,
        );
        let icon = Rect::from_center_size(
            egui::pos2(
                rect.right() - COMBO_INSET_X - CHECK_SIZE * HALF,
                rect.center().y,
            ),
            egui::Vec2::splat(CHECK_SIZE),
        );
        lucide_icons::paint(ui.painter(), icon, Lucide::ChevronDown, appearance.muted);
        let opened_with_arrow = !self.open
            && keyboard_enabled
            && trigger.has_focus()
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown));
        let is_pressed = trigger.clicked() || is_label_clicked || opened_with_arrow;
        if is_pressed {
            self.open = opened_with_arrow || !self.open;
            self.focus_content = self.open;
            if self.open {
                if !was_present {
                    self.search.clear();
                    self.cursor = 0;
                    self.composing = false;
                }
                self.restore_focus = true;
                self.content_focused = false;
            }
            ui.memory_mut(|memory| memory.request_focus_with_filter(id, PICKER_EVENTS));
        }
        let is_opening = is_pressed && self.open;
        let is_pointer_clicked = ui.input(|input| input.pointer.any_click());
        if escape {
            self.open = false;
        }
        if self.open && self.motion.is_none() {
            self.motion = Some(crate::tooltips::motion::Motion::new(true, started));
        }
        if let Some(motion) = &mut self.motion {
            motion.target(self.open, started);
        }
        let present = self.motion.is_some_and(|motion| motion.is_present(now));
        if !present {
            if self.motion.take().is_some() && self.restore_focus && ui.is_enabled() {
                ui.memory_mut(|memory| memory.request_focus_with_filter(id, PICKER_EVENTS));
            }
            self.clear_layer();
            self.focus_content = false;
            self.content_focused = false;
        }
        let mut selected = None;
        let mut rows = Vec::new();
        let mut popup_id = None;
        let enabled = ui.is_enabled();
        let popup = egui::Popup::from_response(&trigger)
            .id(popup_area)
            .open(present)
            .align(align)
            .gap(crate::ui_popover::SIDE_OFFSET)
            .fade_in(false)
            .width(rect.width())
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .frame(egui::Frame::NONE);
        let placement = popup.get_best_align();
        let mut bounds = Vec::new();
        let shown = popup.show(|ui| {
            let layer = ui.layer_id();
            let start = ui
                .ctx()
                .graphics_mut(|graphics| graphics.entry(layer).next_idx());
            if self
                .layer
                .as_ref()
                .is_some_and(|(_, previous)| *previous != layer)
            {
                self.clear_layer();
            }
            self.layer = Some((ui.ctx().clone(), layer));
            ui.ctx().register_dismissal_layer(popup_area);
            let frame = crate::ui_popover::frame(&appearance.tokens)
                .inner_margin(0)
                .show(ui, |ui| {
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .id_salt("dialog")
                            .sense(Sense::focusable_noninteractive()),
                        |ui| {
                            if !enabled {
                                ui.disable();
                            }
                            popup_id = Some(ui.unique_id());
                            ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                                node.set_role(egui::accesskit::Role::Dialog);
                            });
                            ui.set_min_width((rect.width() - BORDER_WIDTH / HALF).max(0.0));
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let mut input_id = None;
                            if searchable {
                                let (row, _) = ui.allocate_exact_size(
                                    egui::vec2(
                                        ui.available_width(),
                                        crate::ui_command_list::INPUT_HEIGHT,
                                    ),
                                    Sense::hover(),
                                );
                                let layout = crate::ui_command_list::paint_input(
                                    ui.painter(),
                                    row,
                                    appearance.tokens.popover_separator,
                                    appearance.foreground,
                                );
                                let placeholder =
                                    message(locale, "settings.fontFamilySearchPlaceholder", &[]);
                                let response = crate::ui_command_list::show_field(
                                    ui,
                                    layout.field,
                                    crate::ui_command_list::field(
                                        &mut self.search,
                                        id.with("search"),
                                        crate::ui_command_list::TextSize::Xs,
                                        appearance.foreground,
                                        &placeholder,
                                    ),
                                    appearance.muted,
                                );
                                input_id = Some(response.id);
                                bounds.push((response.id, response.rect));
                                #[cfg(any(test, feature = "inspection"))]
                                _output
                                    .traces
                                    .push(Trace::capture("font-search", &response));
                                if self.focus_content
                                    && !is_pointer_clicked
                                    && ui.is_visible()
                                    && !ui.is_sizing_pass()
                                    && ui.is_enabled()
                                {
                                    ui.memory_mut(|memory| {
                                        memory.request_focus_with_filter(response.id, POPUP_EVENTS)
                                    });
                                    ui.ctx().request_repaint();
                                    self.focus_content = false;
                                    self.content_focused = true;
                                }
                                if response.changed() {
                                    self.cursor = 0;
                                }
                                ui.memory_mut(|memory| {
                                    memory.set_focus_lock_filter(response.id, POPUP_EVENTS)
                                });
                            }
                            for (index, choice) in choices.iter().enumerate() {
                                let score = if self.search.is_empty() {
                                    1.0
                                } else {
                                    crate::command_score::score(
                                        crate::settings_code_controls::trim_text(&choice.search),
                                        &self.search,
                                    )
                                };
                                if score > 0.0 {
                                    rows.push((index, score));
                                }
                            }
                            if !self.search.is_empty() {
                                rows.sort_by(|left, right| right.1.total_cmp(&left.1));
                            }
                            self.cursor = self.cursor.min(rows.len().saturating_sub(1));
                            if ui.is_enabled() {
                                for step in &moves {
                                    if let Some(row) = crate::ui_command_list::target(
                                        Some(self.cursor),
                                        rows.len(),
                                        *step,
                                    ) {
                                        self.cursor = row;
                                    }
                                }
                                if enter && let Some((index, _)) = rows.get(self.cursor) {
                                    selected = Some(choices[*index].value.clone());
                                }
                            }
                            let mut list_id = None;
                            let mut option_ids = Vec::new();
                            egui::ScrollArea::vertical()
                                .id_salt((label_key, "options"))
                                .max_height(COMBO_HEIGHT)
                                .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
                                .show(ui, |ui| {
                                    let group_padding =
                                        if rows.is_empty() { 0 } else { LIST_PADDING };
                                    egui::Frame::NONE
                                        .inner_margin(group_padding)
                                        .show(ui, |ui| {
                                            list_id = Some(ui.unique_id());
                                            ui.ctx().accesskit_node_builder(
                                                ui.unique_id(),
                                                |node| {
                                                    node.set_role(egui::accesskit::Role::ListBox);
                                                    node.set_label("Suggestions");
                                                },
                                            );
                                            ui.spacing_mut().item_spacing.y = 0.0;
                                            if rows.is_empty() && searchable {
                                                crate::ui_command_list::empty(
                                                    ui,
                                                    &message(
                                                        locale,
                                                        "settings.fontFamilyNoResults",
                                                        &[],
                                                    ),
                                                    crate::ui_command_list::Empty::Compact,
                                                    appearance.muted,
                                                );
                                            }
                                            for (row, (index, _)) in rows.iter().enumerate() {
                                                let choice = &choices[*index];
                                                ui.push_id((label_key, &choice.identity), |ui| {
                                                    let (rect, _) = ui.allocate_exact_size(
                                                        egui::vec2(
                                                            ui.available_width(),
                                                            LIST_ROW_HEIGHT,
                                                        ),
                                                        Sense::hover(),
                                                    );
                                                    let response = ui.interact(
                                                        rect,
                                                        id.with(("option", &choice.identity)),
                                                        Sense::CLICK,
                                                    );
                                                    bounds.push((response.id, response.rect));
                                                    option_ids.push(response.id);
                                                    response.widget_info(|| {
                                                        egui::WidgetInfo::labeled(
                                                            egui::WidgetType::SelectableLabel,
                                                            ui.is_enabled(),
                                                            &choice.label,
                                                        )
                                                    });
                                                    if row == self.cursor {
                                                        crate::ui_command_list::paint_selected(
                                                            ui.painter(),
                                                            rect,
                                                            1.0,
                                                            &appearance.tokens,
                                                        );
                                                    }
                                                    let check_width = if &choice.value == active {
                                                        CHECK_SIZE + f32::from(INPUT_PADDING_X)
                                                    } else {
                                                        0.0
                                                    };
                                                    let label_rect = Rect::from_min_size(
                                                        rect.min
                                                            + egui::vec2(
                                                                f32::from(INPUT_PADDING_X),
                                                                (LIST_ROW_HEIGHT - LINE_HEIGHT)
                                                                    * HALF,
                                                            ),
                                                        egui::vec2(
                                                            (rect.width()
                                                                - f32::from(INPUT_PADDING_X)
                                                                    / HALF
                                                                - check_width)
                                                                .max(0.0),
                                                            LINE_HEIGHT,
                                                        ),
                                                    );
                                                    font_text(
                                                        ui,
                                                        &choice.label,
                                                        choice.font.as_deref(),
                                                        label_rect,
                                                        if row == self.cursor {
                                                            appearance.code.list_foreground
                                                        } else {
                                                            appearance.foreground
                                                        },
                                                        font_previews.as_deref_mut(),
                                                        _output,
                                                    );
                                                    if &choice.value == active {
                                                        check(
                                                            ui,
                                                            Rect::from_center_size(
                                                                egui::pos2(
                                                                    response.rect.right()
                                                                        - f32::from(
                                                                            INPUT_PADDING_X,
                                                                        )
                                                                        - CHECK_SIZE * HALF,
                                                                    response.rect.center().y,
                                                                ),
                                                                egui::Vec2::splat(CHECK_SIZE),
                                                            ),
                                                            appearance.accent,
                                                        );
                                                    }
                                                    #[cfg(any(test, feature = "inspection"))]
                                                    _output.traces.push(Trace::capture(
                                                        "picker-option",
                                                        &response,
                                                    ));
                                                    if response.hovered()
                                                        && ui.input(|input| {
                                                            input.pointer.delta()
                                                                != egui::Vec2::ZERO
                                                        })
                                                    {
                                                        self.cursor = row;
                                                    }
                                                    if response.clicked() {
                                                        selected = Some(choice.value.clone());
                                                    }
                                                    if row == self.cursor && !moves.is_empty() {
                                                        response.scroll_to_me(None);
                                                    }
                                                });
                                            }
                                        });
                                });
                            for (row, option) in option_ids.iter().enumerate() {
                                ui.ctx().accesskit_node_builder(*option, |node| {
                                    node.set_role(egui::accesskit::Role::ListBoxOption);
                                    node.clear_toggled();
                                    node.set_selected(row == self.cursor);
                                });
                            }
                            let selected_id =
                                option_ids.get(self.cursor).map(|id| id.accesskit_id());
                            if let Some(list) = list_id {
                                ui.ctx().accesskit_node_builder(list, |node| {
                                    if let Some(selected) = selected_id {
                                        node.set_active_descendant(selected);
                                    } else {
                                        node.clear_active_descendant();
                                    }
                                });
                                if let Some(input) = input_id {
                                    ui.ctx().accesskit_node_builder(input, |node| {
                                        node.set_role(egui::accesskit::Role::EditableComboBox);
                                        node.set_auto_complete(egui::accesskit::AutoComplete::List);
                                        node.set_expanded(true);
                                        node.set_controls(vec![list.accesskit_id()]);
                                        node.set_label(message(
                                            locale,
                                            "settings.fontFamilySearchPlaceholder",
                                            &[],
                                        ));
                                        if let Some(selected) = selected_id {
                                            node.set_active_descendant(selected);
                                        } else {
                                            node.clear_active_descendant();
                                        }
                                    });
                                }
                            }
                            if let Some(list) = list_id
                                && let Some(response) = ui.ctx().read_response(list)
                            {
                                bounds.push((list, response.rect));
                            }
                            let dialog = ui.response();
                            dialog.widget_info(|| {
                                let mut info = egui::WidgetInfo::new(egui::WidgetType::Other);
                                info.enabled = ui.is_enabled();
                                info
                            });
                            ui.ctx().accesskit_node_builder(dialog.id, |node| {
                                node.set_role(egui::accesskit::Role::Dialog);
                            });
                            if !searchable
                                && ui.is_visible()
                                && !ui.is_sizing_pass()
                                && ui.is_enabled()
                            {
                                if self.focus_content && !is_pointer_clicked {
                                    ui.memory_mut(|memory| {
                                        memory.request_focus_with_filter(dialog.id, POPUP_EVENTS)
                                    });
                                    self.focus_content = false;
                                    self.content_focused = true;
                                    ui.ctx().request_repaint();
                                }
                                ui.memory_mut(|memory| {
                                    memory.set_focus_lock_filter(dialog.id, POPUP_EVENTS)
                                });
                            }
                        },
                    );
                });
            let end = ui
                .ctx()
                .graphics_mut(|graphics| graphics.entry(layer).next_idx());
            (layer, start, end, frame.response.rect)
        });
        if let Some(popup) = &shown
            && !is_opening
            && popup.response.should_close()
        {
            let outside_click =
                popup.response.clicked_elsewhere() && ui.input(|input| input.pointer.any_click());
            if !guarded_escape || outside_click {
                self.open = false;
                if outside_click {
                    self.restore_focus = false;
                }
            }
        }
        if selected.is_some() {
            self.open = false;
        }
        if let Some(motion) = &mut self.motion {
            motion.target(self.open, started);
        }
        if let Some(shown) = &shown
            && let Some(motion) = self.motion
        {
            let sample = motion.sample_popup(now);
            #[cfg(any(test, feature = "inspection"))]
            _output.popup_traces.push(super::PopupTrace {
                field: label_key,
                open: self.open,
                opacity: sample.opacity,
                scale: sample.scale,
                active: sample.active,
            });
            if sample.active {
                ui.ctx().request_repaint();
            }
            let (layer, start, end, rect) = shown.inner;
            let (pivot, _) = placement.pivot_pos(&trigger.rect, crate::ui_popover::SIDE_OFFSET);
            let transform = sample.transform(pivot.pos_in_rect(&rect));
            ui.ctx().set_transform_layer(layer, transform);
            if let Some(dialog) = popup_id {
                bounds.push((dialog, rect));
                #[cfg(any(test, feature = "inspection"))]
                if let Some(mut response) = ui.ctx().read_response(dialog) {
                    response.rect = transform * rect;
                    _output
                        .traces
                        .push(Trace::capture("picker-dialog", &response));
                }
            }
            for (node_id, rect) in bounds {
                let rect = transform * rect;
                ui.ctx().accesskit_node_builder(node_id, |node| {
                    node.set_bounds(egui::accesskit::Rect {
                        x0: rect.left().into(),
                        y0: rect.top().into(),
                        x1: rect.right().into(),
                        y1: rect.bottom().into(),
                    })
                });
            }
            crate::ui_popover::fade(ui.ctx(), layer, start.0..end.0, &sample);
        }
        ui.ctx().accesskit_node_builder(id, |node| {
            node.clear_toggled();
            node.set_expanded(self.open);
            node.set_has_popup(egui::accesskit::HasPopup::Dialog);
            if let Some(popup) = popup_id {
                node.set_controls(vec![popup.accesskit_id()]);
            } else {
                node.clear_controls();
            }
        });
        if !searchable {
            ui.memory_mut(|memory| memory.set_focus_lock_filter(id, PICKER_EVENTS));
        }
        selected
    }
}

struct FontPicker {
    picker: Picker,
    monospace_only: bool,
}

impl Default for FontPicker {
    fn default() -> Self {
        Self {
            picker: Picker::default(),
            monospace_only: true,
        }
    }
}

impl FontPicker {
    fn show(
        &mut self,
        ui: &mut Ui,
        field: Font,
        settings: &Settings,
        resources: &Resources,
        ViewContext {
            locale,
            appearance,
            output,
        }: ViewContext<'_>,
        font_previews: &mut crate::font_preview::Previews,
    ) {
        let Some(fonts) = resources.fonts() else {
            hint(ui, "settings.loading", locale, appearance);
            return;
        };
        ui.push_id(field.label(), |ui| {
            ui.scope(|ui| {
                ui.spacing_mut().item_spacing.y = PICKER_GAP;
                let label = message(locale, field.label(), &[]);
                let filter_label = message(locale, FONT_FILTER, &[]);
                let filter_width = rows::text_width(ui, &filter_label) + SWITCH_WIDTH + PICKER_GAP;
                let beside = rows::width_beside(ui, [label.as_str()], filter_width);
                let filter_width = filter_width.min(ui.available_width());
                let label_width = beside.unwrap_or_else(|| ui.available_width());
                let label_height = small_height(ui, &label, appearance.foreground, label_width);
                let row = egui::vec2(ui.available_width(), label_height.max(SWITCH_HEIGHT));
                let layout = if beside.is_some() {
                    egui::Layout::left_to_right(Align::Center)
                } else {
                    egui::Layout::top_down(Align::Min)
                };
                ui.allocate_ui_with_layout(row, layout, |ui| {
                    let name = egui::vec2(label_width, label_height);
                    ui.allocate_ui_with_layout(name, egui::Layout::top_down(Align::Min), |ui| {
                        ui.set_min_width(label_width);
                        small(ui, label, appearance.foreground);
                    });
                    ui.allocate_ui_with_layout(
                        egui::vec2(filter_width, SWITCH_HEIGHT),
                        egui::Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_width(filter_width);
                            if switch_row(
                                ui,
                                SwitchRow {
                                    label_key: FONT_FILTER,
                                    name: (&filter_label, appearance.muted),
                                    hints: &[],
                                    gap: PICKER_GAP,
                                    state: SwitchState {
                                        checked: self.monospace_only,
                                        enabled: true,
                                    },
                                },
                                output,
                            ) {
                                self.monospace_only = !self.monospace_only;
                            }
                            #[cfg(any(test, feature = "inspection"))]
                            if let Some(trace) = output.traces.last_mut() {
                                trace.field = match field {
                                    Font::Editor => "editor-monospace-filter",
                                    Font::Terminal => "terminal-monospace-filter",
                                };
                            }
                        },
                    );
                });
                let mut choices = vec![Choice {
                    identity: SYSTEM_FONT_VALUE.into(),
                    value: None,
                    label: message(locale, "settings.fontFamilySystemDefault", &[]),
                    search: SYSTEM_FONT_VALUE.into(),
                    font: None,
                }];
                choices.extend(
                    fonts
                        .iter()
                        .filter(|font| !self.monospace_only || font.monospaced)
                        .map(|font| Choice {
                            identity: font.name.clone(),
                            value: Some(font.name.clone()),
                            label: font.name.clone(),
                            search: font.name.clone(),
                            font: Some(font.name.clone()),
                        }),
                );
                let active = field.value(settings).map(str::to_owned);
                let display = active
                    .clone()
                    .unwrap_or_else(|| message(locale, "settings.fontFamilySystemDefault", &[]));
                if let Some(value) = self.picker.show(
                    ui,
                    PickerRequest {
                        label_key: field.label(),
                        active_text: &display,
                        active: &active,
                        choices: &choices,
                        active_font: active.as_deref(),
                        font_previews: Some(font_previews),
                        searchable: true,
                        align: egui::emath::RectAlign::BOTTOM_START,
                        is_label_clicked: false,
                    },
                    ViewContext {
                        locale,
                        appearance,
                        output,
                    },
                ) {
                    output
                        .changes
                        .push(Change::Code(CodeChange::Font(field, value)));
                }
            });
        });
    }
}

fn font_text(
    ui: &Ui,
    value: &str,
    family: Option<&str>,
    rect: Rect,
    foreground: Color32,
    previews: Option<&mut crate::font_preview::Previews>,
    output: &mut Output,
) {
    if let Some(family) = family
        && let Some(previews) = previews
    {
        if let Err(error) = previews.paint(
            ui,
            &crate::font_preview::Text {
                family,
                value,
                rect,
                size: TEXT_SIZE,
                foreground,
            },
        ) {
            output.error = Some(error);
        }
        return;
    }
    text(ui, value, rect.min, rect.width(), foreground);
}

fn option(
    ui: &mut Ui,
    current: Selection,
    picker: &mut Picker,
    locale: &ResolvedLocale,
    appearance: &super::Appearance,
    output: &mut Output,
) {
    let choices = current
        .choices()
        .iter()
        .map(|value| Choice {
            identity: value.option_label().into(),
            value: *value,
            label: message(locale, value.option_label(), &[]),
            search: String::new(),
            font: None,
        })
        .collect::<Vec<_>>();
    if let Some(value) = option_row(
        ui,
        current.label(),
        &message(locale, current.option_label(), &[]),
        &current,
        &choices,
        picker,
        ViewContext {
            locale,
            appearance,
            output,
        },
    ) {
        output
            .changes
            .push(Change::Code(CodeChange::Selection(value)));
    }
}

pub(super) fn option_row<T: Clone + PartialEq>(
    ui: &mut Ui,
    label_key: &'static str,
    active_text: &str,
    active: &T,
    choices: &[Choice<T>],
    picker: &mut Picker,
    ViewContext {
        locale,
        appearance,
        output,
    }: ViewContext<'_>,
) -> Option<T> {
    ui.push_id(label_key, |ui| {
        let row = egui::vec2(ui.available_width(), COMBO_TRIGGER_HEIGHT);
        let option_width = rows::control_width(row.x, OPTION_WIDTH);
        let layout = egui::Layout::left_to_right(Align::Center);
        ui.allocate_ui_with_layout(row, layout, |ui| {
            let name = left_label(
                ui,
                (row.x - option_width - CONTROL_GAP).max(0.0),
                label_key,
                locale,
                appearance,
            );
            ui.allocate_ui_with_layout(
                egui::vec2(option_width, COMBO_TRIGGER_HEIGHT),
                egui::Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(option_width);
                    picker.show(
                        ui,
                        PickerRequest {
                            label_key,
                            active_text,
                            active,
                            choices,
                            active_font: None,
                            font_previews: None,
                            searchable: false,
                            align: egui::emath::RectAlign::BOTTOM_END,
                            is_label_clicked: name.clicked(),
                        },
                        ViewContext {
                            locale,
                            appearance,
                            output,
                        },
                    )
                },
            )
            .inner
        })
        .inner
    })
    .inner
}
