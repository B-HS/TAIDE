use super::*;

const ICON_SIZE: f32 = 16.0;
const ALL: [Icon; 39] = [
    Icon::File,
    Icon::Package,
    Icon::Box,
    Icon::Component,
    Icon::Braces,
    Icon::Hash,
    Icon::Parentheses,
    Icon::Function,
    Icon::Variable,
    Icon::Circle,
    Icon::ChevronRight,
    Icon::ListTree,
    Icon::FolderTree,
    Icon::FolderInput,
    Icon::Search,
    Icon::GitBranch,
    Icon::Plus,
    Icon::Minus,
    Icon::Undo2,
    Icon::Archive,
    Icon::ArrowUp,
    Icon::ArrowDown,
    Icon::RefreshCw,
    Icon::Trash2,
    Icon::Sparkles,
    Icon::RotateCcw,
    Icon::Tag,
    Icon::Tags,
    Icon::X,
    Icon::ArrowLeft,
    Icon::CaseSensitive,
    Icon::WholeWord,
    Icon::Regex,
    Icon::EyeOff,
    Icon::History,
    Icon::Check,
    Icon::Loader,
    Icon::ReplaceAll,
    Icon::FileSearch,
];

fn listed(icon: Icon) -> bool {
    match icon {
        Icon::File
        | Icon::Package
        | Icon::Box
        | Icon::Component
        | Icon::Braces
        | Icon::Hash
        | Icon::Parentheses
        | Icon::Function
        | Icon::Variable
        | Icon::Circle
        | Icon::ChevronRight
        | Icon::ListTree
        | Icon::FolderTree
        | Icon::FolderInput
        | Icon::Search
        | Icon::GitBranch
        | Icon::Plus
        | Icon::Minus
        | Icon::Undo2
        | Icon::Archive
        | Icon::ArrowUp
        | Icon::ArrowDown
        | Icon::RefreshCw
        | Icon::Trash2
        | Icon::Sparkles
        | Icon::RotateCcw
        | Icon::Tag
        | Icon::Tags
        | Icon::X
        | Icon::ArrowLeft
        | Icon::CaseSensitive
        | Icon::WholeWord
        | Icon::Regex
        | Icon::EyeOff
        | Icon::History
        | Icon::Check
        | Icon::Loader
        | Icon::ReplaceAll
        | Icon::FileSearch => ALL.contains(&icon),
    }
}

#[test]
fn 모든_탐색_아이콘은_등록된_lucide_svg로_비지_않은_raster를_만든다() {
    let context = egui::Context::default();
    let mut icons = Icons::new().unwrap();
    for icon in ALL {
        assert!(listed(icon), "{icon:?}");
        let mut output = context.run_ui(egui::RawInput::default(), |ui| {
            icons
                .prepare(ui.ctx(), egui::Vec2::splat(ICON_SIZE), icon)
                .unwrap();
        });
        let rasters = output
            .textures_delta
            .set
            .iter()
            .filter(|(id, _)| **id != egui::TextureId::default())
            .flat_map(|(_, deltas)| deltas.iter())
            .map(|delta| {
                let egui::ImageData::Color(image) = &delta.image;
                image.clone()
            })
            .collect::<Vec<_>>();
        assert!(
            rasters.iter().any(|image| {
                image.pixels.iter().any(|pixel| pixel.a() > 0)
                    && image.pixels.iter().any(|pixel| pixel.a() == 0)
            }),
            "{icon:?}"
        );
        output.textures_delta.clear();
    }
}
