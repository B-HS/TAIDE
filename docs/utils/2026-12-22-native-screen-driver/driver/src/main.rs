use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use eframe::{egui_wgpu, wgpu};
use serde::Deserialize;
use taide_native_app::application::NativeApplication;
use taide_native_app::bootstrap::{Launch, restore};

#[derive(Deserialize)]
struct Scenario {
    data_dir: PathBuf,
    #[serde(default)]
    open: Vec<String>,
    #[serde(default = "default_size")]
    size: [f32; 2],
    #[serde(default = "default_scale")]
    scale: f32,
    out: PathBuf,
    #[serde(default)]
    text_gamma: Option<f32>,
    #[serde(default)]
    hinting: Option<bool>,
    steps: Vec<Step>,
}

fn default_size() -> [f32; 2] {
    [1400.0, 900.0]
}

fn default_scale() -> f32 {
    2.0
}

#[derive(Deserialize, Default, Debug)]
#[serde(default)]
struct Step {
    op: String,
    text: Option<String>,
    exact: bool,
    label: Option<String>,
    role: Option<String>,
    nth: usize,
    at: Option<[f32; 2]>,
    within: Option<[f32; 4]>,
    offset: [f32; 2],
    to: Option<[f32; 2]>,
    button: Option<String>,
    count: Option<usize>,
    key: Option<String>,
    mods: Option<String>,
    delta: [f32; 2],
    ms: Option<u64>,
    name: Option<String>,
    optional: bool,
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: egui_wgpu::Renderer,
}

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const WAIT_LIMIT: Duration = Duration::from_secs(20);
const DRAG_PAUSE: Duration = Duration::from_millis(30);
const TYPE_PAUSE: Duration = Duration::from_millis(15);

struct Text {
    text: String,
    rect: Rect,
    clip: Rect,
    size: f32,
    color: egui::Color32,
    opacity: f32,
}

struct Driver {
    text_gamma: Option<f32>,
    hinting: Option<bool>,
    app: NativeApplication,
    context: egui::Context,
    frame: eframe::Frame,
    gpu: Gpu,
    started: Instant,
    size: Vec2,
    scale: f32,
    pointer: Option<Pos2>,
    modifiers: Modifiers,
    shapes: Vec<egui::epaint::ClippedShape>,
    delay: Duration,
    nodes: Vec<(String, String, Rect)>,
}

fn collect(shape: &egui::Shape, clip: Rect, out: &mut Vec<Text>) {
    match shape {
        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| collect(shape, clip, out)),
        egui::Shape::Text(text) => {
            let rect = text.galley.rect.translate(text.pos.to_vec2());
            if rect.intersects(clip) && !text.galley.text().trim().is_empty() {
                let section = text.galley.job.sections.first();
                let color = text.override_text_color.unwrap_or_else(|| {
                    section.map_or(text.fallback_color, |section| {
                        if section.format.color == egui::Color32::PLACEHOLDER {
                            text.fallback_color
                        } else {
                            section.format.color
                        }
                    })
                });
                out.push(Text {
                    text: text.galley.text().to_owned(),
                    rect,
                    clip,
                    size: section.map_or(0.0, |section| section.format.font_id.size),
                    opacity: text.opacity_factor,
                    color,
                });
            }
        }
        _ => {}
    }
}

impl Driver {
    fn texts(&self) -> Vec<Text> {
        let mut out = Vec::new();
        for shape in &self.shapes {
            collect(&shape.shape, shape.clip_rect, &mut out);
        }
        out
    }

    fn step(&mut self, events: Vec<Event>) {
        let mut viewports = egui::ViewportIdMap::default();
        viewports.insert(
            egui::ViewportId::ROOT,
            egui::ViewportInfo {
                native_pixels_per_point: Some(self.scale),
                inner_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                outer_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
                monitor_size: Some(Vec2::new(2560.0, 1440.0)),
                focused: Some(true),
                ..Default::default()
            },
        );
        let mut input = egui::RawInput {
            viewports,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            max_texture_side: Some(8192),
            time: Some(self.started.elapsed().as_secs_f64()),
            events,
            focused: true,
            ..Default::default()
        };
        eframe::App::raw_input_hook(&mut self.app, &self.context, &mut input);
        if let Some(gamma) = self.text_gamma {
            self.context.all_styles_mut(|style| {
                style.visuals.text_options.color_transfer_function = egui::epaint::FontColorTransferFunction::Gamma(gamma);
            });
        }
        if let Some(hinting) = self.hinting {
            self.context.all_styles_mut(|style| style.visuals.text_options.font_hinting = hinting);
        }
        let app = &mut self.app;
        let frame = &mut self.frame;
        let mut output = self.context.run_ui(input, |ui| {
            eframe::App::logic(app, ui.ctx(), frame);
            eframe::App::ui(app, ui, frame);
        });
        for (id, deltas) in &output.textures_delta.set {
            for delta in deltas {
                self.gpu
                    .renderer
                    .update_texture(&self.gpu.device, &self.gpu.queue, *id, delta);
            }
        }
        for id in &output.textures_delta.free {
            self.gpu.renderer.free_texture(id);
        }
        output.textures_delta.clear();
        self.shapes = std::mem::take(&mut output.shapes);
        self.delay = output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .map_or(Duration::from_millis(50), |viewport| viewport.repaint_delay);
        if let Some(update) = output.platform_output.accesskit_update {
            let scale = f64::from(self.scale);
            self.nodes = update
                .nodes
                .iter()
                .filter_map(|(_, node)| {
                    let bounds = node.bounds()?;
                    let name = node.label().or_else(|| node.value()).unwrap_or_default();
                    Some((
                        format!("{:?}", node.role()),
                        name.to_owned(),
                        Rect::from_min_max(
                            Pos2::new((bounds.x0 / scale) as f32, (bounds.y0 / scale) as f32),
                            Pos2::new((bounds.x1 / scale) as f32, (bounds.y1 / scale) as f32),
                        ),
                    ))
                })
                .collect();
        }
    }

    fn settle(&mut self, duration: Duration) {
        let until = Instant::now() + duration;
        loop {
            self.step(Vec::new());
            if Instant::now() >= until {
                return;
            }
            std::thread::sleep(
                self.delay
                    .clamp(Duration::from_millis(4), Duration::from_millis(16)),
            );
        }
    }

    fn find(&self, step: &Step) -> Option<Pos2> {
        if let Some([x, y]) = step.at {
            return Some(Pos2::new(x, y));
        }
        let area = step.within.map(|[x0, y0, x1, y1]| {
            Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1, y1))
        });
        let inside = |rect: Rect| area.is_none_or(|area| area.contains(rect.center()));
        let offset = Vec2::new(step.offset[0], step.offset[1]);
        if let Some(label) = &step.label {
            return self
                .nodes
                .iter()
                .filter(|(role, name, rect)| {
                    (if step.exact { name == label } else { name.contains(label.as_str()) })
                        && step.role.as_ref().is_none_or(|wanted| role == wanted)
                        && rect.is_positive()
                        && inside(*rect)
                })
                .nth(step.nth)
                .map(|(_, _, rect)| rect.center() + offset);
        }
        let wanted = step.text.as_ref()?;
        self.texts()
            .into_iter()
            .filter(|text| {
                (if step.exact { text.text.trim() == wanted } else { text.text.contains(wanted.as_str()) })
                    && inside(text.rect)
            })
            .nth(step.nth)
            .map(|text| text.rect.intersect(text.clip).center() + offset)
    }

    fn locate(&mut self, step: &Step) -> Option<Pos2> {
        let deadline = Instant::now() + if step.optional { Duration::from_millis(500) } else { WAIT_LIMIT };
        loop {
            if let Some(found) = self.find(step) {
                return Some(found);
            }
            if Instant::now() >= deadline {
                if step.optional {
                    eprintln!("optional target missing: {step:?}");
                    return None;
                }
                panic!("target not found: {step:?}");
            }
            self.settle(Duration::from_millis(50));
        }
    }

    fn capture(&mut self, path: &std::path::Path) {
        let width = (self.size.x * self.scale).round() as u32;
        let height = (self.size.y * self.scale).round() as u32;
        let jobs = self.context.tessellate(self.shapes.clone(), self.scale);
        let descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [width, height],
            pixels_per_point: self.scale,
        };
        let extent = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let texture = self.gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("capture"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        let extra = self.gpu.renderer.update_buffers(
            &self.gpu.device,
            &self.gpu.queue,
            &mut encoder,
            &jobs,
            &descriptor,
        );
        let clear = eframe::App::clear_color(&self.app, &egui::Visuals::dark());
        {
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("capture"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color {
                                r: clear[0].into(),
                                g: clear[1].into(),
                                b: clear[2].into(),
                                a: clear[3].into(),
                            }),
                            store: wgpu::StoreOp::Store,
                        },
                        depth_slice: None,
                    })],
                    depth_stencil_attachment: None,
                    occlusion_query_set: None,
                    timestamp_writes: None,
                    multiview_mask: None,
                })
                .forget_lifetime();
            self.gpu.renderer.render(&mut pass, &jobs, &descriptor);
        }
        let row = (width * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("capture"),
            size: u64::from(row) * u64::from(height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: None,
                },
            },
            extent,
        );
        self.gpu
            .queue
            .submit(extra.into_iter().chain(std::iter::once(encoder.finish())));
        let slice = buffer.slice(..);
        slice.map_async(wgpu::MapMode::Read, |result| result.unwrap());
        self.gpu.device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
        let data = slice.get_mapped_range().unwrap();
        let pixels = data
            .chunks_exact(row as usize)
            .flat_map(|line| line[..(width * 4) as usize].iter().copied())
            .collect::<Vec<_>>();
        image::RgbaImage::from_raw(width, height, pixels).unwrap().save(path).unwrap();
        println!("captured {}", path.display());
    }

    fn dump(&self, path: &std::path::Path) {
        let round = |rect: Rect| {
            [rect.min.x, rect.min.y, rect.width(), rect.height()].map(|value| (value * 10.0).round() / 10.0)
        };
        let texts = self
            .texts()
            .into_iter()
            .map(|text| {
                serde_json::json!({
                    "text": text.text, "rect": round(text.rect), "size": text.size,
                    "color": text.color.to_hex(), "opacity": text.opacity,
                })
            })
            .collect::<Vec<_>>();
        let nodes = self
            .nodes
            .iter()
            .filter(|(_, name, _)| !name.is_empty())
            .map(|(role, name, rect)| serde_json::json!({ "role": role, "name": name, "rect": round(*rect) }))
            .collect::<Vec<_>>();
        std::fs::write(path, serde_json::to_string_pretty(&serde_json::json!({ "texts": texts, "nodes": nodes })).unwrap())
            .unwrap();
    }

    fn run(&mut self, step: &Step, out: &std::path::Path) {
        let pause = Duration::from_millis(step.ms.unwrap_or(120));
        match step.op.as_str() {
            "settle" => self.settle(pause),
            "wait" => {
                self.locate(step);
            }
            "move" => {
                if let Some(position) = self.locate(step) {
                    self.pointer = Some(position);
                    self.step(vec![Event::PointerMoved(position)]);
                    self.settle(pause);
                }
            }
            "click" => {
                let Some(position) = self.locate(step) else { return };
                let button = match step.button.as_deref() {
                    Some("right") => PointerButton::Secondary,
                    Some("middle") => PointerButton::Middle,
                    _ => PointerButton::Primary,
                };
                self.pointer = Some(position);
                self.step(vec![Event::PointerMoved(position)]);
                self.step(Vec::new());
                for _ in 0..step.count.unwrap_or(1) {
                    for pressed in [true, false] {
                        self.step(vec![Event::PointerButton {
                            pos: position,
                            button,
                            pressed,
                            modifiers: self.modifiers,
                        }]);
                    }
                }
                self.settle(pause);
            }
            "drag" => {
                let Some(position) = self.locate(step) else { return };
                let to = step.to.map(|[x, y]| Pos2::new(x, y)).unwrap();
                self.step(vec![Event::PointerMoved(position)]);
                self.settle(DRAG_PAUSE);
                self.step(vec![Event::PointerButton { pos: position, button: PointerButton::Primary, pressed: true, modifiers: self.modifiers }]);
                self.settle(DRAG_PAUSE);
                for index in 1..=8 {
                    let next = position.lerp(to, index as f32 / 8.0);
                    self.step(vec![Event::PointerMoved(next)]);
                    self.settle(DRAG_PAUSE);
                }
                if step.name.as_deref() != Some("hold") {
                    self.step(vec![Event::PointerButton { pos: to, button: PointerButton::Primary, pressed: false, modifiers: self.modifiers }]);
                }
                self.settle(pause);
            }
            "leave" => {
                self.pointer = None;
                self.step(vec![Event::PointerGone]);
                self.settle(pause);
            }
            "key" => {
                let names = step.mods.clone().unwrap_or_default();
                let has = |name: &str| names.split_whitespace().any(|part| part == name);
                let modifiers = Modifiers {
                    alt: has("alt"),
                    ctrl: has("ctrl"),
                    shift: has("shift"),
                    mac_cmd: has("cmd"),
                    command: has("cmd"),
                };
                let key = egui::Key::from_name(step.key.as_deref().unwrap()).expect("key name");
                self.modifiers = modifiers;
                self.step(vec![Event::ModifiersChanged(modifiers)]);
                for pressed in [true, false] {
                    self.step(vec![Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers }]);
                }
                self.modifiers = Modifiers::default();
                self.step(vec![Event::ModifiersChanged(Modifiers::default())]);
                self.settle(pause);
            }
            "type" => {
                for character in step.text.clone().unwrap().chars() {
                    self.step(vec![Event::Text(character.to_string())]);
                    self.settle(TYPE_PAUSE);
                }
                self.settle(pause);
            }
            "scroll" => {
                let Some(position) = self.locate(step) else { return };
                self.step(vec![Event::PointerMoved(position)]);
                self.step(vec![Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: Vec2::new(step.delta[0], step.delta[1]),
                    phase: egui::TouchPhase::Move,
                    modifiers: self.modifiers,
                }]);
                self.settle(pause);
            }
            "cover" => {
                let wanted = step.text.clone().unwrap();
                let mut flat = Vec::new();
                fn walk(shape: &egui::Shape, clip: Rect, out: &mut Vec<(egui::Shape, Rect)>) {
                    match shape {
                        egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| walk(shape, clip, out)),
                        egui::Shape::Noop => {}
                        other => out.push((other.clone(), clip)),
                    }
                }
                for shape in &self.shapes {
                    walk(&shape.shape, shape.clip_rect, &mut flat);
                }
                let index = flat.iter().position(|(shape, _)| matches!(shape, egui::Shape::Text(text) if text.galley.text().contains(&wanted))).unwrap();
                let egui::Shape::Text(text) = &flat[index].0 else { unreachable!() };
                let center = text.pos + text.galley.size() / 2.0;
                println!("text index {index} of {} pos {:?} center {center:?} clip {:?} glyphs {:?}", flat.len(), text.pos, flat[index].1, text.galley.rows.first().map(|row| row.visuals.mesh.vertices.len()));
                println!("family {:?}", text.galley.job.sections.first().map(|section| section.format.font_id.clone()));
                for (later, (shape, clip)) in flat.iter().enumerate() {
                    if shape.visual_bounding_rect().contains(center) && clip.contains(center) {
                        let kind = format!("{shape:?}");
                        println!("{} {later} clip {clip:?} {}", if later > index { "AFTER" } else { "before" }, &kind.chars().take(220).collect::<String>());
                    }
                }
            }
            "capture" => {
                let name = step.name.as_deref().unwrap();
                self.settle(pause);
                self.capture(&out.join(format!("{name}.png")));
                self.dump(&out.join(format!("{name}.json")));
            }
            other => panic!("unknown op {other}"),
        }
    }
}

fn main() {
    let print = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        print(info);
        std::process::exit(101);
    }));
    let outcome = std::panic::catch_unwind(run_scenario);
    std::process::exit(if outcome.is_ok() { 0 } else { 101 });
}

fn run_scenario() {
    taide_native_app::stderr_log::install();
    let path = std::env::args().nth(1).expect("scenario path");
    let scenario: Scenario = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    std::fs::create_dir_all(&scenario.out).unwrap();
    let arguments = ["--data-dir".to_owned(), scenario.data_dir.display().to_string()]
        .into_iter()
        .chain(scenario.open.iter().cloned());
    let launch = Launch::parse(arguments, || unreachable!()).unwrap();
    taide_native_app::file_log::attach(&launch.config.data_dir.join("logs")).unwrap();
    let runtime = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
    let gpu = runtime.block_on(async {
        let instance = wgpu::Instance::default();
        let adapter = instance.request_adapter(&wgpu::RequestAdapterOptions::default()).await.unwrap();
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                required_limits: adapter.limits(),
                ..Default::default()
            })
            .await
            .unwrap();
        let renderer = egui_wgpu::Renderer::new(&device, FORMAT, egui_wgpu::RendererOptions::default());
        Gpu { device, queue, renderer }
    });
    let tasks = taide_runtime::TaskSupervisor::new(runtime.handle().clone());
    let (state, warnings) = runtime.block_on(restore(launch.config, &tasks)).unwrap();
    let context = egui::Context::default();
    context.enable_accesskit();
    let app = NativeApplication::for_launch(
        &eframe::CreationContext::_new_kittest(context.clone()),
        runtime,
        state,
        tasks,
        std::env::current_exe().unwrap(),
        warnings,
        launch.scope,
    )
    .unwrap()
    .with_external_open(launch.external_open);
    let mut driver = Driver {
        text_gamma: scenario.text_gamma,
        hinting: scenario.hinting,
        app,
        context,
        frame: eframe::Frame::_new_kittest(),
        gpu,
        started: Instant::now(),
        size: Vec2::new(scenario.size[0], scenario.size[1]),
        scale: scenario.scale,
        pointer: None,
        modifiers: Modifiers::default(),
        shapes: Vec::new(),
        delay: Duration::ZERO,
        nodes: Vec::new(),
    };
    driver.settle(Duration::from_millis(1500));
    for step in &scenario.steps {
        driver.run(step, &scenario.out);
    }
    eframe::App::on_exit(&mut driver.app);
}
