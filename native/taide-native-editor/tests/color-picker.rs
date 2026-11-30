use taide_native_editor::color::{self, DocumentColor, Hsva, Rgba};
use taide_native_editor::color_picker::{Model, PickerColor, Presentation};

include!("fixtures/color-picker-oracle.rs");

fn js(value: f64) -> String {
    if value.fract() == 0.0 {
        return format!("{}", value as i64);
    }
    format!("{value}")
}

fn presentations(color: DocumentColor) -> Vec<Presentation> {
    color::default_presentations(color)
        .into_iter()
        .map(|label| Presentation { label, text: None })
        .collect()
}

fn describe(model: &Model) -> String {
    let rgba = model.color().rgba;
    let hsva = model.color().hsva();
    [
        rgba.r.to_string(),
        rgba.g.to_string(),
        rgba.b.to_string(),
        js(rgba.a),
        hsva.h.to_string(),
        js(hsva.s),
        js(hsva.v),
        js(hsva.a),
        model.presentation_index().to_string(),
        model
            .presentation()
            .map_or_else(|| "-".into(), |presentation| presentation.label.clone()),
    ]
    .join(" ")
}

#[test]
fn 색_선택기_rgba와_hsva_변환은_monaco_color_모델과_같다() {
    for ([r, g, b], a, expected) in RGBA_TO_HSVA {
        let hsva = Hsva::from_rgba(Rgba::new(f64::from(*r), f64::from(*g), f64::from(*b), *a));
        assert_eq!(
            [hsva.h.to_string(), js(hsva.s), js(hsva.v), js(hsva.a)].join(" "),
            *expected
        );
    }
    for ([h, s, v, a], expected) in HSVA_TO_RGBA {
        let rgba = Rgba::from_hsva(Hsva::new(*h, *s, *v, *a));
        assert_eq!(
            format!(
                "{} {} {} {} {}",
                rgba.r,
                rgba.g,
                rgba.b,
                js(rgba.a),
                rgba.is_lighter()
            ),
            *expected
        );
    }
}

#[test]
fn 색_선택기_모델의_표현_추정_순환_띠_조작_원래색_복원은_monaco_color_picker_model과_같다() {
    for ([red, green, blue, alpha], text, operations, expected) in MODEL_CASES {
        let document = DocumentColor {
            red: *red,
            green: *green,
            blue: *blue,
            alpha: *alpha,
        };
        let mut model = Model::new(
            PickerColor::from_document(document),
            presentations(document),
            text,
        );
        let mut steps = vec![describe(&model)];
        for (name, first, second) in *operations {
            let changed = match *name {
                "next" => {
                    model.select_next_presentation();
                    false
                }
                "restore" => model.restore_original(),
                "sv" => model.set_saturation_value(*first, *second),
                "opacity" => model.set_opacity(*first),
                "hue" => model.set_hue(*first),
                other => panic!("{other}"),
            };
            if changed {
                model.set_presentations(presentations(model.color().to_document()));
            }
            steps.push(describe(&model));
        }
        assert_eq!(steps.join("\n"), *expected, "{text}");
    }
}

#[test]
fn 색_표현의_치환_글자는_text_edit가_있으면_그것을_없으면_label을_쓴다() {
    let plain = Presentation {
        label: "#fff".into(),
        text: None,
    };
    let quoted = Presentation {
        label: "#fff".into(),
        text: Some("\"#fff\"".into()),
    };
    assert_eq!(
        (plain.replacement(), quoted.replacement()),
        ("#fff", "\"#fff\"")
    );
}
