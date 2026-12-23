use std::collections::HashMap;
use std::sync::Arc;

use egui::mutex::Mutex;
use egui::{Color32, ColorImage, Context, Id, Image, Painter, Rect, TextureHandle, Vec2};
use resvg::{tiny_skia, usvg};

const VIEWBOX: f32 = 24.0;
const STROKE_WIDTH: f32 = 2.0;
const HAIRLINE_WIDTH: f32 = 1.0;
const HAIRLINE_OVERSAMPLING: u32 = 4;
const MAX_RASTER_SIDE: f32 = 1024.0;
const CACHE_KEY: &str = "taide-lucide-icons";

/// Lucide icons drawn by the shared widgets and the screens without their own icon registry.
/// Each variant is the original `lucide-react` component of the same name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lucide {
    Check,
    ChevronDown,
    ChevronLeft,
    ChevronRight,
    ChevronsDownUp,
    CircleCheck,
    CircleX,
    Clock,
    Columns2,
    ExternalLink,
    FilePlus,
    FileQuestion,
    FileText,
    FileWarning,
    FolderOpen,
    FolderPlus,
    Info,
    Keyboard,
    LoaderCircle,
    Minus,
    Music,
    Pin,
    Plus,
    RefreshCw,
    Search,
    Settings,
    SquareTerminal,
    TableProperties,
    Terminal,
    TriangleAlert,
    Type,
    X,
    ZoomIn,
    ZoomOut,
}

impl Lucide {
    pub const ALL: [Self; 34] = [
        Self::Check,
        Self::ChevronDown,
        Self::ChevronLeft,
        Self::ChevronRight,
        Self::ChevronsDownUp,
        Self::CircleCheck,
        Self::CircleX,
        Self::Clock,
        Self::Columns2,
        Self::ExternalLink,
        Self::FilePlus,
        Self::FileQuestion,
        Self::FileText,
        Self::FileWarning,
        Self::FolderOpen,
        Self::FolderPlus,
        Self::Info,
        Self::Keyboard,
        Self::LoaderCircle,
        Self::Minus,
        Self::Music,
        Self::Pin,
        Self::Plus,
        Self::RefreshCw,
        Self::Search,
        Self::Settings,
        Self::SquareTerminal,
        Self::TableProperties,
        Self::Terminal,
        Self::TriangleAlert,
        Self::Type,
        Self::X,
        Self::ZoomIn,
        Self::ZoomOut,
    ];

    fn source(self) -> &'static [u8] {
        match self {
            Self::Check => include_bytes!("../../taide-native-app/resources/icons/check.svg"),
            Self::ChevronDown => {
                include_bytes!("../../taide-native-app/resources/icons/chevron-down.svg")
            }
            Self::ChevronLeft => {
                include_bytes!("../../taide-native-app/resources/icons/chevron-left.svg")
            }
            Self::ChevronRight => {
                include_bytes!("../../taide-native-app/resources/problems/chevron-right.svg")
            }
            Self::ChevronsDownUp => {
                include_bytes!("../../taide-native-app/resources/icons/chevrons-down-up.svg")
            }
            Self::CircleCheck => {
                include_bytes!("../../taide-native-app/resources/problems/circle-check.svg")
            }
            Self::CircleX => {
                include_bytes!("../../taide-native-app/resources/problems/circle-x.svg")
            }
            Self::Clock => include_bytes!("../../taide-native-app/resources/icons/clock.svg"),
            Self::Columns2 => {
                include_bytes!("../../taide-native-app/resources/icons/columns-2.svg")
            }
            Self::ExternalLink => {
                include_bytes!("../../taide-native-app/resources/icons/external-link.svg")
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
            Self::FolderOpen => {
                include_bytes!("../../taide-native-app/resources/icons/folder-open.svg")
            }
            Self::FolderPlus => {
                include_bytes!("../../taide-native-app/resources/icons/folder-plus.svg")
            }
            Self::Info => include_bytes!("../../taide-native-app/resources/problems/info.svg"),
            Self::Keyboard => {
                include_bytes!("../../taide-native-app/resources/keybindings/keyboard.svg")
            }
            Self::LoaderCircle => {
                include_bytes!("../../taide-native-app/resources/icons/loader-circle.svg")
            }
            Self::Minus => include_bytes!("../../taide-native-app/resources/icons/minus.svg"),
            Self::Music => include_bytes!("../../taide-native-app/resources/icons/music.svg"),
            Self::Pin => include_bytes!("../../taide-native-app/resources/icons/pin.svg"),
            Self::Plus => include_bytes!("../../taide-native-app/resources/icons/plus.svg"),
            Self::RefreshCw => {
                include_bytes!("../../taide-native-app/resources/icons/refresh-cw.svg")
            }
            Self::Search => include_bytes!("../../taide-native-app/resources/icons/search.svg"),
            Self::Settings => {
                include_bytes!("../../taide-native-app/resources/icons/settings.svg")
            }
            Self::SquareTerminal => {
                include_bytes!("../../taide-native-app/resources/icons/square-terminal.svg")
            }
            Self::TableProperties => {
                include_bytes!("../../taide-native-app/resources/icons/table-properties.svg")
            }
            Self::Terminal => {
                include_bytes!("../../taide-native-app/resources/problems/terminal.svg")
            }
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
    let pixmap = raster(icon, side)?;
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

fn raster(icon: Lucide, side: u32) -> Option<tiny_skia::Pixmap> {
    let options = usvg::Options {
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_string: Box::new(|_, _| None),
            resolve_data: Box::new(|_, _, _| None),
        },
        ..Default::default()
    };
    let tree = usvg::Tree::from_data(icon.source(), &options).ok()?;
    let render = |side: u32| {
        let mut pixmap = tiny_skia::Pixmap::new(side, side)?;
        let ratio = side as f32 / VIEWBOX;
        resvg::render(
            &tree,
            tiny_skia::Transform::from_scale(ratio, ratio),
            &mut pixmap.as_mut(),
        );
        Some(pixmap)
    };
    if side as f32 * STROKE_WIDTH / VIEWBOX > HAIRLINE_WIDTH {
        return render(side);
    }
    averaged(&render(side * HAIRLINE_OVERSAMPLING)?, side)
}

fn averaged(source: &tiny_skia::Pixmap, side: u32) -> Option<tiny_skia::Pixmap> {
    let factor = source.width() / side;
    let samples = (factor * factor) as f32;
    let mut pixmap = tiny_skia::Pixmap::new(side, side)?;
    for (index, target) in pixmap.pixels_mut().iter_mut().enumerate() {
        let (x, y) = (index as u32 % side * factor, index as u32 / side * factor);
        let mut sum = [0.0_f32; 4];
        for offset in 0..factor * factor {
            let pixel = source.pixel(x + offset % factor, y + offset / factor)?;
            let channels = [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()];
            for (sum, channel) in sum.iter_mut().zip(channels) {
                *sum += f32::from(channel);
            }
        }
        let [red, green, blue, alpha] = sum.map(|sum| (sum / samples).round() as u8);
        *target = tiny_skia::PremultipliedColorU8::from_rgba(red, green, blue, alpha)?;
    }
    Some(pixmap)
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
