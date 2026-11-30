use crate::color::{DocumentColor, Hsla, Hsva, Rgba};

const FULL_HUE: f64 = 360.0;
const PRESENTATION_FUNCTION_START: char = '(';

/// A color of the color picker: the RGBA value and the HSVA value it was built from, if any,
/// like Monaco's `Color` that keeps the hue of a gray built from HSVA.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PickerColor {
    pub rgba: Rgba,
    hsva: Option<Hsva>,
}

impl PickerColor {
    pub fn from_rgba(rgba: Rgba) -> Self {
        Self { rgba, hsva: None }
    }

    pub fn from_hsva(hsva: Hsva) -> Self {
        Self {
            rgba: Rgba::from_hsva(hsva),
            hsva: Some(hsva),
        }
    }

    /// The picker color of a provider color: channels rounded to 8 bits (`createColorHover`).
    pub fn from_document(color: DocumentColor) -> Self {
        Self::from_rgba(Rgba::from_document(color))
    }

    pub fn hsva(&self) -> Hsva {
        self.hsva.unwrap_or_else(|| Hsva::from_rgba(self.rgba))
    }

    /// The provider color sent for presentations (`updateColorPresentations`).
    pub fn to_document(&self) -> DocumentColor {
        self.rgba.to_document()
    }

    fn is_same(&self, other: &Self) -> bool {
        self.rgba == other.rgba
            && Hsla::from_rgba(self.rgba) == Hsla::from_rgba(other.rgba)
            && self.hsva() == other.hsva()
    }
}

/// One color presentation of a provider: the label shown in the picker header and, when the
/// provider gives a text edit, the text that replaces the color range instead of the label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Presentation {
    pub label: String,
    pub text: Option<String>,
}

impl Presentation {
    pub fn replacement(&self) -> &str {
        self.text.as_deref().unwrap_or(&self.label)
    }
}

/// The state of one color picker, like Monaco's `ColorPickerModel`.
#[derive(Debug, Clone, PartialEq)]
pub struct Model {
    pub original: PickerColor,
    color: PickerColor,
    presentations: Vec<Presentation>,
    index: usize,
}

impl Model {
    /// Builds the model of a document color and selects the presentation that matches the
    /// original text (`createColorHover`, `guessColorPresentation`).
    pub fn new(color: PickerColor, presentations: Vec<Presentation>, original_text: &str) -> Self {
        let mut model = Self {
            original: color,
            color,
            presentations,
            index: 0,
        };
        let text = original_text.to_lowercase();
        let prefix = text
            .split(PRESENTATION_FUNCTION_START)
            .next()
            .unwrap_or_default()
            .to_owned();
        let exact = model
            .presentations
            .iter()
            .position(|presentation| presentation.label == text);
        if let Some(index) = exact.or_else(|| {
            model
                .presentations
                .iter()
                .position(|presentation| presentation.label.to_lowercase().starts_with(&prefix))
        }) {
            model.index = index;
        }
        model
    }

    pub fn color(&self) -> PickerColor {
        self.color
    }

    pub fn presentation(&self) -> Option<&Presentation> {
        self.presentations.get(self.index)
    }

    pub fn presentation_index(&self) -> usize {
        self.index
    }

    /// Replaces the presentations, keeping the selected index when it still exists.
    pub fn set_presentations(&mut self, presentations: Vec<Presentation>) {
        if self.index >= presentations.len() {
            self.index = 0;
        }
        self.presentations = presentations;
    }

    /// Sets the color; returns whether it changed (`onDidChangeColor`).
    pub fn set_color(&mut self, color: PickerColor) -> bool {
        if self.color.is_same(&color) {
            return false;
        }
        self.color = color;
        true
    }

    /// Selects the next presentation (`selectNextColorPresentation`); the caller flushes.
    pub fn select_next_presentation(&mut self) {
        if self.presentations.is_empty() {
            return;
        }
        self.index = (self.index + 1) % self.presentations.len();
    }

    /// The saturation box moved to `saturation`/`value` (`onDidSaturationValueChange`).
    pub fn set_saturation_value(&mut self, saturation: f64, value: f64) -> bool {
        let hsva = self.color.hsva();
        self.set_color(PickerColor::from_hsva(Hsva::new(
            f64::from(hsva.h),
            saturation,
            value,
            hsva.a,
        )))
    }

    /// The opacity strip moved to `alpha` (`onDidOpacityChange`).
    pub fn set_opacity(&mut self, alpha: f64) -> bool {
        let hsva = self.color.hsva();
        self.set_color(PickerColor::from_hsva(Hsva::new(
            f64::from(hsva.h),
            hsva.s,
            hsva.v,
            alpha,
        )))
    }

    /// The hue strip moved to `position` from the top (`onDidHueChange`).
    pub fn set_hue(&mut self, position: f64) -> bool {
        let hsva = self.color.hsva();
        let hue = (1.0 - position) * FULL_HUE;
        self.set_color(PickerColor::from_hsva(Hsva::new(
            if hue == FULL_HUE { 0.0 } else { hue },
            hsva.s,
            hsva.v,
            hsva.a,
        )))
    }

    /// Restores the original color (click on the original color box).
    pub fn restore_original(&mut self) -> bool {
        self.set_color(self.original)
    }
}
