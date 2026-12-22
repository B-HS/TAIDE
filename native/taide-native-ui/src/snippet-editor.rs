#[cfg(any(test, feature = "inspection"))]
use std::collections::HashMap;
use std::sync::Arc;

#[cfg(any(test, feature = "inspection"))]
use egui::Id;
use egui::{Align, AtomExt, Color32, FontId, Rect, Response, RichText, Stroke, Ui};
use taide_model::{
    error::{AppError, AppResult},
    locale::ResolvedLocale,
    theme::ResolvedTheme,
};

use crate::{
    icons::{Icon, Icons},
    modal,
    presentation::{color, message},
    settings_owner::Owner,
    settings_view::{
        self,
        code_view::{Choice, OPTION_WIDTH, Picker, PickerRequest, left_label},
    },
    snippet_draft::{Draft, LANGUAGE_IDS, Validation},
    snippet_edit::{Kind, Outcome, Reply, Request},
    snippet_editor_state::{Navigation, State},
    tooltip_trigger::Trigger,
    ui_button::{self, Size, Spec, Variant},
    ui_dialog,
    ui_tokens::Tokens,
};

const HEADER_X: i8 = 24;
const HEADER_Y: i8 = 16;
const SIDEBAR_WIDTH: f32 = 256.0;
const SIDEBAR_PADDING: i8 = 16;
const BODY_X: i8 = 24;
const BODY_Y: i8 = 16;
const CARD_PADDING: i8 = 12;
const CARD_RADIUS: u8 = 6;
const INPUT_RADIUS: u8 = 4;
const BORDER: f32 = 1.0;
const SIDES: f32 = 2.0;
const FONT: f32 = 12.0;
const TITLE_FONT: f32 = 14.0;
const HINT_FONT: f32 = 11.0;
const LINE_HEIGHT: f32 = 16.0;
const FIELD_GAP: f32 = 4.0;
const ROW_GAP: f32 = 8.0;
const CARD_GAP: f32 = 12.0;
const HEADER_GAP: f32 = 16.0;
const BUTTON_HEIGHT: f32 = 32.0;
const SMALL_BUTTON_HEIGHT: f32 = 24.0;
const FILE_ROW_HEIGHT: f32 = 30.0;
const FILE_ROW_Y: f32 = 6.0;
const BUTTON_X: f32 = 12.0;
const SMALL_ICON_SIZE: f32 = 14.0;
const INPUT_X: i8 = 8;
const INPUT_Y: i8 = 4;
const BODY_ROWS: usize = 4;
const BODY_HEIGHT: f32 = 64.0;
const TRASH_TOP: f32 = 20.0;
const TITLE_LINE_HEIGHT: f32 = 20.0;
const DISABLED_OPACITY: f32 = 0.5;
const OPTION_GAP: f32 = 12.0;
const NEW_FILE_LANGUAGE: &str = "snippetEditor.newFileLanguagePlaceholder";

pub struct Appearance {
    tokens: Tokens,
    background: Color32,
    foreground: Color32,
    muted: Color32,
    border: Color32,
    input: Color32,
    input_border: Color32,
    active: Color32,
    hover: Color32,
    focus: Color32,
    error: Color32,
}

impl Appearance {
    pub fn new(theme: &ResolvedTheme) -> AppResult<Self> {
        Ok(Self {
            tokens: Tokens::new(theme)?,
            background: color(theme, "app.background")?,
            foreground: color(theme, "app.foreground")?,
            muted: color(theme, "appSidebar.iconDefault")?,
            border: color(theme, "app.border")?,
            input: color(theme, "panel.inputBackground")?,
            input_border: color(theme, "panel.inputBorder")?,
            active: color(theme, "appSidebar.itemActive")?,
            hover: color(theme, "appSidebar.itemHover")?,
            focus: color(theme, "app.focusBorder")?,
            error: color(theme, "statusIndicator.error")?,
        })
    }

    fn apply(&self, ui: &mut Ui) {
        ui.visuals_mut().override_text_color = Some(self.foreground);
        ui.visuals_mut().extreme_bg_color = self.input;
        ui.visuals_mut().disabled_alpha = DISABLED_OPACITY;
        ui.visuals_mut().widgets.inactive.bg_fill = self.background;
        ui.visuals_mut().widgets.inactive.weak_bg_fill = self.background;
        ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(BORDER, self.border);
        ui.visuals_mut().widgets.hovered.bg_fill = self.hover;
        ui.visuals_mut().widgets.hovered.weak_bg_fill = self.hover;
        ui.visuals_mut().widgets.active.bg_fill = self.active;
        ui.visuals_mut().widgets.active.weak_bg_fill = self.active;
        ui.spacing_mut().item_spacing = egui::vec2(ROW_GAP, ROW_GAP);
        ui.spacing_mut().button_padding = egui::vec2(BUTTON_X, 0.0);
    }
}

pub enum Notice {
    Saved,
    Incomplete(usize),
    DuplicateNames,
    SaveFailed { create: bool, error: AppError },
    DeleteFailed(AppError),
}

#[derive(Default)]
pub struct Output {
    pub requests: Vec<Request>,
    pub notices: Vec<Notice>,
    pub close: bool,
    pub tooltips: Vec<Trigger>,
    #[cfg(any(test, feature = "inspection"))]
    pub traces: Vec<(String, Id, Rect)>,
    #[cfg(any(test, feature = "inspection"))]
    pub interactions: HashMap<Id, Rect>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dialog {
    New,
    DeleteFile,
    Discard,
    DeleteEntry,
}

pub struct Editor {
    owner: Owner,
    lifetime: Arc<()>,
    state: State,
    needs_list: bool,
    list: Option<Request>,
    save: Option<Request>,
    delete: Option<Request>,
    notices: Vec<Notice>,
    load_error: Option<AppError>,
    picker: Picker,
    dialog_focus: Option<(Dialog, ui_dialog::Focus)>,
    global_input_present: bool,
    button_motion_owner: Option<crate::button_color_motion::Owner>,
}

impl Editor {
    pub fn new(owner: Owner) -> Self {
        Self {
            owner,
            lifetime: Arc::new(()),
            state: State::default(),
            needs_list: true,
            list: None,
            save: None,
            delete: None,
            notices: Vec::new(),
            load_error: None,
            picker: Picker::default(),
            dialog_focus: None,
            global_input_present: false,
            button_motion_owner: None,
        }
    }

    pub fn state(&self) -> &State {
        &self.state
    }

    #[cfg(feature = "inspection")]
    pub fn state_mut(&mut self) -> &mut State {
        &mut self.state
    }

    pub fn load_error(&self) -> Option<&AppError> {
        self.load_error.as_ref()
    }

    pub(crate) fn take_notices(&mut self) -> Vec<Notice> {
        std::mem::take(&mut self.notices)
    }

    pub(crate) fn update_catalog(&mut self, files: &[taide_model::snippet::SnippetFile]) {
        self.state.set_files(files.to_vec());
    }

    fn request(&self, kind: Kind) -> Request {
        Request::new(self.owner.clone(), &self.lifetime, kind)
    }

    pub fn accept(&mut self, reply: Reply) -> bool {
        if !reply.request.is_active() || reply.request.owner() != &self.owner {
            return false;
        }
        let kind = reply.request.kind().clone();
        let pending = match &kind {
            Kind::List => &self.list,
            Kind::Save { .. } => &self.save,
            Kind::Delete { .. } => &self.delete,
        };
        if !pending
            .as_ref()
            .is_some_and(|request| request.same_request(&reply.request))
        {
            return false;
        }
        let result = match (&kind, reply.result) {
            (Kind::List, Ok(Outcome::Listed(files))) => Ok(Outcome::Listed(files)),
            (Kind::Save { file_name, .. }, Ok(Outcome::Saved(file)))
                if *file_name == file.file_name =>
            {
                Ok(Outcome::Saved(file))
            }
            (Kind::Delete { .. }, Ok(Outcome::Deleted)) => Ok(Outcome::Deleted),
            (_, Err(error)) => Err(error),
            _ => Err(AppError::InvalidArgument(
                "snippet response does not match its request".into(),
            )),
        };
        match kind {
            Kind::List => {
                self.list = None;
                match result {
                    Ok(Outcome::Listed(files)) => {
                        self.load_error = None;
                        self.state.set_files(files);
                    }
                    Err(error) => self.load_error = Some(error),
                    _ => unreachable!(),
                }
            }
            Kind::Save {
                file_name, create, ..
            } => {
                self.save = None;
                match result {
                    Ok(Outcome::Saved(_)) => {
                        self.reload();
                        if create {
                            self.state.request_select(file_name);
                        } else {
                            self.notices.push(Notice::Saved);
                        }
                    }
                    Err(error) => self.notices.push(Notice::SaveFailed { create, error }),
                    _ => unreachable!(),
                }
            }
            Kind::Delete { .. } => {
                self.delete = None;
                match result {
                    Ok(Outcome::Deleted) => {
                        self.state.deleted_file();
                        self.reload();
                    }
                    Err(error) => self.notices.push(Notice::DeleteFailed(error)),
                    _ => unreachable!(),
                }
            }
        }
        true
    }

    pub(crate) fn reload(&mut self) {
        self.list = None;
        self.needs_list = true;
    }

    fn request_save(&mut self, output: &mut Output) {
        if self.save.is_some() {
            return;
        }
        match self.state.validate_save() {
            Err(Validation::Incomplete(count)) => {
                self.notices.push(Notice::Incomplete(count));
                return;
            }
            Err(Validation::DuplicateNames) => {
                self.notices.push(Notice::DuplicateNames);
                return;
            }
            Ok(()) => {}
        }
        match self.state.save_content() {
            Ok(Some((file_name, content))) => self.submit_save(file_name, content, false, output),
            Ok(None) => {}
            Err(error) => self.notices.push(Notice::SaveFailed {
                create: false,
                error,
            }),
        }
    }

    fn submit_save(
        &mut self,
        file_name: String,
        content: String,
        create: bool,
        output: &mut Output,
    ) {
        let request = self.request(Kind::Save {
            file_name,
            content,
            create,
        });
        self.save = Some(request.clone());
        output.requests.push(request);
    }

    pub fn show(
        &mut self,
        ui: &mut Ui,
        locale: &ResolvedLocale,
        settings_appearance: &settings_view::Appearance,
        appearance: &Appearance,
        icons: &Icons,
    ) -> Output {
        crate::ui_focus::update(ui.ctx());
        if self
            .button_motion_owner
            .as_ref()
            .is_some_and(|owner| !owner.belongs_to(ui.ctx()))
        {
            self.button_motion_owner = None;
        }
        let owner = self.button_motion_owner.get_or_insert_with(|| {
            crate::button_color_motion::Owner::new(ui.ctx().clone(), &self.lifetime)
        });
        owner.activate();
        let mut output = Output::default();
        if self.needs_list && ui.is_enabled() {
            self.needs_list = false;
            let request = self.request(Kind::List);
            self.list = Some(request.clone());
            output.requests.push(request);
        }
        let container = ui.available_rect_before_wrap();
        #[cfg(any(test, feature = "inspection"))]
        output
            .traces
            .push(("editor-container".into(), ui.id(), container));
        ui.painter()
            .rect_filled(container, 0.0, appearance.background);
        appearance.apply(ui);
        ui.scope(|ui| {
            let header = egui::Frame::NONE
                .inner_margin(egui::Margin::symmetric(HEADER_X, HEADER_Y))
                .show(ui, |ui| {
                    ui.set_width((container.width() - f32::from(HEADER_X) * SIDES).max(0.0));
                    ui.spacing_mut().item_spacing.x = HEADER_GAP;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = CARD_GAP;
                        let back = ui_button::show(
                            ui,
                            Spec::new(
                                &message(locale, "snippetEditor.backToSettings", &[]),
                                Variant::Ghost,
                                Size::Sm,
                            ),
                            &appearance.tokens,
                        );
                        trace(&mut output, "back", &back);
                        if back.clicked() {
                            output.close = self.state.request_close() == Navigation::Closed;
                        }
                        if let Some(name) = self.state.selected_file_name() {
                            ui.label(
                                RichText::new(name)
                                    .size(TITLE_FONT)
                                    .family(crate::font_families::medium(ui)),
                            );
                            ui.allocate_ui_with_layout(
                                egui::vec2(ui.available_width(), BUTTON_HEIGHT),
                                egui::Layout::right_to_left(Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = ROW_GAP;
                                    let save = ui_button::show(
                                        ui,
                                        Spec::new(
                                            &message(locale, "snippetEditor.save", &[]),
                                            Variant::Default,
                                            Size::Sm,
                                        )
                                        .enabled(self.save.is_none()),
                                        &appearance.tokens,
                                    );
                                    trace(&mut output, "save", &save);
                                    if save.clicked() {
                                        self.request_save(&mut output);
                                    }
                                    let delete = ui_button::show(
                                        ui,
                                        Spec::new(
                                            &message(locale, "snippetEditor.deleteFileButton", &[]),
                                            Variant::Outline,
                                            Size::Sm,
                                        )
                                        .enabled(self.delete.is_none()),
                                        &appearance.tokens,
                                    );
                                    trace(&mut output, "delete-file", &delete);
                                    if delete.clicked() {
                                        self.state.delete_file_open = true;
                                    }
                                },
                            );
                        }
                    });
                });
            let header_rect = header.response.rect;
            ui.painter().line_segment(
                [header_rect.left_bottom(), header_rect.right_bottom()],
                Stroke::new(BORDER, appearance.border),
            );
            let body = Rect::from_min_max(
                egui::pos2(container.left(), header_rect.bottom() + BORDER),
                container.right_bottom(),
            );
            let sidebar = Rect::from_min_max(
                body.left_top(),
                egui::pos2(
                    (body.left() + SIDEBAR_WIDTH).min(body.right()),
                    body.bottom(),
                ),
            );
            let entries =
                Rect::from_min_max(egui::pos2(sidebar.right(), body.top()), body.right_bottom());
            ui.painter().line_segment(
                [
                    sidebar.right_top() - egui::vec2(BORDER / SIDES, 0.0),
                    sidebar.right_bottom() - egui::vec2(BORDER / SIDES, 0.0),
                ],
                Stroke::new(BORDER, appearance.border),
            );
            self.show_files(
                ui,
                Rect::from_min_max(sidebar.min, sidebar.max - egui::vec2(BORDER, 0.0)),
                locale,
                appearance,
                icons,
                &mut output,
            );
            self.show_entries(ui, entries, locale, appearance, icons, &mut output);
        });
        self.show_dialog(ui, locale, settings_appearance, appearance, &mut output);
        output.notices.append(&mut self.notices);
        ui.expand_to_include_rect(container);
        output
    }

    fn show_files(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        locale: &ResolvedLocale,
        appearance: &Appearance,
        icons: &Icons,
        output: &mut Output,
    ) {
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt("snippet-files-pane")
                .max_rect(rect)
                .layout(egui::Layout::top_down(Align::Min)),
            |ui| {
                ui.set_width(rect.width());
                crate::ui_scroll::show(
                    ui,
                    "snippet-files-scroll",
                    crate::ui_scroll::Orientation::Vertical,
                    egui::ScrollArea::vertical()
                        .max_height(rect.height().max(0.0))
                        .auto_shrink([false, false]),
                    |ui| {
                        egui::Frame::NONE
                            .inner_margin(SIDEBAR_PADDING)
                            .show(ui, |ui| {
                                ui.set_width(
                                    (rect.width() - f32::from(SIDEBAR_PADDING) * SIDES).max(0.0),
                                );
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(message(
                                            locale,
                                            "snippetEditor.fileListTitle",
                                            &[],
                                        ))
                                        .size(FONT)
                                        .family(crate::font_families::medium(ui))
                                        .color(appearance.muted),
                                    );
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(ui.available_width(), SMALL_BUTTON_HEIGHT),
                                        egui::Layout::right_to_left(Align::Center),
                                        |ui| {
                                            let new = small_button(
                                                ui,
                                                Icon::Plus,
                                                "snippetEditor.newFileButton",
                                                locale,
                                                appearance,
                                                icons,
                                            );
                                            trace(output, "new-file", &new);
                                            if new.clicked() {
                                                self.state.new_file.open = true;
                                            }
                                        },
                                    );
                                });
                                let names = self
                                    .state
                                    .files()
                                    .iter()
                                    .map(|file| file.file_name.clone())
                                    .collect::<Vec<_>>();
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = FIELD_GAP;
                                    ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                                        node.set_role(egui::accesskit::Role::List);
                                    });
                                    if names.is_empty() {
                                        ui.label(
                                            RichText::new(message(
                                                locale,
                                                "snippetEditor.noFiles",
                                                &[],
                                            ))
                                            .size(FONT)
                                            .color(appearance.muted),
                                        );
                                    }
                                    for name in names {
                                        let selected =
                                            self.state.selected_file_name() == Some(&name);
                                        ui.push_id(&name, |ui| {
                                            ui.spacing_mut().button_padding =
                                                egui::vec2(BUTTON_X + BORDER, FILE_ROW_Y);
                                            ui.ctx().accesskit_node_builder(
                                                ui.unique_id(),
                                                |node| {
                                                    node.set_role(egui::accesskit::Role::ListItem);
                                                },
                                            );
                                            ui.visuals_mut().widgets.inactive.weak_bg_fill =
                                                if selected {
                                                    appearance.active
                                                } else {
                                                    Color32::TRANSPARENT
                                                };
                                            ui.visuals_mut().widgets.active.weak_bg_fill =
                                                if selected {
                                                    appearance.active
                                                } else {
                                                    appearance.hover
                                                };
                                            let response = ui.add(
                                                egui::Button::new(
                                                    RichText::new(&name)
                                                        .size(FONT)
                                                        .line_height(Some(LINE_HEIGHT))
                                                        .atom_grow(true)
                                                        .atom_align(egui::Align2::LEFT_CENTER),
                                                )
                                                .truncate()
                                                .min_size(egui::vec2(
                                                    ui.available_width(),
                                                    FILE_ROW_HEIGHT,
                                                ))
                                                .stroke(Stroke::new(
                                                    BORDER,
                                                    if selected {
                                                        appearance.focus
                                                    } else {
                                                        appearance.border
                                                    },
                                                ))
                                                .corner_radius(CARD_RADIUS),
                                            );
                                            response.widget_info(|| {
                                                egui::WidgetInfo::selected(
                                                    egui::WidgetType::Button,
                                                    response.enabled(),
                                                    selected,
                                                    &name,
                                                )
                                            });
                                            trace(output, &format!("file:{name}"), &response);
                                            if response.clicked() {
                                                self.state.request_select(name.clone());
                                            }
                                        });
                                    }
                                });
                            });
                    },
                );
            },
        );
    }

    fn show_entries(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        locale: &ResolvedLocale,
        appearance: &Appearance,
        icons: &Icons,
        output: &mut Output,
    ) {
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt("snippet-entries-pane")
                .max_rect(rect)
                .layout(egui::Layout::top_down(Align::Min)),
            |ui| {
                ui.set_width(rect.width());
                crate::ui_scroll::show(
                    ui,
                    "snippet-entries-scroll",
                    crate::ui_scroll::Orientation::Vertical,
                    egui::ScrollArea::vertical()
                        .max_height(rect.height().max(0.0))
                        .auto_shrink([false, false]),
                    |ui| {
                        egui::Frame::NONE
                            .inner_margin(egui::Margin::symmetric(BODY_X, BODY_Y))
                            .show(ui, |ui| {
                                ui.set_width((rect.width() - f32::from(BODY_X) * SIDES).max(0.0));
                                ui.spacing_mut().item_spacing.y = CARD_GAP;
                                if self.state.selected_file_name().is_none()
                                    || self.state.drafts().is_none()
                                {
                                    ui.label(
                                        RichText::new(message(
                                            locale,
                                            "snippetEditor.noFiles",
                                            &[],
                                        ))
                                        .size(FONT)
                                        .color(appearance.muted),
                                    );
                                    return;
                                }
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(message(
                                            locale,
                                            "snippetEditor.snippetListTitle",
                                            &[],
                                        ))
                                        .size(FONT)
                                        .family(crate::font_families::medium(ui))
                                        .color(appearance.muted),
                                    );
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(ui.available_width(), SMALL_BUTTON_HEIGHT),
                                        egui::Layout::right_to_left(Align::Center),
                                        |ui| {
                                            let add = small_button(
                                                ui,
                                                Icon::Plus,
                                                "snippetEditor.addSnippetButton",
                                                locale,
                                                appearance,
                                                icons,
                                            );
                                            trace(output, "add-entry", &add);
                                            if add.clicked() {
                                                self.state.append_entry();
                                            }
                                        },
                                    );
                                });
                                let show_scope = self.state.show_scope();
                                if let Some(drafts) = self.state.drafts_mut() {
                                    if drafts.is_empty() {
                                        ui.label(
                                            RichText::new(message(
                                                locale,
                                                "snippetEditor.noSnippets",
                                                &[],
                                            ))
                                            .size(FONT)
                                            .color(appearance.muted),
                                        );
                                    }
                                    let mut delete = None;
                                    for draft in drafts {
                                        let id = draft.id.clone();
                                        if ui
                                            .push_id(&id, |ui| {
                                                entry(
                                                    ui, draft, show_scope, locale, appearance,
                                                    icons, output,
                                                )
                                            })
                                            .inner
                                        {
                                            delete = Some(id);
                                        }
                                    }
                                    if delete.is_some() {
                                        self.state.delete_entry = delete;
                                    }
                                }
                            });
                    },
                );
            },
        );
    }

    fn dialog(&self) -> Option<Dialog> {
        if self.state.delete_entry.is_some() {
            return Some(Dialog::DeleteEntry);
        }
        if self.state.pending_discard().is_some() {
            return Some(Dialog::Discard);
        }
        if self.state.delete_file_open {
            return Some(Dialog::DeleteFile);
        }
        self.state.new_file.open.then_some(Dialog::New)
    }

    fn cancel_dialog(&mut self, dialog: Dialog) {
        if dialog == Dialog::New {
            self.picker = Picker::default();
        }
        match dialog {
            Dialog::New => self.state.new_file.open = false,
            Dialog::DeleteFile => self.state.delete_file_open = false,
            Dialog::Discard => self.state.cancel_discard(),
            Dialog::DeleteEntry => self.state.delete_entry = None,
        }
    }

    fn show_dialog(
        &mut self,
        ui: &Ui,
        locale: &ResolvedLocale,
        settings_appearance: &settings_view::Appearance,
        appearance: &Appearance,
        output: &mut Output,
    ) {
        let Some(dialog) = self.dialog() else {
            self.dialog_focus = None;
            return;
        };
        if self
            .dialog_focus
            .as_ref()
            .is_none_or(|(shown, _)| *shown != dialog)
        {
            self.dialog_focus = Some((dialog, ui_dialog::Focus::capture(ui.ctx())));
            self.global_input_present = false;
        }
        let id = ui.make_persistent_id("snippet-dialog").with(match dialog {
            Dialog::New => "new",
            Dialog::DeleteFile => "delete-file",
            Dialog::Discard => "discard",
            Dialog::DeleteEntry => "delete-entry",
        });
        let (confirm, cancel, _frame) = if dialog == Dialog::New {
            self.show_new_file(ui, id, locale, settings_appearance, appearance, output)
        } else {
            self.show_alert(ui, id, dialog, locale, appearance, output)
        };
        #[cfg(any(test, feature = "inspection"))]
        {
            let transform = ui
                .ctx()
                .layer_transform_to_global(modal::layer_id(id))
                .unwrap_or_default();
            for (name, node, rect) in &mut output.traces {
                if name.starts_with("dialog-")
                    || name == "new-global-name"
                    || name == "snippetEditor.newFileLanguagePlaceholder"
                {
                    *rect = transform * *rect;
                    if let Some(interaction) = output.interactions.get_mut(node) {
                        *interaction = transform * *interaction;
                    }
                }
            }
            output
                .traces
                .push(("dialog-content".into(), id, transform * _frame));
        }
        if cancel {
            self.cancel_dialog(dialog);
        }
        if confirm {
            match dialog {
                Dialog::New => {
                    let file_name = self.state.new_file.file_name();
                    self.state.new_file.open = false;
                    self.picker = Picker::default();
                    self.submit_save(file_name, "{}".into(), true, output);
                }
                Dialog::DeleteFile => {
                    if let Some(file_name) = self.state.selected_file_name() {
                        let request = self.request(Kind::Delete {
                            file_name: file_name.into(),
                        });
                        self.delete = Some(request.clone());
                        output.requests.push(request);
                    }
                    self.state.delete_file_open = false;
                }
                Dialog::Discard => {
                    output.close = self.state.confirm_discard() == Navigation::Closed
                }
                Dialog::DeleteEntry => self.state.confirm_delete_entry(),
            }
        }
    }

    fn show_alert(
        &mut self,
        ui: &Ui,
        id: egui::Id,
        dialog: Dialog,
        locale: &ResolvedLocale,
        appearance: &Appearance,
        output: &mut Output,
    ) -> (bool, bool, Rect) {
        let (title, description, action, size) = match dialog {
            Dialog::DeleteFile => (
                "snippetEditor.deleteFileConfirmTitle",
                message(
                    locale,
                    "snippetEditor.deleteFileConfirmDescription",
                    &[(
                        "fileName",
                        self.state.selected_file_name().unwrap_or_default(),
                    )],
                ),
                "snippetEditor.deleteFileButton",
                ui_dialog::Size::Default,
            ),
            Dialog::DeleteEntry => (
                "snippetEditor.deleteConfirmTitle",
                message(
                    locale,
                    "snippetEditor.deleteConfirmDescription",
                    &[("name", self.state.pending_delete_entry_name())],
                ),
                "snippetEditor.deleteSnippetButton",
                ui_dialog::Size::Default,
            ),
            Dialog::Discard | Dialog::New => (
                "common.unsavedChangesTitle",
                message(locale, "common.unsavedChangesDescription", &[]),
                "common.discardChanges",
                ui_dialog::Size::Small,
            ),
        };
        let (title, cancel, action) = (
            message(locale, title, &[]),
            message(locale, "common.cancel", &[]),
            message(locale, action, &[]),
        );
        let actions = [(action.as_str(), ui_dialog::Variant::Destructive)];
        let Some((_, focus)) = &mut self.dialog_focus else {
            return (false, false, Rect::NOTHING);
        };
        let shown = ui_dialog::alert(
            ui.ctx(),
            id,
            focus,
            &ui_dialog::Alert {
                title: &title,
                description: &description,
                cancel: &cancel,
                actions: &actions,
                size,
            },
            &appearance.tokens,
            ui.is_enabled(),
            |cancel, actions| {
                trace(output, "dialog-cancel", cancel);
                trace(output, "dialog-confirm", &actions[0]);
            },
        );
        (
            matches!(shown.choice, Some(ui_dialog::AlertChoice::Action(_))),
            matches!(
                shown.choice,
                Some(ui_dialog::AlertChoice::Cancel | ui_dialog::AlertChoice::Escape)
            ),
            shown.frame,
        )
    }

    fn show_new_file(
        &mut self,
        ui: &Ui,
        id: egui::Id,
        locale: &ResolvedLocale,
        settings_appearance: &settings_view::Appearance,
        appearance: &Appearance,
        output: &mut Output,
    ) -> (bool, bool, Rect) {
        let (title, close, cancel_text, confirm_text) = (
            message(locale, "snippetEditor.newFileDialogTitle", &[]),
            message(locale, "common.close", &[]),
            message(locale, "common.cancel", &[]),
            message(locale, "common.confirm", &[]),
        );
        let tokens = &appearance.tokens;
        let (state, picker, global_input_present) = (
            &mut self.state,
            &mut self.picker,
            &mut self.global_input_present,
        );
        let Some((_, focus)) = &mut self.dialog_focus else {
            return (false, false, Rect::NOTHING);
        };
        let mut confirm = false;
        let mut cancel = false;
        let shown = ui_dialog::dialog(
            ui.ctx(),
            id,
            focus,
            ui_dialog::DialogFrame {
                dialog: &ui_dialog::Dialog {
                    title: &title,
                    description: None,
                    close_label: &close,
                    show_close: true,
                    footer_close: false,
                    max_width: ui_dialog::DEFAULT_WIDTH,
                },
                tokens,
                enabled: ui.is_enabled(),
            },
            |ui, order| {
                appearance.apply(ui);
                ui.spacing_mut().item_spacing.y = ui_dialog::CONTENT_GAP;
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing.y = ROW_GAP;
                    let mut picker_output = settings_view::Output::default();
                    let mut choices = vec![Choice {
                        identity: "global".into(),
                        value: "global".to_owned(),
                        label: message(locale, "snippetEditor.newFileGlobalOption", &[]),
                        search: String::new(),
                        font: None,
                    }];
                    choices.extend(LANGUAGE_IDS.iter().map(|language| Choice {
                        identity: (*language).into(),
                        value: (*language).to_owned(),
                        label: (*language).into(),
                        search: String::new(),
                        font: None,
                    }));
                    let active = state.new_file.option().to_owned();
                    let text = choices
                        .iter()
                        .find(|choice| choice.value == active)
                        .map(|choice| choice.label.as_str())
                        .unwrap_or_default();
                    let width = ui.available_width();
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, BUTTON_HEIGHT),
                        egui::Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.spacing_mut().item_spacing.x = OPTION_GAP;
                            left_label(
                                ui,
                                (width - OPTION_WIDTH - OPTION_GAP).max(0.0),
                                NEW_FILE_LANGUAGE,
                                locale,
                                settings_appearance,
                            );
                            if let Some(option) = picker.show(
                                ui,
                                PickerRequest {
                                    label_key: NEW_FILE_LANGUAGE,
                                    active_text: text,
                                    active: &active,
                                    choices: &choices,
                                    active_font: None,
                                    font_previews: None,
                                    searchable: false,
                                    align: egui::emath::RectAlign::BOTTOM_END,
                                },
                                settings_view::ViewContext {
                                    locale,
                                    appearance: settings_appearance,
                                    output: &mut picker_output,
                                },
                            ) {
                                state.new_file.select(&option);
                            }
                            order.push(ui.make_persistent_id((NEW_FILE_LANGUAGE, "picker")));
                        },
                    );
                    #[cfg(any(test, feature = "inspection"))]
                    for trace in picker_output.traces.drain(..) {
                        if trace.enabled {
                            output.interactions.insert(trace.id, trace.interact_rect);
                        }
                        output
                            .traces
                            .push((trace.field.into(), trace.id, trace.rect));
                    }
                    if state.new_file.is_global() {
                        let mut layouter = |ui: &Ui, buffer: &dyn egui::TextBuffer, _: f32| {
                            let mut job = egui::text::LayoutJob::simple(
                                buffer.as_str().into(),
                                FontId::proportional(TITLE_FONT),
                                appearance.foreground,
                                f32::INFINITY,
                            );
                            job.keep_trailing_whitespace = true;
                            for section in &mut job.sections {
                                section.format.line_height = Some(TITLE_LINE_HEIGHT);
                            }
                            ui.fonts_mut(|fonts| fonts.layout_job(job))
                        };
                        let response = ui.add(
                            egui::TextEdit::singleline(&mut state.new_file.global_name)
                                .id_salt("snippet-global-name")
                                .desired_width(ui.available_width())
                                .font(FontId::proportional(TITLE_FONT))
                                .layouter(&mut layouter)
                                .hint_text(
                                    RichText::new(message(
                                        locale,
                                        "snippetEditor.newFileGlobalNamePlaceholder",
                                        &[],
                                    ))
                                    .size(TITLE_FONT)
                                    .line_height(Some(TITLE_LINE_HEIGHT)),
                                )
                                .margin(egui::Margin::symmetric(INPUT_X, INPUT_Y))
                                .frame(
                                    egui::Frame::NONE
                                        .fill(appearance.input)
                                        .inner_margin(egui::Margin::symmetric(INPUT_X, INPUT_Y))
                                        .stroke(Stroke::new(BORDER, appearance.input_border))
                                        .corner_radius(INPUT_RADIUS),
                                ),
                        );
                        response.widget_info(|| {
                            egui::WidgetInfo::text_edit(
                                response.enabled(),
                                "",
                                &state.new_file.global_name,
                                message(locale, "snippetEditor.newFileGlobalNamePlaceholder", &[]),
                            )
                        });
                        if !*global_input_present && !ui.is_sizing_pass() {
                            ui.memory_mut(|memory| {
                                memory.request_focus_with_filter(response.id, modal::FOCUS_FILTER)
                            });
                            *global_input_present = true;
                        }
                        trace(output, "new-global-name", &response);
                        order.push(response.id);
                    } else {
                        *global_input_present = false;
                    }
                });
                let buttons = ui_dialog::footer(
                    ui,
                    vec![
                        Spec::new(&cancel_text, Variant::Outline, Size::Default),
                        Spec::new(&confirm_text, Variant::Default, Size::Default)
                            .enabled(state.new_file.can_create(state.files())),
                    ],
                    tokens,
                );
                trace(output, "dialog-cancel", &buttons[0]);
                trace(output, "dialog-confirm", &buttons[1]);
                order.extend(
                    buttons
                        .iter()
                        .filter(|button| button.enabled())
                        .map(|button| button.id),
                );
                cancel = buttons[0].clicked();
                confirm = buttons[1].clicked();
            },
            |_, _| (),
        );
        if let Some(corner) = &shown.corner {
            trace(output, "dialog-close", corner);
        }
        (confirm, cancel || shown.close, shown.frame)
    }
}

fn small_button(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    icons: &Icons,
) -> Response {
    ui_button::show(
        ui,
        Spec::new(&message(locale, label, &[]), Variant::Outline, Size::Xs).icon(
            icons.image(icon, appearance.foreground),
            Some(SMALL_ICON_SIZE),
        ),
        &appearance.tokens,
    )
}

fn entry(
    ui: &mut Ui,
    draft: &mut Draft,
    show_scope: bool,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    icons: &Icons,
    output: &mut Output,
) -> bool {
    let mut delete = false;
    let card = egui::Frame::NONE
        .stroke(Stroke::new(BORDER, appearance.border))
        .corner_radius(CARD_RADIUS)
        .inner_margin(CARD_PADDING)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = ROW_GAP;
            ui.horizontal_top(|ui| {
                let width = (ui.available_width() - SMALL_BUTTON_HEIGHT - ROW_GAP).max(0.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(width, 0.0),
                    egui::Layout::top_down(Align::Min),
                    |ui| {
                        field(
                            ui,
                            &mut draft.name,
                            FieldSpec {
                                identity: "name",
                                label: "snippetEditor.nameLabel",
                                placeholder: "snippetEditor.namePlaceholder",
                                hint: None,
                                multiline: false,
                            },
                            locale,
                            appearance,
                            output,
                        );
                    },
                );
                ui.vertical(|ui| {
                    ui.add_space(TRASH_TOP);
                    let label = message(locale, "snippetEditor.deleteSnippetButton", &[]);
                    let (response, trigger) =
                        crate::tooltip_trigger::wrap_button(ui, &label, false, |ui| {
                            let response = ui.add(
                                egui::Button::new(())
                                    .frame(false)
                                    .min_size(egui::Vec2::splat(SMALL_BUTTON_HEIGHT)),
                            );
                            let foreground = if response.hovered() {
                                appearance.error
                            } else {
                                appearance.muted
                            };
                            if let Some(image) = icons.image(Icon::Trash, foreground) {
                                image.paint_at(
                                    ui,
                                    Rect::from_center_size(
                                        response.rect.center(),
                                        egui::Vec2::splat(SMALL_ICON_SIZE),
                                    ),
                                );
                            }
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(
                                    egui::WidgetType::Button,
                                    response.enabled(),
                                    &label,
                                )
                            });
                            response
                        });
                    output.tooltips.push(trigger);
                    trace(output, "delete-entry", &response);
                    delete = response.clicked();
                });
            });
            field(
                ui,
                &mut draft.prefix,
                FieldSpec {
                    identity: "prefix",
                    label: "snippetEditor.prefixLabel",
                    placeholder: "snippetEditor.prefixPlaceholder",
                    hint: Some("snippetEditor.prefixHint"),
                    multiline: false,
                },
                locale,
                appearance,
                output,
            );
            field(
                ui,
                &mut draft.body,
                FieldSpec {
                    identity: "body",
                    label: "snippetEditor.bodyLabel",
                    placeholder: "snippetEditor.bodyPlaceholder",
                    hint: Some("snippetEditor.bodyHint"),
                    multiline: true,
                },
                locale,
                appearance,
                output,
            );
            field(
                ui,
                &mut draft.description,
                FieldSpec {
                    identity: "description",
                    label: "snippetEditor.descriptionLabel",
                    placeholder: "snippetEditor.descriptionPlaceholder",
                    hint: None,
                    multiline: false,
                },
                locale,
                appearance,
                output,
            );
            if show_scope {
                field(
                    ui,
                    &mut draft.scope,
                    FieldSpec {
                        identity: "scope",
                        label: "snippetEditor.scopeLabel",
                        placeholder: "snippetEditor.scopePlaceholder",
                        hint: Some("snippetEditor.scopeHint"),
                        multiline: false,
                    },
                    locale,
                    appearance,
                    output,
                );
            }
        });
    trace(output, "entry-card", &card.response);
    delete
}

struct FieldSpec<'a> {
    identity: &'static str,
    label: &'static str,
    placeholder: &'static str,
    hint: Option<&'a str>,
    multiline: bool,
}

fn field(
    ui: &mut Ui,
    value: &mut String,
    FieldSpec {
        identity,
        label,
        placeholder,
        hint,
        multiline,
    }: FieldSpec<'_>,
    locale: &ResolvedLocale,
    appearance: &Appearance,
    output: &mut Output,
) {
    ui.push_id(identity, |ui| {
        ui.spacing_mut().item_spacing.y = FIELD_GAP;
        let label_text = message(locale, label, &[]);
        let label = ui.label(
            RichText::new(&label_text)
                .size(FONT)
                .line_height(Some(LINE_HEIGHT))
                .color(appearance.muted),
        );
        let old = value.clone();
        let font = if multiline {
            FontId::monospace(FONT)
        } else {
            FontId::proportional(FONT)
        };
        let mut layouter = |ui: &Ui, buffer: &dyn egui::TextBuffer, width: f32| {
            let mut job = egui::text::LayoutJob::simple(
                buffer.as_str().into(),
                font.clone(),
                appearance.foreground,
                width,
            );
            job.keep_trailing_whitespace = true;
            for section in &mut job.sections {
                section.format.line_height = Some(LINE_HEIGHT);
            }
            ui.fonts_mut(|fonts| fonts.layout_job(job))
        };
        let padding = egui::Margin::symmetric(INPUT_X, INPUT_Y);
        let input_frame = egui::Frame::NONE
            .fill(appearance.input)
            .stroke(Stroke::new(BORDER, appearance.input_border))
            .corner_radius(INPUT_RADIUS)
            .inner_margin(if multiline {
                egui::Margin::ZERO
            } else {
                padding
            });
        let response = input_frame
            .show(ui, |ui| {
                let edit = if multiline {
                    egui::TextEdit::multiline(value).desired_rows(BODY_ROWS)
                } else {
                    egui::TextEdit::singleline(value)
                };
                let edit = edit
                    .id_salt("input")
                    .desired_width(ui.available_width())
                    .font(font.clone())
                    .hint_text(message(locale, placeholder, &[]))
                    .margin(egui::Margin::ZERO)
                    .frame(egui::Frame::NONE)
                    .layouter(&mut layouter);
                if multiline {
                    let height = BODY_HEIGHT + padding.sum().y;
                    return crate::ui_scroll::show_default(
                        ui,
                        "body-scroll",
                        crate::ui_scroll::Orientation::Vertical,
                        egui::ScrollArea::vertical()
                            .min_scrolled_height(height)
                            .max_height(height)
                            .auto_shrink([false, false])
                            .content_margin(padding),
                        |ui| ui.add(edit),
                    )
                    .inner;
                }
                ui.add(edit)
            })
            .inner
            .labelled_by(label.id);
        response.widget_info(|| {
            egui::WidgetInfo::text_edit(
                response.enabled(),
                old.as_str(),
                value.as_str(),
                label_text.as_str(),
            )
        });
        trace(output, identity, &response);
        if let Some(hint) = hint {
            ui.label(
                RichText::new(message(locale, hint, &[]))
                    .size(HINT_FONT)
                    .color(appearance.muted),
            );
        }
    });
}

fn trace(_output: &mut Output, _name: &str, _response: &Response) {
    #[cfg(any(test, feature = "inspection"))]
    {
        _output
            .traces
            .push((_name.into(), _response.id, _response.rect));
        if _response.enabled() {
            _output
                .interactions
                .insert(_response.id, _response.interact_rect);
        }
    }
}
