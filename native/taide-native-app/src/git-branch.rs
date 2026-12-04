pub use taide_native_ui::git_branch::*;

use eframe::egui::{self, Id, Rect};
use taide_model::error::AppResult;
use taide_model::git::GitBranch;
use taide_model::ids::ProjectId;
use taide_model::locale::ResolvedLocale;

use crate::navigation_icons::{Deferred, Icon as NavigationIcon, Icons, PaintIcon};

fn navigation_icon(icon: Icon) -> NavigationIcon {
    match icon {
        Icon::GitBranch => NavigationIcon::GitBranch,
        Icon::Plus => NavigationIcon::Plus,
        Icon::Check => NavigationIcon::Check,
    }
}

impl BranchView for crate::git_scm::View<'_> {
    fn project(&self) -> &ProjectId {
        self.project
    }

    fn branches(&self) -> &[GitBranch] {
        self.branches
    }

    fn locale(&self) -> &ResolvedLocale {
        self.locale
    }

    fn appearance(&self) -> Appearance {
        let appearance = self.appearance;
        Appearance {
            panel: appearance.panel,
            foreground: appearance.foreground,
            muted: appearance.muted,
            hover: appearance.hover,
            accent: appearance.accent,
            button_hover_foreground: appearance.button_hover_foreground,
        }
    }

    fn tooltips(&self) -> &taide_native_ui::tooltips::Provider {
        self.tooltips
    }

    fn tooltip_appearance(&self) -> &taide_native_ui::tooltips::Appearance {
        self.tooltip_appearance
    }

    fn mounted_id(&self, name: &str) -> Id {
        self.mounted_id(name)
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

#[cfg(test)]
#[path = "git-branch-tests.rs"]
mod tests;
