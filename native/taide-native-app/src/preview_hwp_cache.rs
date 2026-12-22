use std::collections::{HashMap, HashSet};
use std::path::Path;

use eframe::egui::{self, TextureHandle};
use taide_model::ids::TabId;

use crate::preview::{Display, Failure, Fitted, Picture, Preview, invalid, is_hidden};
use crate::preview_hwp::{MAX_PAGES, Page, Request, Snapshot};

struct Ready {
    page: usize,
    fitted: Option<Fitted>,
    bytes: usize,
}

struct View {
    path: String,
    page: usize,
    total_pages: Option<usize>,
    snapshot: Option<Snapshot>,
    ready: Option<Ready>,
    loading: Option<u64>,
    has_source: bool,
    is_outdated: bool,
    failed: Option<Failure>,
    scroll_generation: u64,
    shown: u64,
}

impl View {
    fn new(path: String) -> Self {
        Self {
            path,
            page: 0,
            total_pages: None,
            snapshot: None,
            ready: None,
            loading: None,
            has_source: false,
            is_outdated: false,
            failed: None,
            scroll_generation: 0,
            shown: 0,
        }
    }

    fn invalidate(&mut self) {
        self.snapshot = None;
        self.loading = None;
        self.is_outdated = true;
    }
}

#[derive(Default)]
pub struct Cache {
    views: HashMap<TabId, View>,
    active: Option<Request>,
    token: u64,
    frame: u64,
}

impl Cache {
    pub(crate) fn begin_frame(&mut self) {
        self.frame += 1;
    }

    pub(crate) fn ensure(&mut self, tab: &TabId, path: &str) {
        if self.views.get(tab).is_none_or(|view| view.path != path) {
            self.views.insert(tab.clone(), View::new(path.into()));
        }
        if let Some(view) = self.views.get_mut(tab) {
            view.shown = self.frame;
        }
    }

    pub(crate) fn make_room(&mut self, bytes: usize) {
        while self.retained_bytes() > bytes {
            let frame = self.frame;
            let Some(view) = self
                .views
                .values_mut()
                .filter(|view| view.ready.is_some() || view.snapshot.is_some())
                .filter(|view| is_hidden(view.shown, frame))
                .min_by_key(|view| view.shown)
            else {
                return;
            };
            view.ready = None;
            view.snapshot = None;
        }
    }

    pub fn reconcile(&mut self, paths: &HashMap<TabId, String>) {
        self.views.retain(|tab, view| {
            let Some(path) = paths.get(tab) else {
                return false;
            };
            if &view.path != path {
                *view = View::new(path.clone());
            }
            true
        });
    }

    pub fn invalidate(&mut self, path: &str) {
        for view in self.views.values_mut().filter(|view| view.path == path) {
            view.invalidate();
        }
    }

    pub fn invalidate_root(&mut self, root: &str) {
        for view in self
            .views
            .values_mut()
            .filter(|view| Path::new(&view.path).starts_with(root))
        {
            view.invalidate();
        }
    }

    pub fn invalidate_all(&mut self) {
        for view in self.views.values_mut() {
            view.invalidate();
        }
    }

    pub fn selection(&self, tab: &TabId) -> Option<usize> {
        self.views.get(tab).map(|view| view.page)
    }

    pub fn total_pages(&self, tab: &TabId) -> Option<usize> {
        self.views.get(tab).and_then(|view| view.total_pages)
    }

    pub fn has_source(&self, tab: &TabId) -> bool {
        self.views.get(tab).is_some_and(|view| view.has_source)
    }

    pub(crate) fn scroll_generation(&self, tab: &TabId) -> u64 {
        self.views.get(tab).map_or(0, |view| view.scroll_generation)
    }

    pub fn source_ready(&mut self, request: &Request) {
        if self.active.as_ref() != Some(request) {
            return;
        }
        if let Some(view) = self.views.get_mut(&request.tab)
            && view.path == request.path
            && view.loading == Some(request.token)
        {
            view.has_source = true;
            if view.is_outdated && matches!(view.failed, Some(Failure::Read(_))) {
                view.page = 0;
                view.total_pages = None;
                view.ready = None;
                view.failed = None;
                view.is_outdated = false;
            }
        }
    }

    /// Starts `tab` over on its first page, as a remounted preview does; the loaded source stays.
    pub(crate) fn remount(&mut self, tab: &TabId) {
        if let Some(view) = self.views.get_mut(tab) {
            view.page = 0;
        }
    }

    pub fn change(&mut self, tab: &TabId, page: usize) -> bool {
        let Some(view) = self.views.get_mut(tab) else {
            return false;
        };
        if view.total_pages.is_none_or(|total| page >= total) || page == view.page {
            return false;
        }
        view.page = page;
        view.failed = None;
        true
    }

    pub fn begin(&mut self, tab: &TabId, path: &str, display: Display) -> Option<Request> {
        self.ensure(tab, path);
        if self.active.is_some() {
            return None;
        }
        let view = self.views.get(tab)?;
        if view.loading.is_some()
            || (!view.is_outdated
                && (view.failed.is_some()
                    || view
                        .ready
                        .as_ref()
                        .is_some_and(|ready| ready.page == view.page)))
        {
            return None;
        }
        self.request(tab, path, display)
    }

    pub(crate) fn refresh(
        &mut self,
        context: &egui::Context,
        tab: &TabId,
        path: &str,
        display: Display,
    ) -> Option<Request> {
        if self.active.is_some() {
            return None;
        }
        let view = self.views.get_mut(tab)?;
        if view.loading.is_some() || view.is_outdated || view.failed.is_some() {
            return None;
        }
        view.ready
            .as_mut()
            .filter(|ready| ready.page == view.page)
            .and_then(|ready| ready.fitted.as_mut())
            .is_some_and(|fitted| fitted.is_due(context, display))
            .then(|| self.request(tab, path, display))
            .flatten()
    }

    fn request(&mut self, tab: &TabId, path: &str, display: Display) -> Option<Request> {
        let snapshot = self
            .views
            .values()
            .find(|view| view.path == path && view.snapshot.is_some())
            .and_then(|view| view.snapshot.clone());
        let view = self.views.get_mut(tab)?;
        self.token = self.token.checked_add(1)?;
        view.has_source |= snapshot.is_some();
        let request = Request {
            tab: tab.clone(),
            path: path.into(),
            token: self.token,
            page: if view.is_outdated { 0 } else { view.page },
            display,
            snapshot,
        };
        view.loading = Some(request.token);
        self.active = Some(request.clone());
        Some(request)
    }

    pub fn cancelled(&mut self, request: &Request) {
        if self.active.as_ref() != Some(request) {
            return;
        }
        self.active = None;
        if let Some(view) = self.views.get_mut(&request.tab)
            && view.loading == Some(request.token)
        {
            view.loading = None;
        }
    }

    pub fn reset_pending(&mut self) {
        if let Some(request) = self.active.clone() {
            self.cancelled(&request);
        }
    }

    pub fn retained_bytes(&self) -> usize {
        let mut snapshots = HashSet::new();
        self.views
            .values()
            .map(|view| {
                let pixels = view.ready.as_ref().map_or(0, |ready| ready.bytes);
                let source = view
                    .snapshot
                    .as_ref()
                    .filter(|snapshot| snapshots.insert(snapshot.identity()))
                    .map_or(0, Snapshot::retained_bytes);
                pixels.saturating_add(source)
            })
            .fold(0, usize::saturating_add)
    }

    fn is_held(&self, snapshot: &Snapshot) -> bool {
        self.views
            .values()
            .any(|view| view.snapshot.as_ref() == Some(snapshot))
    }

    pub(crate) fn growth(&self, request: &Request, page: &Page) -> usize {
        let replaced = self
            .views
            .get(&request.tab)
            .and_then(|view| view.ready.as_ref())
            .map_or(0, |ready| ready.bytes);
        let pixels = page.preview.as_ref().map_or(0, Preview::retained_bytes);
        let source = page
            .snapshot
            .as_ref()
            .filter(|snapshot| !self.is_held(snapshot))
            .map_or(0, Snapshot::retained_bytes);
        pixels.saturating_add(source).saturating_sub(replaced)
    }

    pub fn accept(
        &mut self,
        context: &egui::Context,
        request: Request,
        result: Result<Page, Failure>,
        other_bytes: usize,
    ) {
        if self.active.as_ref() != Some(&request) {
            return;
        }
        self.active = None;
        let used = self.retained_bytes();
        let Some(view) = self.views.get_mut(&request.tab) else {
            return;
        };
        if view.path != request.path || view.loading != Some(request.token) {
            return;
        }
        view.loading = None;
        let is_refresh = !view.is_outdated
            && view
                .ready
                .as_ref()
                .is_some_and(|ready| ready.page == request.page && ready.fitted.is_some());
        if view.is_outdated {
            view.page = request.page;
            view.is_outdated = false;
        }
        if view.page != request.page {
            return;
        }
        let mut old_ready = view.ready.take();
        let released = old_ready.as_ref().map_or(0, |ready| ready.bytes);
        let old_snapshot = view.snapshot.take();
        let shared = self
            .views
            .values()
            .any(|view| view.snapshot == old_snapshot);
        let source_released = old_snapshot
            .as_ref()
            .filter(|_| !shared)
            .map_or(0, Snapshot::retained_bytes);
        let result = result.and_then(|page| {
            if page.total_pages > MAX_PAGES
                || (page.total_pages == 0 && (request.page != 0 || page.preview.is_some()))
                || (page.total_pages > 0 && request.page >= page.total_pages)
            {
                return Err(Failure::Decode(invalid(
                    "HWP reply has invalid page metadata",
                )));
            }
            if page.preview.as_ref().is_some_and(Preview::is_animated) {
                return Err(Failure::Decode(invalid(
                    "HWP page cannot contain raster animation",
                )));
            }
            if is_refresh && page.preview.is_none() {
                return Err(Failure::Decode(invalid("HWP page could not be redrawn")));
            }
            let bytes = page.preview.as_ref().map_or(0, Preview::retained_bytes);
            let source_bytes = page
                .snapshot
                .as_ref()
                .filter(|snapshot| !self.is_held(snapshot))
                .map_or(0, Snapshot::retained_bytes);
            if used
                .checked_sub(released + source_released)
                .and_then(|used| used.checked_add(other_bytes))
                .and_then(|used| used.checked_add(bytes))
                .and_then(|used| used.checked_add(source_bytes))
                .is_none_or(|total| total > crate::preview::MAX_TEXTURE_BYTES)
            {
                if !is_refresh && let Some(snapshot) = &page.snapshot {
                    snapshot.discard();
                }
                return Err(Failure::Decode(invalid("native HWP preview cache is full")));
            }
            let name = format!("native-hwp-{}", request.token);
            let fitted = page
                .preview
                .map(|preview| Fitted::load(context, name, &preview, request.display))
                .transpose()
                .map_err(Failure::Decode)?;
            Ok((
                Ready {
                    page: request.page,
                    fitted,
                    bytes,
                },
                page.total_pages,
                page.snapshot,
            ))
        });
        let view = self
            .views
            .get_mut(&request.tab)
            .expect("live HWP view remains after validation");
        match result {
            Ok((ready, pages, snapshot)) => {
                if view.total_pages.is_none() {
                    view.scroll_generation = request.token;
                }
                view.ready = Some(ready);
                view.total_pages = Some(pages);
                view.snapshot = snapshot;
                view.failed = None;
            }
            Err(_) if is_refresh => {
                if let Some(fitted) = old_ready.as_mut().and_then(|ready| ready.fitted.as_mut()) {
                    fitted.refuse(request.display);
                }
                view.ready = old_ready;
                view.snapshot = old_snapshot;
            }
            Err(error) => view.failed = Some(error),
        }
    }

    pub fn texture(&self, tab: &TabId) -> Option<&TextureHandle> {
        self.picture(tab).map(|picture| &picture.texture)
    }

    pub(crate) fn picture(&self, tab: &TabId) -> Option<&Picture> {
        self.views
            .get(tab)
            .and_then(|view| view.ready.as_ref())
            .and_then(|ready| ready.fitted.as_ref())
            .map(|fitted| &fitted.picture)
    }

    pub fn error(&self, tab: &TabId) -> Option<&Failure> {
        self.views.get(tab).and_then(|view| view.failed.as_ref())
    }
}
