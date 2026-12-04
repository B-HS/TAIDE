pub use taide_native_ui::git_branch::*;

use eframe::egui::{self, Rect};
use taide_model::error::AppResult;

use crate::navigation_icons::{Deferred, Icon as NavigationIcon, Icons, PaintIcon};

fn navigation_icon(icon: Icon) -> NavigationIcon {
    match icon {
        Icon::GitBranch => NavigationIcon::GitBranch,
        Icon::Plus => NavigationIcon::Plus,
        Icon::Check => NavigationIcon::Check,
    }
}

fn git_icon(icon: taide_native_ui::git_scm::Icon) -> NavigationIcon {
    match icon {
        taide_native_ui::git_scm::Icon::Archive => NavigationIcon::Archive,
        taide_native_ui::git_scm::Icon::ArrowDown => NavigationIcon::ArrowDown,
        taide_native_ui::git_scm::Icon::ArrowLeft => NavigationIcon::ArrowLeft,
        taide_native_ui::git_scm::Icon::ArrowUp => NavigationIcon::ArrowUp,
        taide_native_ui::git_scm::Icon::ChevronRight => NavigationIcon::ChevronRight,
        taide_native_ui::git_scm::Icon::File => NavigationIcon::File,
        taide_native_ui::git_scm::Icon::Loader => NavigationIcon::Loader,
        taide_native_ui::git_scm::Icon::Minus => NavigationIcon::Minus,
        taide_native_ui::git_scm::Icon::Plus => NavigationIcon::Plus,
        taide_native_ui::git_scm::Icon::RefreshCw => NavigationIcon::RefreshCw,
        taide_native_ui::git_scm::Icon::Sparkles => NavigationIcon::Sparkles,
        taide_native_ui::git_scm::Icon::Trash2 => NavigationIcon::Trash2,
        taide_native_ui::git_scm::Icon::Undo2 => NavigationIcon::Undo2,
        taide_native_ui::git_scm::Icon::X => NavigationIcon::X,
    }
}

impl PaintBranchIcon for Icons {
    fn paint_branch_icon(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        icon: Icon,
        color: egui::Color32,
        angle: f32,
    ) -> AppResult<()> {
        Icons::paint(self, ui, rect, navigation_icon(icon), color, angle)
    }
}

impl PaintBranchIcon for Deferred {
    fn paint_branch_icon(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        icon: Icon,
        color: egui::Color32,
        angle: f32,
    ) -> AppResult<()> {
        PaintIcon::<NavigationIcon>::paint(self, ui, rect, navigation_icon(icon), color, angle)
    }
}

impl taide_native_ui::git_scm::PaintGitIcon for Icons {
    fn paint_git_icon(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        icon: taide_native_ui::git_scm::Icon,
        color: egui::Color32,
        angle: f32,
    ) -> AppResult<()> {
        Icons::paint(self, ui, rect, git_icon(icon), color, angle)
    }
}

impl taide_native_ui::git_scm::PaintGitIcon for Deferred {
    fn paint_git_icon(
        &mut self,
        ui: &egui::Ui,
        rect: Rect,
        icon: taide_native_ui::git_scm::Icon,
        color: egui::Color32,
        angle: f32,
    ) -> AppResult<()> {
        PaintIcon::<NavigationIcon>::paint(self, ui, rect, git_icon(icon), color, angle)
    }
}

#[cfg(test)]
#[path = "git-branch-tests.rs"]
mod tests;
