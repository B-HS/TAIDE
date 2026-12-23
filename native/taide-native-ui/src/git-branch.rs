use egui::emath::GuiRounding;
use egui::{self, Color32, FontId, Id, Key, Rect, Sense, Ui, pos2, vec2};
use taide_model::error::AppResult;
use taide_model::git::GitBranch;
use taide_model::ids::ProjectId;
use taide_model::locale::ResolvedLocale;

use crate::commands::ShellIntent;
use crate::file_group_header::TEXT_XS_LINE_HEIGHT;
use crate::git_scm::Line;
use crate::intents::git::Intent;
use crate::modal::Composition;
use crate::tooltips;
use crate::ui_command_list::{self, GROUP_PADDING, Navigation};
use crate::ui_tokens::{RADIUS_SM, Tokens};
use crate::{ui_focus, ui_menu, ui_popover};

const TRIGGER_PADDING_Y: f32 = 2.0;
/// The `py-0.5 text-xs` switcher button.
pub const TRIGGER_HEIGHT: f32 = 2.0 * TRIGGER_PADDING_Y + TEXT_XS_LINE_HEIGHT;
const LAYOUT_UNIT: f32 = 1.0 / 64.0;
const TRIGGER_PADDING_X: f32 = 4.0;
const TRIGGER_ICON_SIZE: f32 = 14.0;
const TRIGGER_GAP: f32 = 6.0;
const TRIGGER_TEXT_SIZE: f32 = 12.0;
const DISABLED_OPACITY: f32 = 0.5;
const POPUP_WIDTH: f32 = 256.0;
const BORDER_WIDTH: f32 = 1.0;
const ITEM_HEIGHT: f32 = 32.0;
const ITEM_PADDING_X: f32 = 8.0;
const ITEM_GAP: f32 = 8.0;
const ITEM_ICON_SIZE: f32 = 16.0;
const ITEM_TEXT_SIZE: f32 = 14.0;
const CHECKOUT_TEXT_SIZE: f32 = 10.0;
const INPUT_EVENTS: egui::EventFilter = egui::EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: false,
};

/// The colors and tooltip sources the switcher draws with.
#[derive(Clone, Copy)]
pub struct Appearance {
    pub panel: Color32,
    pub foreground: Color32,
    pub muted: Color32,
    pub hover: Color32,
    pub accent: Color32,
    pub focus_border: Color32,
    pub button_hover_foreground: Color32,
}

/// What the switcher reads from a host's source control panel view.
pub trait BranchView {
    fn project(&self) -> &ProjectId;
    fn branches(&self) -> &[GitBranch];
    fn locale(&self) -> &ResolvedLocale;
    fn appearance(&self) -> Appearance;
    fn tooltips(&self) -> &tooltips::Provider;
    fn tooltip_appearance(&self) -> &tooltips::Appearance;
    fn mounted_id(&self, name: &str) -> Id;

    fn text(&self, key: &str) -> String {
        crate::presentation::message(self.locale(), key, &[])
    }
}

/// The glyphs the switcher paints.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    GitBranch,
    Plus,
    Check,
}

/// Paints a switcher glyph through the host's icon cache.
pub trait PaintBranchIcon {
    fn paint_branch_icon(
        &mut self,
        ui: &Ui,
        rect: Rect,
        icon: Icon,
        color: Color32,
        angle: f32,
    ) -> AppResult<()>;
}

/// The branch picker's filter and highlighted item: popover-local state kept for as long as the
/// panel stays mounted (`branch-switcher.tsx`, cmdk's selected value). Whether it is open is in
/// egui's memory.
#[derive(Clone, Default)]
struct Picker {
    filter: String,
    active: usize,
    focus_input: bool,
    composition: Composition,
}

/// What the picker lists for a filter (`branch-switcher.tsx`, `branch-group.tsx`): a create item
/// for a trimmed name no branch has exactly, then the local and remote branches whose name
/// contains it, ignoring case.
pub struct Listing<'a> {
    pub create: Option<&'a str>,
    pub local: Vec<&'a GitBranch>,
    pub remote: Vec<&'a GitBranch>,
}

pub fn listing<'a>(branches: &'a [GitBranch], filter: &'a str) -> Listing<'a> {
    let trimmed = filter.trim();
    let needle = trimmed.to_lowercase();
    let visible = |is_remote: bool| {
        branches
            .iter()
            .filter(|branch| {
                branch.is_remote == is_remote && branch.name.to_lowercase().contains(&needle)
            })
            .collect()
    };
    Listing {
        create: (!trimmed.is_empty() && !branches.iter().any(|branch| branch.name == trimmed))
            .then_some(trimmed),
        local: visible(false),
        remote: visible(true),
    }
}

/// A picker item's effect (`handleSelect`/`handleCreate`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    Create(String),
    Checkout(String),
    CheckoutRemote(String),
}

impl Listing<'_> {
    pub fn choices(&self) -> Vec<Choice> {
        self.create
            .map(|name| Choice::Create(name.to_owned()))
            .into_iter()
            .chain(self.local.iter().chain(&self.remote).map(|branch| {
                if branch.is_remote {
                    Choice::CheckoutRemote(branch.name.clone())
                } else {
                    Choice::Checkout(branch.name.clone())
                }
            }))
            .collect()
    }
}

fn label<V: BranchView + ?Sized>(view: &V, branch: Option<&str>) -> String {
    branch.map_or_else(|| view.text("git.noRepositoryLabel"), str::to_owned)
}

fn trigger_font(ui: &Ui) -> FontId {
    FontId::new(TRIGGER_TEXT_SIZE, crate::font_families::medium(ui))
}

/// The switcher button's natural width before the header shrinks it.
pub fn trigger_width<V: BranchView + ?Sized>(ui: &Ui, view: &V, branch: Option<&str>) -> f32 {
    let text = Line::fixed(
        ui,
        label(view, branch),
        trigger_font(ui),
        view.appearance().foreground,
    );
    2.0 * TRIGGER_PADDING_X + TRIGGER_ICON_SIZE + TRIGGER_GAP + text.width
}

/// The header's branch switcher (`branch-switcher.tsx`): a trigger showing the current branch,
/// disabled without one, that toggles a filterable popover of branches to check out or create.
pub fn show<V, I>(
    ui: &mut Ui,
    rect: Rect,
    view: &V,
    branch: Option<&str>,
    icons: &mut I,
    intents: &mut Vec<ShellIntent>,
) -> AppResult<()>
where
    V: BranchView + ?Sized,
    I: PaintBranchIcon + ?Sized,
{
    let id = view.mounted_id("git-branch-switcher");
    let popup_id = id.with("popup");
    let mut picker: Picker = ui.data(|data| data.get_temp(id)).unwrap_or_default();
    let appearance = view.appearance();
    let is_enabled = branch.is_some();
    let aria = view.text("git.branchSwitch");
    let trigger = ui.interact(
        rect,
        id.with("trigger"),
        if is_enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    trigger.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, is_enabled, &aria));
    let is_open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    ui.ctx().accesskit_node_builder(trigger.id, |node| {
        node.set_expanded(is_open);
    });
    if is_enabled {
        view.tooltips().show(
            &trigger,
            &aria,
            egui::RectAlign::BOTTOM,
            view.tooltip_appearance(),
        );
    }
    if is_enabled && trigger.hovered() {
        ui.painter().rect_filled(rect, RADIUS_SM, appearance.hover);
    }
    ui_focus::paint_outline(ui, &trigger, rect, RADIUS_SM, appearance.focus_border);
    let opacity = if is_enabled { 1.0 } else { DISABLED_OPACITY };
    let color = appearance.foreground.gamma_multiply(opacity);
    let icon = Rect::from_min_size(
        pos2(
            rect.left() + TRIGGER_PADDING_X,
            rect.center().y - TRIGGER_ICON_SIZE / 2.0 - LAYOUT_UNIT,
        ),
        vec2(TRIGGER_ICON_SIZE, TRIGGER_ICON_SIZE),
    );
    if rect.width() > 0.0 {
        icons.paint_branch_icon(ui, icon, Icon::GitBranch, color, 0.0)?;
    }
    let text_left = icon.right() + TRIGGER_GAP;
    Line::truncated(
        ui,
        label(view, branch),
        trigger_font(ui),
        color,
        rect.right() - TRIGGER_PADDING_X - text_left,
    )
    .paint(ui, text_left, rect.center().y, color);
    if trigger.clicked() {
        egui::Popup::toggle_id(ui.ctx(), popup_id);
        picker.composition.reset();
        picker.active = 0;
        picker.focus_input = egui::Popup::is_id_open(ui.ctx(), popup_id);
    }
    popup(ui, &trigger, id, view, &mut picker, icons, intents)?;
    ui.data_mut(|data| data.insert_temp(id, picker));
    Ok(())
}

/// The popover (`PopoverContent` + cmdk `Command`): the filter input keeps focus, ↑/↓/Home/End
/// move the highlight without wrapping, the pointer highlights what it moves over, Enter or a
/// click runs the highlighted item, and Escape or a click outside closes it with the filter kept.
fn popup<V, I>(
    ui: &mut Ui,
    trigger: &egui::Response,
    id: Id,
    view: &V,
    picker: &mut Picker,
    icons: &mut I,
    intents: &mut Vec<ShellIntent>,
) -> AppResult<()>
where
    V: BranchView + ?Sized,
    I: PaintBranchIcon + ?Sized,
{
    let popup_id = id.with("popup");
    let top =
        (trigger.rect.bottom() + ui_popover::SIDE_OFFSET).round_to_pixels(ui.pixels_per_point());
    let popover = egui::Popup::new(
        popup_id,
        ui.ctx().clone(),
        egui::PopupAnchor::ParentRect(trigger.rect.with_max_y(top - ui_popover::SIDE_OFFSET)),
        ui.layer_id(),
    )
    .open_memory(None)
    .align(egui::RectAlign::BOTTOM_START)
    .gap(ui_popover::SIDE_OFFSET)
    .width(POPUP_WIDTH)
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
    .frame(egui::Frame::NONE);
    if !egui::Popup::is_id_open(ui.ctx(), popup_id) {
        ui_menu::show_popover(popover, |_| ());
        return Ok(());
    }
    let appearance = view.appearance();
    let input_id = id.with("filter");
    let is_composing = ui_popover::guard_composition_escape(ui.ctx(), &mut picker.composition);
    let filter = picker.filter.clone();
    let listing = listing(view.branches(), &filter);
    let choices = listing.choices();
    let last = choices.len().saturating_sub(1);
    let mut chosen = None;
    let mut is_moved = false;
    if ui.memory(|memory| memory.has_focus(input_id)) && !is_composing {
        let previous = picker.active;
        for step in ui_command_list::take(ui.ctx(), |step| step != Navigation::Dismiss) {
            if step == Navigation::Activate {
                chosen = choices.get(picker.active).cloned();
            } else if let Some(index) =
                ui_command_list::target(Some(picker.active), choices.len(), step)
            {
                picker.active = index;
            }
        }
        is_moved = picker.active != previous;
    }
    picker.active = picker.active.min(last);
    let tokens = Tokens::resolve(ui.ctx());
    let shown = ui_menu::show_popover(
        popover,
        |ui| -> AppResult<Option<(usize, Option<Choice>)>> {
            ui_popover::frame(&tokens)
                .inner_margin(0)
                .fill(appearance.panel)
                .show(ui, |ui| {
                    let width = POPUP_WIDTH - 2.0 * BORDER_WIDTH;
                    ui.set_width(width);
                    ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                    let (row, _) = ui.allocate_exact_size(
                        vec2(width, ui_command_list::INPUT_HEIGHT),
                        Sense::hover(),
                    );
                    let layout = ui_command_list::paint_input(
                        ui.painter(),
                        row,
                        tokens.popover_separator,
                        appearance.foreground,
                    );
                    let input = ui_command_list::show_field(
                        ui,
                        layout.field,
                        ui_command_list::field(
                            &mut picker.filter,
                            input_id,
                            ui_command_list::TextSize::Sm,
                            appearance.foreground,
                            &view.text("git.branchFilterPlaceholder"),
                        ),
                        appearance.muted,
                    );
                    if input.changed() {
                        picker.active = 0;
                    }
                    if picker.focus_input && !ui.is_sizing_pass() {
                        input.request_focus();
                        picker.focus_input = false;
                    }
                    if input.has_focus() {
                        ui.memory_mut(|memory| {
                            memory.set_focus_lock_filter(input_id, INPUT_EVENTS)
                        });
                    }
                    egui::ScrollArea::vertical()
                        .id_salt(id.with("list"))
                        .max_height(ui_command_list::LIST_MAX_HEIGHT)
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| {
                            Items {
                                view,
                                tokens: &tokens,
                                id,
                                active: picker.active,
                                is_moved,
                                width,
                                index: 0,
                            }
                            .show(ui, &listing, &choices, icons)
                        })
                        .inner
                })
                .inner
        },
    );
    let Some(shown) = shown else {
        return Ok(());
    };
    let pointed = shown.inner?;
    if let Some((active, _)) = pointed {
        picker.active = active;
    }
    let is_escape = ui.input(|input| input.key_pressed(Key::Escape));
    if let Some(choice) = chosen.or(pointed.and_then(|(_, choice)| choice)) {
        let project = view.project().clone();
        intents.push(ShellIntent::Git(match choice {
            Choice::Create(name) => Intent::CreateBranch { project, name },
            Choice::Checkout(name) => Intent::CheckoutBranch { project, name },
            Choice::CheckoutRemote(remote_ref) => Intent::CheckoutRemoteBranch {
                project,
                remote_ref,
            },
        }));
        *picker = Picker::default();
        egui::Popup::close_id(ui.ctx(), popup_id);
        trigger.request_focus();
    } else if !egui::Popup::is_id_open(ui.ctx(), popup_id) {
        picker.composition.reset();
        if is_escape {
            ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, Key::Escape));
            trigger.request_focus();
        }
    }
    Ok(())
}

/// The popover's list body, drawing items in cmdk order and reporting the hovered and clicked
/// ones.
struct Items<'a, V: BranchView + ?Sized> {
    view: &'a V,
    tokens: &'a Tokens,
    id: Id,
    active: usize,
    is_moved: bool,
    width: f32,
    index: usize,
}

impl<V: BranchView + ?Sized> Items<'_, V> {
    fn show<I: PaintBranchIcon + ?Sized>(
        &mut self,
        ui: &mut Ui,
        listing: &Listing<'_>,
        choices: &[Choice],
        icons: &mut I,
    ) -> AppResult<Option<(usize, Option<Choice>)>> {
        let appearance = self.view.appearance();
        if choices.is_empty() {
            ui_command_list::empty(
                ui,
                &self.view.text("git.branchNotFound"),
                ui_command_list::Empty::Default,
                appearance.foreground,
            );
            return Ok(None);
        }
        let mut outcome = None;
        if let Some(name) = listing.create {
            ui.add_space(GROUP_PADDING);
            let text = crate::presentation::message(
                self.view.locale(),
                "git.branchCreateNamed",
                &[("name", name)],
            );
            if let Some(found) = self.item(ui, &text, Icon::Plus, None, &choices[0], icons)? {
                outcome = Some(found);
            }
            ui.add_space(GROUP_PADDING);
        }
        for (heading, branches) in [
            ("git.branchLocal", &listing.local),
            ("git.branchRemote", &listing.remote),
        ] {
            if branches.is_empty() {
                continue;
            }
            ui.add_space(GROUP_PADDING);
            let (slot, _) = ui.allocate_exact_size(
                vec2(self.width, ui_command_list::HEADING_HEIGHT),
                Sense::hover(),
            );
            ui_command_list::paint_heading(
                ui,
                slot.shrink2(vec2(GROUP_PADDING, 0.0)),
                &self.view.text(heading),
                appearance.muted,
            );
            for branch in branches {
                let choice = choices[self.index].clone();
                if let Some(found) = self.item(
                    ui,
                    &branch.name,
                    Icon::GitBranch,
                    Some(branch),
                    &choice,
                    icons,
                )? {
                    outcome = Some(found);
                }
            }
            ui.add_space(GROUP_PADDING);
        }
        Ok(outcome)
    }

    /// One cmdk item: highlighted with the list's active background and an inset accent ring,
    /// the current branch's icon and trailing check in the accent color, remote branches marked
    /// with the checkout hint.
    fn item<I: PaintBranchIcon + ?Sized>(
        &mut self,
        ui: &mut Ui,
        text: &str,
        icon: Icon,
        branch: Option<&GitBranch>,
        choice: &Choice,
        icons: &mut I,
    ) -> AppResult<Option<(usize, Option<Choice>)>> {
        let appearance = self.view.appearance();
        let index = self.index;
        self.index += 1;
        let (slot, _) = ui.allocate_exact_size(vec2(self.width, ITEM_HEIGHT), Sense::hover());
        let rect = slot.shrink2(vec2(GROUP_PADDING, 0.0));
        let response = ui.interact(
            rect,
            self.id.with(("item", choice_key(choice))),
            Sense::click(),
        );
        let is_active = index == self.active;
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, is_active, text)
        });
        if is_active && self.is_moved {
            ui.scroll_to_rect(slot, None);
        }
        if is_active {
            ui_command_list::paint_selected(ui.painter(), rect, 1.0, self.tokens);
        }
        let is_head = branch.is_some_and(|branch| branch.is_head);
        let icon_color = if is_head {
            appearance.accent
        } else {
            appearance.muted
        };
        let glyph = Rect::from_min_size(
            pos2(
                rect.left() + ITEM_PADDING_X,
                rect.center().y - ITEM_ICON_SIZE / 2.0,
            ),
            vec2(ITEM_ICON_SIZE, ITEM_ICON_SIZE),
        );
        icons.paint_branch_icon(ui, glyph, icon, icon_color, 0.0)?;
        let mut right = rect.right() - ITEM_PADDING_X;
        if is_head {
            right -= ITEM_ICON_SIZE;
            icons.paint_branch_icon(
                ui,
                Rect::from_min_size(
                    pos2(right, rect.center().y - ITEM_ICON_SIZE / 2.0),
                    vec2(ITEM_ICON_SIZE, ITEM_ICON_SIZE),
                ),
                Icon::Check,
                appearance.accent,
                0.0,
            )?;
            right -= ITEM_GAP;
        }
        if branch.is_some_and(|branch| branch.is_remote) {
            let hint = Line::fixed(
                ui,
                self.view.text("git.checkoutRemoteBranch"),
                FontId::proportional(CHECKOUT_TEXT_SIZE),
                appearance.muted,
            );
            right -= hint.width;
            hint.paint(ui, right, rect.center().y, appearance.muted);
            right -= ITEM_GAP;
        }
        let color = if is_active {
            appearance.button_hover_foreground
        } else {
            appearance.foreground
        };
        let left = glyph.right() + ITEM_GAP;
        Line::truncated(
            ui,
            text.to_owned(),
            FontId::proportional(ITEM_TEXT_SIZE),
            color,
            right - left,
        )
        .paint(ui, left, rect.center().y, color);
        let is_pointer_moving = ui.input(|input| input.pointer.delta() != egui::Vec2::ZERO);
        if response.clicked() {
            return Ok(Some((index, Some(choice.clone()))));
        }
        if response.hovered() && is_pointer_moving && !is_active {
            return Ok(Some((index, None)));
        }
        Ok(None)
    }
}

fn choice_key(choice: &Choice) -> (&'static str, &str) {
    match choice {
        Choice::Create(_) => ("create", ""),
        Choice::Checkout(name) => ("local", name),
        Choice::CheckoutRemote(name) => ("remote", name),
    }
}

fn navigation_icon(icon: Icon) -> crate::navigation_icons::Icon {
    use crate::navigation_icons::Icon as NavigationIcon;
    match icon {
        Icon::GitBranch => NavigationIcon::GitBranch,
        Icon::Plus => NavigationIcon::Plus,
        Icon::Check => NavigationIcon::Check,
    }
}

fn git_icon(icon: crate::git_scm::Icon) -> crate::navigation_icons::Icon {
    use crate::navigation_icons::Icon as NavigationIcon;
    match icon {
        crate::git_scm::Icon::Archive => NavigationIcon::Archive,
        crate::git_scm::Icon::ArrowDown => NavigationIcon::ArrowDown,
        crate::git_scm::Icon::ArrowLeft => NavigationIcon::ArrowLeft,
        crate::git_scm::Icon::ArrowUp => NavigationIcon::ArrowUp,
        crate::git_scm::Icon::ChevronRight => NavigationIcon::ChevronRight,
        crate::git_scm::Icon::File => NavigationIcon::File,
        crate::git_scm::Icon::Loader => NavigationIcon::Loader,
        crate::git_scm::Icon::Minus => NavigationIcon::Minus,
        crate::git_scm::Icon::Plus => NavigationIcon::Plus,
        crate::git_scm::Icon::RefreshCw => NavigationIcon::RefreshCw,
        crate::git_scm::Icon::Sparkles => NavigationIcon::Sparkles,
        crate::git_scm::Icon::Trash2 => NavigationIcon::Trash2,
        crate::git_scm::Icon::Undo2 => NavigationIcon::Undo2,
        crate::git_scm::Icon::X => NavigationIcon::X,
    }
}

impl PaintBranchIcon for crate::navigation_icons::Icons {
    fn paint_branch_icon(
        &mut self,
        ui: &Ui,
        rect: Rect,
        icon: Icon,
        color: Color32,
        angle: f32,
    ) -> AppResult<()> {
        crate::navigation_icons::Icons::paint(self, ui, rect, navigation_icon(icon), color, angle)
    }
}

impl PaintBranchIcon for crate::navigation_icons::Deferred {
    fn paint_branch_icon(
        &mut self,
        ui: &Ui,
        rect: Rect,
        icon: Icon,
        color: Color32,
        angle: f32,
    ) -> AppResult<()> {
        crate::navigation_icons::PaintIcon::<crate::navigation_icons::Icon>::paint(
            self,
            ui,
            rect,
            navigation_icon(icon),
            color,
            angle,
        )
    }
}

impl crate::git_scm::PaintGitIcon for crate::navigation_icons::Icons {
    fn paint_git_icon(
        &mut self,
        ui: &Ui,
        rect: Rect,
        icon: crate::git_scm::Icon,
        color: Color32,
        angle: f32,
    ) -> AppResult<()> {
        crate::navigation_icons::Icons::paint(self, ui, rect, git_icon(icon), color, angle)
    }
}

impl crate::git_scm::PaintGitIcon for crate::navigation_icons::Deferred {
    fn paint_git_icon(
        &mut self,
        ui: &Ui,
        rect: Rect,
        icon: crate::git_scm::Icon,
        color: Color32,
        angle: f32,
    ) -> AppResult<()> {
        crate::navigation_icons::PaintIcon::<crate::navigation_icons::Icon>::paint(
            self,
            ui,
            rect,
            git_icon(icon),
            color,
            angle,
        )
    }
}
