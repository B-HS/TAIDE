use std::collections::HashMap;
use std::sync::Arc;

use egui::mutex::Mutex;
use egui::{Color32, ColorImage, Context, Id, Image, Painter, Rect, TextureHandle, Vec2};
use resvg::{tiny_skia, usvg};

const VIEWBOX: f32 = 24.0;
const MAX_RASTER_SIDE: f32 = 1024.0;
const CACHE_KEY: &str = "taide-lucide-icons";

/// Lucide icons drawn by the shared widgets and the screens without their own icon registry.
/// Each variant is the original `lucide-react` component of the same name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lucide {
    AppWindow,
    ArrowLeftToLine,
    ChevronLeft,
    ChevronRight,
    ClipboardPaste,
    Clock,
    Columns2,
    Copy,
    Eraser,
    ExternalLink,
    FileDiff,
    FilePlus,
    FileQuestion,
    FileText,
    FileWarning,
    FolderInput,
    FolderOpen,
    FolderPlus,
    FolderTree,
    GitCompare,
    Globe,
    History,
    Music,
    PanelBottom,
    PanelLeft,
    PanelRight,
    PanelTop,
    Pencil,
    Pin,
    PinOff,
    RotateCcw,
    Scissors,
    Search,
    Settings,
    Sparkles,
    SquareDashedMousePointer,
    SquareTerminal,
    TableProperties,
    Tag,
    Tags,
    Terminal,
    Trash2,
    TriangleAlert,
    Type,
    X,
    ZoomIn,
    ZoomOut,
}

impl Lucide {
    pub const ALL: [Self; 47] = [
        Self::AppWindow,
        Self::ArrowLeftToLine,
        Self::ChevronLeft,
        Self::ChevronRight,
        Self::ClipboardPaste,
        Self::Clock,
        Self::Columns2,
        Self::Copy,
        Self::Eraser,
        Self::ExternalLink,
        Self::FileDiff,
        Self::FilePlus,
        Self::FileQuestion,
        Self::FileText,
        Self::FileWarning,
        Self::FolderInput,
        Self::FolderOpen,
        Self::FolderPlus,
        Self::FolderTree,
        Self::GitCompare,
        Self::Globe,
        Self::History,
        Self::Music,
        Self::PanelBottom,
        Self::PanelLeft,
        Self::PanelRight,
        Self::PanelTop,
        Self::Pencil,
        Self::Pin,
        Self::PinOff,
        Self::RotateCcw,
        Self::Scissors,
        Self::Search,
        Self::Settings,
        Self::Sparkles,
        Self::SquareDashedMousePointer,
        Self::SquareTerminal,
        Self::TableProperties,
        Self::Tag,
        Self::Tags,
        Self::Terminal,
        Self::Trash2,
        Self::TriangleAlert,
        Self::Type,
        Self::X,
        Self::ZoomIn,
        Self::ZoomOut,
    ];

    fn source(self) -> &'static [u8] {
        match self {
            Self::AppWindow => {
                include_bytes!("../../taide-native-app/resources/project-icons/app-window.svg")
            }
            Self::ArrowLeftToLine => {
                include_bytes!("../../taide-native-app/resources/icons/arrow-left-to-line.svg")
            }
            Self::ChevronLeft => {
                include_bytes!("../../taide-native-app/resources/icons/chevron-left.svg")
            }
            Self::ChevronRight => {
                include_bytes!("../../taide-native-app/resources/problems/chevron-right.svg")
            }
            Self::ClipboardPaste => {
                include_bytes!("../../taide-native-app/resources/icons/clipboard-paste.svg")
            }
            Self::Clock => include_bytes!("../../taide-native-app/resources/icons/clock.svg"),
            Self::Columns2 => {
                include_bytes!("../../taide-native-app/resources/icons/columns-2.svg")
            }
            Self::Copy => include_bytes!("../../taide-native-app/resources/themes/copy.svg"),
            Self::Eraser => include_bytes!("../../taide-native-app/resources/icons/eraser.svg"),
            Self::ExternalLink => {
                include_bytes!("../../taide-native-app/resources/icons/external-link.svg")
            }
            Self::FileDiff => {
                include_bytes!("../../taide-native-app/resources/icons/file-diff.svg")
            }
            Self::FilePlus => {
                include_bytes!("../../taide-native-app/resources/icons/file-plus.svg")
            }
            Self::FileQuestion => {
                include_bytes!("../../taide-native-app/resources/icons/file-question-mark.svg")
            }
            Self::FileText => {
                include_bytes!("../../taide-native-app/resources/problems/file-text.svg")
            }
            Self::FileWarning => {
                include_bytes!("../../taide-native-app/resources/icons/file-exclamation-point.svg")
            }
            Self::FolderInput => {
                include_bytes!("../../taide-native-app/resources/icons/folder-input.svg")
            }
            Self::FolderOpen => {
                include_bytes!("../../taide-native-app/resources/icons/folder-open.svg")
            }
            Self::FolderPlus => {
                include_bytes!("../../taide-native-app/resources/icons/folder-plus.svg")
            }
            Self::FolderTree => {
                include_bytes!("../../taide-native-app/resources/icons/folder-tree.svg")
            }
            Self::GitCompare => {
                include_bytes!("../../taide-native-app/resources/icons/git-compare.svg")
            }
            Self::Globe => include_bytes!("../../taide-native-app/resources/problems/globe.svg"),
            Self::History => include_bytes!("../../taide-native-app/resources/icons/history.svg"),
            Self::Music => include_bytes!("../../taide-native-app/resources/icons/music.svg"),
            Self::PanelBottom => {
                include_bytes!("../../taide-native-app/resources/icons/panel-bottom.svg")
            }
            Self::PanelLeft => {
                include_bytes!("../../taide-native-app/resources/icons/panel-left.svg")
            }
            Self::PanelRight => {
                include_bytes!("../../taide-native-app/resources/icons/panel-right.svg")
            }
            Self::PanelTop => {
                include_bytes!("../../taide-native-app/resources/icons/panel-top.svg")
            }
            Self::Pencil => include_bytes!("../../taide-native-app/resources/themes/pencil.svg"),
            Self::Pin => include_bytes!("../../taide-native-app/resources/icons/pin.svg"),
            Self::PinOff => include_bytes!("../../taide-native-app/resources/icons/pin-off.svg"),
            Self::RotateCcw => {
                include_bytes!("../../taide-native-app/resources/icons/rotate-ccw.svg")
            }
            Self::Scissors => include_bytes!("../../taide-native-app/resources/icons/scissors.svg"),
            Self::Search => include_bytes!("../../taide-native-app/resources/icons/search.svg"),
            Self::Settings => {
                include_bytes!("../../taide-native-app/resources/icons/settings.svg")
            }
            Self::Sparkles => include_bytes!("../../taide-native-app/resources/icons/sparkles.svg"),
            Self::SquareDashedMousePointer => include_bytes!(
                "../../taide-native-app/resources/icons/square-dashed-mouse-pointer.svg"
            ),
            Self::SquareTerminal => {
                include_bytes!("../../taide-native-app/resources/icons/square-terminal.svg")
            }
            Self::TableProperties => {
                include_bytes!("../../taide-native-app/resources/icons/table-properties.svg")
            }
            Self::Tag => include_bytes!("../../taide-native-app/resources/icons/tag.svg"),
            Self::Tags => include_bytes!("../../taide-native-app/resources/icons/tags.svg"),
            Self::Terminal => {
                include_bytes!("../../taide-native-app/resources/problems/terminal.svg")
            }
            Self::Trash2 => include_bytes!("../../taide-native-app/resources/icons/trash-2.svg"),
            Self::TriangleAlert => {
                include_bytes!("../../taide-native-app/resources/problems/triangle-alert.svg")
            }
            Self::Type => include_bytes!("../../taide-native-app/resources/icons/type.svg"),
            Self::X => include_bytes!("../../taide-native-app/resources/keybindings/x.svg"),
            Self::ZoomIn => include_bytes!("../../taide-native-app/resources/icons/zoom-in.svg"),
            Self::ZoomOut => include_bytes!("../../taide-native-app/resources/icons/zoom-out.svg"),
        }
    }
}

#[derive(Default)]
struct Cache {
    scale: Option<f32>,
    textures: HashMap<(Lucide, u32), TextureHandle>,
}

type SharedCache = Arc<Mutex<Cache>>;

/// The white raster of `icon` at `size` points for this context's pixel scale, rasterized on
/// first use and kept for the context's life (replaced when the pixel scale changes).
pub fn texture(context: &Context, icon: Lucide, size: f32) -> Option<egui::TextureId> {
    let scale = context.pixels_per_point();
    let pixels = (size * scale).ceil();
    if !pixels.is_finite() || !(1.0..=MAX_RASTER_SIDE).contains(&pixels) {
        return None;
    }
    let side = pixels as u32;
    let cache = context.data_mut(|data| {
        data.get_temp_mut_or_default::<SharedCache>(Id::new(CACHE_KEY))
            .clone()
    });
    let mut cache = cache.lock();
    if cache.scale != Some(scale) {
        cache.textures.clear();
        cache.scale = Some(scale);
    }
    if let Some(texture) = cache.textures.get(&(icon, side)) {
        return Some(texture.id());
    }
    let options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_string: Box::new(|_, _| None),
            resolve_data: Box::new(|_, _, _| None),
        },
        ..Default::default()
    };
    let tree = usvg::Tree::from_data(icon.source(), &options).ok()?;
    let mut pixmap = tiny_skia::Pixmap::new(side, side)?;
    let ratio = pixels / VIEWBOX;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(ratio, ratio),
        &mut pixmap.as_mut(),
    );
    let texture = context.load_texture(
        format!("lucide-{icon:?}-{side}"),
        ColorImage::from_rgba_unmultiplied(
            [side as usize, side as usize],
            &pixmap.take_demultiplied(),
        ),
        egui::TextureOptions::LINEAR,
    );
    let id = texture.id();
    cache.textures.insert((icon, side), texture);
    Some(id)
}

/// Paints `icon` filling `rect` (a square), tinted with `color` like lucide's `currentColor`.
pub fn paint(painter: &Painter, rect: Rect, icon: Lucide, color: Color32) {
    let Some(texture) = texture(painter.ctx(), icon, rect.width()) else {
        return;
    };
    let rect = egui::emath::GuiRounding::round_to_pixels(rect, painter.pixels_per_point());
    let mut mesh = egui::Mesh::with_texture(texture);
    mesh.add_rect_with_uv(
        rect,
        Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
        color,
    );
    painter.add(egui::Shape::mesh(mesh));
}

/// `icon` as an image widget of `size` points, tinted with `color`.
pub fn image(context: &Context, icon: Lucide, size: f32, color: Color32) -> Option<Image<'static>> {
    texture(context, icon, size).map(|texture| {
        Image::new((texture, Vec2::splat(size)))
            .fit_to_exact_size(Vec2::splat(size))
            .tint(color)
    })
}

#[cfg(test)]
#[path = "lucide-icons-tests.rs"]
mod tests;
