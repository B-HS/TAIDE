use std::collections::HashMap;

use eframe::egui;
use taide_model::{
    error::{AppError, AppResult},
    ids::TabId,
};
use url::Url;
#[cfg(target_os = "macos")]
use wry::WebViewBuilderExtDarwin;

pub struct Placement {
    pub tab: TabId,
    pub source: Url,
    pub bounds: egui::Rect,
    pub background: [u8; 4],
    pub focused: bool,
}

#[cfg(any(target_os = "macos", test))]
fn eligible(placement: &Placement, live: &HashMap<TabId, Url>) -> bool {
    live.get(&placement.tab) == Some(&placement.source)
        && placement.bounds.is_finite()
        && placement.bounds.is_positive()
}

#[cfg(any(target_os = "macos", test))]
fn uncovered(bounds: egui::Rect, cover: Option<egui::Rect>) -> Option<egui::Rect> {
    let Some(cover) = cover.filter(|cover| cover.intersects(bounds)) else {
        return Some(bounds);
    };
    let mut beside = [bounds; 4];
    beside[0].max.y = cover.top();
    beside[1].min.y = cover.bottom();
    beside[2].max.x = cover.left();
    beside[3].min.x = cover.right();
    beside
        .into_iter()
        .filter(|rect| rect.is_positive())
        .max_by(|left, right| left.area().total_cmp(&right.area()))
}

#[cfg(any(target_os = "macos", test))]
fn allowed_navigation(source: &Url, candidate: &str) -> bool {
    Url::parse(candidate).is_ok_and(|candidate| {
        candidate.scheme() == source.scheme()
            && candidate.host_str() == source.host_str()
            && candidate.port() == source.port()
            && candidate.username().is_empty()
            && candidate.password().is_none()
            && candidate.path() == source.path()
            && candidate.query() == source.query()
    })
}

#[cfg(target_os = "macos")]
struct Child {
    source: Url,
    view: wry::WebView,
    visible: bool,
    focused: bool,
    background: [u8; 4],
    crashed: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

#[cfg(target_os = "macos")]
fn handle_drag(drags: &crate::file_drop::WebDrags, tab: &TabId, event: wry::DragDropEvent) -> bool {
    match event {
        wry::DragDropEvent::Enter { paths, .. } => drags.enter(tab, &paths),
        wry::DragDropEvent::Over { .. } => drags.over(tab),
        wry::DragDropEvent::Drop { paths, .. } => drags.drop_paths(tab, &paths),
        wry::DragDropEvent::Leave => drags.leave(tab),
        _ => false,
    }
}

#[cfg(target_os = "macos")]
fn drag_handler(
    ignores_drops: bool,
    drags: crate::file_drop::WebDrags,
    tab: TabId,
    repaint: egui::Context,
) -> impl Fn(wry::DragDropEvent) -> bool + 'static {
    move |event| {
        if ignores_drops {
            return false;
        }
        let is_kept = handle_drag(&drags, &tab, event);
        repaint.request_repaint();
        is_kept
    }
}

#[derive(Default)]
pub struct Views {
    #[cfg(target_os = "macos")]
    children: HashMap<TabId, Child>,
    drags: crate::file_drop::WebDrags,
    ignores_drops: bool,
}

impl Views {
    /// Web views of an auxiliary window, which like the original never subscribes to OS file
    /// drops: a drag over them stays with the web view's default handling.
    pub(crate) fn ignoring_drops() -> Self {
        Self {
            ignores_drops: true,
            ..Self::default()
        }
    }

    pub fn clear(&mut self) {
        #[cfg(target_os = "macos")]
        for (tab, _) in self.children.drain() {
            self.drags.forget(&tab);
        }
    }

    pub(crate) fn drags(&self) -> &crate::file_drop::WebDrags {
        &self.drags
    }

    /// Opens, places, shows and hides the web views of `placements`. They are above everything egui
    /// paints, so one that reaches into `cover` shrinks to its largest side the cover leaves free
    /// and hides when none is left.
    #[cfg(target_os = "macos")]
    pub fn sync(
        &mut self,
        parent: &impl wry::raw_window_handle::HasWindowHandle,
        context: &egui::Context,
        live: &HashMap<TabId, Url>,
        placements: &[Placement],
        cover: Option<egui::Rect>,
        enabled: bool,
    ) -> AppResult<()> {
        let shown_area = |placement: &Placement| {
            if !enabled || !eligible(placement, live) {
                return None;
            }
            uncovered(placement.bounds, cover)
        };
        self.children.retain(|tab, child| {
            let is_kept = live.get(tab) == Some(&child.source)
                && placements
                    .iter()
                    .any(|placement| &placement.tab == tab && eligible(placement, live));
            if !is_kept {
                self.drags.forget(tab);
            }
            is_kept
        });
        if self
            .children
            .values()
            .any(|child| child.crashed.load(std::sync::atomic::Ordering::Acquire))
        {
            return Err(AppError::Internal(
                "preview web content process terminated".into(),
            ));
        }
        let has_web_focus = placements
            .iter()
            .any(|placement| placement.focused && shown_area(placement).is_some());
        if !has_web_focus {
            for child in self.children.values_mut().filter(|child| child.focused) {
                child.view.focus_parent().map_err(|_| {
                    AppError::Internal("preview parent focus could not be restored".into())
                })?;
                child.focused = false;
            }
        }
        let scale = f64::from(context.pixels_per_point());
        for placement in placements {
            let Some(area) = shown_area(placement) else {
                continue;
            };
            crate::preview_web_document::validate_document_source(&placement.source)?;
            if placement.source.scheme() != "http" {
                return Err(crate::preview::invalid(
                    "web view requires the approved HTTP transport",
                ));
            }
            let bounds = wry::Rect {
                position: wry::dpi::PhysicalPosition::new(
                    f64::from(area.min.x) * scale,
                    f64::from(area.min.y) * scale,
                )
                .into(),
                size: wry::dpi::PhysicalSize::new(
                    f64::from(area.width()) * scale,
                    f64::from(area.height()) * scale,
                )
                .into(),
            };
            if !self.children.contains_key(&placement.tab) {
                let source = placement.source.clone();
                let [red, green, blue, alpha] = placement.background;
                let crashed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
                let report_crash = crashed.clone();
                let repaint = context.clone();
                let view = wry::WebViewBuilder::new()
                    .with_url(placement.source.as_str())
                    .with_bounds(bounds)
                    .with_background_color((red, green, blue, alpha))
                    .with_javascript_disabled()
                    .with_incognito(true)
                    .with_devtools(false)
                    .with_clipboard(false)
                    .with_general_autofill_enabled(false)
                    .with_allow_link_preview(false)
                    .with_back_forward_navigation_gestures(false)
                    .with_on_web_content_process_terminate_handler(move || {
                        report_crash.store(true, std::sync::atomic::Ordering::Release);
                        repaint.request_repaint();
                    })
                    .with_focused(false)
                    .with_visible(false)
                    .with_navigation_handler(move |candidate| {
                        allowed_navigation(&source, &candidate)
                    })
                    .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
                    .with_download_started_handler(|_, _| false)
                    .with_drag_drop_handler(drag_handler(
                        self.ignores_drops,
                        self.drags.clone(),
                        placement.tab.clone(),
                        context.clone(),
                    ))
                    .build_as_child(parent)
                    .map_err(|_| {
                        AppError::Internal("isolated preview web view could not be created".into())
                    })?;
                self.children.insert(
                    placement.tab.clone(),
                    Child {
                        source: placement.source.clone(),
                        view,
                        visible: false,
                        focused: false,
                        background: placement.background,
                        crashed,
                    },
                );
            }
            let Some(child) = self.children.get_mut(&placement.tab) else {
                continue;
            };
            if child.background != placement.background {
                let [red, green, blue, alpha] = placement.background;
                child
                    .view
                    .set_background_color((red, green, blue, alpha))
                    .map_err(|_| {
                        AppError::Internal("preview background could not be updated".into())
                    })?;
                child.background = placement.background;
            }
            child
                .view
                .set_bounds(bounds)
                .map_err(|_| AppError::Internal("preview bounds could not be updated".into()))?;
            if !child.visible {
                child
                    .view
                    .set_visible(true)
                    .map_err(|_| AppError::Internal("preview view could not be shown".into()))?;
                child.visible = true;
            }
            if placement.focused && !child.focused {
                child.view.focus().map_err(|_| {
                    AppError::Internal("preview focus could not be acquired".into())
                })?;
            }
            child.focused = placement.focused;
        }
        for (tab, child) in &mut self.children {
            let is_visible = placements
                .iter()
                .any(|placement| &placement.tab == tab && shown_area(placement).is_some());
            if is_visible || !child.visible {
                continue;
            }
            child
                .view
                .set_visible(false)
                .map_err(|_| AppError::Internal("preview view could not be hidden".into()))?;
            if child.focused {
                child.view.focus_parent().map_err(|_| {
                    AppError::Internal("preview parent focus could not be restored".into())
                })?;
            }
            child.visible = false;
            child.focused = false;
        }
        Ok(())
    }

    #[cfg(not(target_os = "macos"))]
    pub fn sync<Parent: ?Sized>(
        &mut self,
        _: &Parent,
        _: &egui::Context,
        _: &HashMap<TabId, Url>,
        placements: &[Placement],
        _: Option<egui::Rect>,
        _: bool,
    ) -> AppResult<()> {
        if placements.is_empty() {
            return Ok(());
        }
        Err(AppError::Internal(
            "isolated preview renderer is not implemented on this platform".into(),
        ))
    }
}

impl Views {
    /// The tabs whose web view is open, shown or hidden.
    #[cfg(target_os = "macos")]
    pub fn open_tabs(&self) -> std::collections::HashSet<TabId> {
        self.children.keys().cloned().collect()
    }

    #[cfg(not(target_os = "macos"))]
    pub fn open_tabs(&self) -> std::collections::HashSet<TabId> {
        std::collections::HashSet::new()
    }

    /// Runs a host script in the open web views of `tabs` and returns the tabs it reached.
    #[cfg(target_os = "macos")]
    pub fn evaluate(
        &self,
        tabs: &std::collections::HashSet<TabId>,
        script: &str,
    ) -> std::collections::HashSet<TabId> {
        self.children
            .iter()
            .filter(|(tab, child)| {
                tabs.contains(*tab) && child.view.evaluate_script(script).is_ok()
            })
            .map(|(tab, _)| tab.clone())
            .collect()
    }

    #[cfg(not(target_os = "macos"))]
    pub fn evaluate(
        &self,
        _: &std::collections::HashSet<TabId>,
        _: &str,
    ) -> std::collections::HashSet<TabId> {
        std::collections::HashSet::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_view_placementは_閉じた_tab_古い_source_非有限と空のboundsを拒否する() {
        let tab = TabId::new();
        let source = Url::parse("http://127.0.0.1:32101/prj-synthetic/root/index.html").unwrap();
        let live = HashMap::from([(tab.clone(), source.clone())]);
        let bounds = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1.0, 1.0));
        let mut placement = Placement {
            tab,
            source,
            bounds,
            background: [0; 4],
            focused: false,
        };
        assert!(eligible(&placement, &live));
        assert!(!eligible(&placement, &HashMap::new()));
        placement.source = Url::parse("http://127.0.0.1:32101/prj-new/root/index.html").unwrap();
        assert!(!eligible(&placement, &live));
        placement.source = live.get(&placement.tab).unwrap().clone();
        for bounds in [
            egui::Rect::NOTHING,
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::ZERO),
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(f32::NAN, 1.0)),
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(f32::INFINITY, 1.0)),
        ] {
            placement.bounds = bounds;
            assert!(!eligible(&placement, &live));
        }
    }

    #[test]
    fn 알림과_겹친_web_view는_겹치지_않는_가장_넓은_쪽으로_줄고_남는_곳이_없으면_숨는다() {
        let bounds = egui::Rect::from_min_max(egui::pos2(300.0, 60.0), egui::pos2(1400.0, 860.0));
        assert_eq!(uncovered(bounds, None), Some(bounds));
        let elsewhere = egui::Rect::from_min_max(egui::pos2(0.0, 780.0), egui::pos2(280.0, 850.0));
        assert_eq!(uncovered(bounds, Some(elsewhere)), Some(bounds));
        let bottom_right =
            egui::Rect::from_min_max(egui::pos2(1020.0, 780.0), egui::pos2(1376.0, 850.0));
        assert_eq!(
            uncovered(bounds, Some(bottom_right)),
            Some(egui::Rect::from_min_max(
                bounds.min,
                egui::pos2(bounds.right(), bottom_right.top())
            ))
        );
        let top_center = egui::Rect::from_min_max(egui::pos2(520.0, 24.0), egui::pos2(876.0, 94.0));
        assert_eq!(
            uncovered(bounds, Some(top_center)),
            Some(egui::Rect::from_min_max(
                egui::pos2(bounds.left(), top_center.bottom()),
                bounds.max
            ))
        );
        let narrow = egui::Rect::from_min_max(egui::pos2(300.0, 60.0), egui::pos2(700.0, 160.0));
        let left = egui::Rect::from_min_max(egui::pos2(300.0, 60.0), egui::pos2(500.0, 160.0));
        assert_eq!(
            uncovered(narrow, Some(left)),
            Some(egui::Rect::from_min_max(left.right_top(), narrow.max))
        );
        assert_eq!(uncovered(narrow, Some(narrow.expand(1.0))), None);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn 미리보기_web_view의_파일_drag는_앱_drop으로_넘기고_파일이_없는_drag는_기본_처리에_둔다() {
        let drags = crate::file_drop::WebDrags::default();
        let tab = TabId::new();
        let paths = vec![std::path::PathBuf::from("/synthetic/root/a.txt")];
        let position = (0, 0);
        assert!(!handle_drag(
            &drags,
            &tab,
            wry::DragDropEvent::Enter {
                paths: Vec::new(),
                position
            }
        ));
        assert!(!drags.is_hovering());
        assert!(!handle_drag(
            &drags,
            &tab,
            wry::DragDropEvent::Over { position }
        ));
        assert!(!handle_drag(
            &drags,
            &tab,
            wry::DragDropEvent::Drop {
                paths: paths.clone(),
                position
            }
        ));
        assert!(drags.take_dropped().is_empty());
        let enter = || wry::DragDropEvent::Enter {
            paths: paths.clone(),
            position,
        };
        assert!(handle_drag(&drags, &tab, enter()));
        assert!(drags.is_hovering());
        assert!(handle_drag(
            &drags,
            &tab,
            wry::DragDropEvent::Over { position }
        ));
        assert!(handle_drag(&drags, &tab, wry::DragDropEvent::Leave));
        assert!(!drags.is_hovering());
        assert!(handle_drag(&drags, &tab, enter()));
        assert!(handle_drag(
            &drags,
            &tab,
            wry::DragDropEvent::Drop {
                paths: paths.clone(),
                position
            }
        ));
        assert!(!drags.is_hovering());
        assert_eq!(
            drags.take_dropped(),
            vec!["/synthetic/root/a.txt".to_owned()]
        );
        assert!(drags.take_dropped().is_empty());
        assert!(handle_drag(&drags, &tab, enter()));
        drags.forget(&tab);
        assert!(!drags.is_hovering());
        assert!(!handle_drag(
            &drags,
            &tab,
            wry::DragDropEvent::Over { position }
        ));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn 보조_창_web_view의_drag_처리기는_파일_drag도_앱_drop으로_넘기지_않고_기본_처리에_둔다() {
        let drags = crate::file_drop::WebDrags::default();
        let tab = TabId::new();
        let paths = vec![std::path::PathBuf::from("/synthetic/root/a.txt")];
        let position = (0, 0);
        let handler = drag_handler(true, drags.clone(), tab, egui::Context::default());
        assert!(!handler(wry::DragDropEvent::Enter {
            paths: paths.clone(),
            position
        }));
        assert!(!drags.is_hovering());
        assert!(!handler(wry::DragDropEvent::Over { position }));
        assert!(!handler(wry::DragDropEvent::Drop { paths, position }));
        assert!(drags.take_dropped().is_empty());
        assert!(Views::ignoring_drops().ignores_drops);
        assert!(!Views::default().ignores_drops);
    }

    #[test]
    fn web_view_navigationは_同じ_documentの_fragment以外を拒否する() {
        let source = Url::parse("http://127.0.0.1:32101/prj-synthetic/root/index.html").unwrap();
        assert!(allowed_navigation(&source, source.as_str()));
        assert!(allowed_navigation(&source, &format!("{source}#section")));
        for candidate in [
            "https://external.invalid",
            "file:///root/index.html",
            "javascript:synthetic()",
            "data:text/html,synthetic",
            "http://127.0.0.1:32102/prj-synthetic/root/index.html",
            "http://127.0.0.1:32101/prj-other/root/index.html",
            "http://user@127.0.0.1:32101/prj-synthetic/root/index.html",
            "http://127.0.0.1:32101/prj-synthetic/root/index.html?q=1",
        ] {
            assert!(!allowed_navigation(&source, candidate));
        }
    }
}
