//! What Peak looks like on Windows: the top bar, the steps of a stack, messages,
//! the loading screen, and the address field.

use super::page::flag;
use super::*;
use crate::look::{Look, Rgba, Shape, TabLook};
use crate::splash;
use crate::study;
use crate::theme::{self, Move};
use draw::Surface;
use windows::core::{BOOL, HSTRING};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};

const CAPTION_W: f64 = 46.0;

fn colorref(c: u32) -> COLORREF {
    COLORREF((c & 0xff) << 16 | (c & 0xff00) | (c >> 16) & 0xff)
}

/// Windows is set to dark.
fn system_dark() -> bool {
    let (mut v, mut size) = (1u32, 4u32);
    let key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, key, w!("AppsUseLightTheme"), RRF_RT_REG_DWORD, None, Some((&raw mut v).cast()), Some(&mut size)) };
    r.is_ok() && v == 0
}

/// Animations are switched off in Windows.
fn system_still() -> bool {
    let mut on = BOOL(1);
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&raw mut on).cast()), SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
    }
    !on.as_bool()
}

fn fill(dc: HDC, r: RECT, color: u32) {
    unsafe {
        let b = CreateSolidBrush(colorref(color));
        FillRect(dc, &r, b);
        let _ = DeleteObject(b.into());
    }
}

impl App {
    pub(super) fn scale(&self) -> f64 {
        #[cfg(feature = "drive")]
        if let Some(s) = std::env::var("PEAK_SCALE").ok().and_then(|s| s.parse().ok()) {
            return s;
        }
        f64::from(unsafe { GetDpiForWindow(self.window) }.max(96)) / 96.0
    }
    /// The inside of the window, in the units of the design.
    pub(super) fn size(&self) -> (f64, f64) {
        let mut r = RECT::default();
        unsafe {
            let _ = GetClientRect(self.window, &mut r);
        }
        (f64::from(r.right) / self.scale(), f64::from(r.bottom) / self.scale())
    }
    fn top(&self) -> f64 {
        if self.st(|s| s.full) { 0.0 } else { look::height(false) }
    }
    pub(super) fn is_dark(&self) -> bool {
        theme::now().is_dark(self.st(|s| s.settings.dark) || system_dark())
    }
    pub(super) fn use_theme(&self) -> Theme {
        let (day, night, still) = self.st(|s| (s.settings.theme, s.settings.theme_night, !s.settings.motion || s.saving));
        let t = theme::pick(day, night, hour());
        theme::set(t);
        theme::set_still(still || system_still());
        t
    }

    pub(super) fn make_look(&self) -> Look {
        let dark = self.is_dark();
        let width = self.size().0;
        let (back, forward) = self.active_web().map_or((false, false), |w| unsafe { (flag(|b| w.view.CanGoBack(b)), flag(|b| w.view.CanGoForward(b))) });
        let (editing, focused) = unsafe { (GetFocus() == self.edit, GetForegroundWindow() == self.window) };
        self.st(|s| {
            let waiting: Vec<u64> = s.tabs.iter().filter(|t| t.queued).map(|t| t.id).collect();
            let name = |t: &Tab| match core::site(&t.url) {
                _ if !t.title.is_empty() => t.title.clone(),
                _ if t.url == core::START => "New Tab".into(),
                Some(site) => site,
                None => "Loading".into(),
            };
            let tab = |t: &Tab| TabLook {
                id: t.id,
                title: name(t),
                site: core::site(&core::lasting(&t.url)),
                active: t.id == s.active,
                asleep: t.web.is_none() && !t.making,
                pinned: t.pinned,
                private: t.private,
                sound: t.audible(),
                muted: t.muted,
                queued: waiting.iter().position(|id| *id == t.id).map(|i| i + 1),
                kids: vec![],
            };
            let kids = |id| s.tabs.iter().filter(|k| k.parent == Some(id)).map(tab).collect();
            let tabs = s.tabs.iter().filter(|t| t.parent.is_none()).map(|t| TabLook { kids: kids(t.id), ..tab(t) }).collect();
            let now = s.tabs.iter().find(|t| t.id == s.active);
            let url = now.map_or("", |t| t.url.as_str());
            let lasting = core::lasting(url);
            let site = core::site(&lasting).filter(|_| core::is_web(&lasting));
            let speed = now.map_or(1.0, |t| t.speed);
            Look {
                width,
                dark,
                right: CAPTION_W * 3.0,
                focused,
                private: now.is_some_and(|t| t.private),
                open_stack: s.open_stack,
                tabs,
                hover: s.hover,
                pressed: s.pressed,
                can_back: back,
                can_forward: forward,
                loading: now.is_some_and(|t| t.loading),
                progress: 0.35_f64.max(s.cover_part),
                is_site: site.is_some(),
                insecure: url.starts_with("http://"),
                shield: s.settings.ads_blocked && !site.as_ref().is_some_and(|h| s.settings.ads_off.contains(h)),
                starred: s.bookmarks.iter().any(|b| b.url == lasting),
                dark_sites: s.settings.dark,
                speed: (speed != 1.0 || now.is_some_and(|t| t.playing)).then(|| format!("{speed}×")),
                memory: core::megabytes(s.memory),
                downloads: s.desk.arrow(),
                editing,
                answer: s.answer.clone(),
                player: if core::is_player(url) {
                    Some(true)
                } else if core::is_video(url) {
                    Some(false)
                } else {
                    youtube(url).then_some(s.settings.light_video)
                },
                ..Look::default()
            }
        })
    }

    fn theme_changed(&self) {
        let t = self.use_theme();
        let old = self.st(|s| s.shown.replace(t));
        let now = clock();
        if old != Some(t) {
            self.make_font();
            self.fun_changed();
            if let Some(old) = old {
                self.st(|s| s.before = old);
                self.motion.start(Move::Theme, now);
                self.theme_of_pages();
            }
        }
        let asked = self.st(|s| s.settings.dark) || system_dark();
        let part = self.motion.at(Move::Theme, now).clamp(0.0, 1.0);
        theme::set_change((part < 1.0).then_some((self.st(|s| s.before), asked, part)));
    }

    pub(super) fn make_font(&self) {
        let px = (f64::from(draw::font_size(13.0)) * self.scale()).round() as i32;
        unsafe {
            let font = CreateFontW(
                -px, 0, 0, 0, FW_NORMAL.0 as i32, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, &HSTRING::from(draw::family(false)),
            );
            SendMessageW(self.edit, WM_SETFONT, Some(WPARAM(font.0 as usize)), Some(LPARAM(1)));
            let old = self.font.replace(font);
            if !old.is_invalid() {
                let _ = DeleteObject(old.into());
            }
        }
    }

    /// Compares this frame with the last one, and starts what should move.
    fn animate(&self, look: &mut Look) {
        let now = clock();
        let m = &self.motion;
        let (last, toast, mut slide) = self.st(|s| (s.last.clone(), !s.message.is_empty(), s.slide));
        let new = Last { width: look.width, front: look::front(look), tabs: look.tabs.iter().map(|t| t.id).collect(), hover: look.hover, stairs: look.open_stack, toast };
        if let (Some(a), Some(b)) = (last.front, new.front) {
            if a.0 != b.0 && last.width == new.width {
                slide = a.1 + slide * (1.0 - m.at(Move::Front, now)) - b.1;
                m.start(Move::Front, now);
            }
        }
        if !last.tabs.is_empty() {
            for t in look.tabs.iter().filter(|t| !t.pinned && !last.tabs.contains(&t.id)) {
                m.start(Move::Tab(t.id), now);
            }
        }
        for (what, begins) in [
            (Move::Hover, new.hover.is_some() && new.hover != last.hover),
            (Move::Stairs, new.stairs.is_some() && new.stairs != last.stairs),
            (Move::Toast, toast && !last.toast),
        ] {
            if begins {
                m.start(what, now);
            }
        }
        look.slide = (slide * (1.0 - m.at(Move::Front, now))).round();
        look.hover_left = (1.0 - m.at(Move::Hover, now)).clamp(0.0, 1.0);
        look.stairs_left = (1.0 - m.at(Move::Stairs, now)).clamp(0.0, 1.0);
        look.growing = look.tabs.iter().map(|t| (t.id, m.at(Move::Tab(t.id), now))).filter(|g| g.1 < 1.0).collect();
        self.st(|s| (s.last, s.slide) = (new, slide));
    }

    fn load_icons(&self, look: &Look) {
        for site in look.tabs.iter().flat_map(|t| std::iter::once(t).chain(&t.kids)).filter_map(|t| t.site.as_ref()) {
            if !self.icons.borrow().contains_key(site) {
                let picture = self.icon_path(site).and_then(|p| std::fs::read(p).ok()).and_then(|b| self.painter.picture(&b));
                self.icons.borrow_mut().insert(site.clone(), picture);
            }
        }
    }

    pub(super) fn refresh(&self) {
        self.theme_changed();
        let mut look = self.make_look();
        self.animate(&mut look);
        self.load_icons(&look);
        let c = look::colors(look.dark, look.private);
        let mut scene = look::scene(&look);
        self.caption_buttons(&mut scene, &look);
        if self.ink.replace(c.text ^ c.pill.rotate_left(8)) != c.text ^ c.pill.rotate_left(8) || self.pill.get().is_invalid() {
            unsafe {
                let old = self.pill.replace(CreateSolidBrush(colorref(c.pill)));
                let _ = InvalidateRect(Some(self.edit), None, true);
                if !old.is_invalid() {
                    let _ = DeleteObject(old.into());
                }
            }
        }
        let scale = self.scale();
        let px = |v: f64| (v * scale).round() as i32;
        let (url, title, full) = self.st(|s| {
            let full = s.full;
            s.now().map_or((String::new(), String::new(), full), |t| (t.url.clone(), t.title.clone(), full))
        });
        let title = if title.is_empty() { "Peak".to_string() } else { title };
        unsafe {
            let a = &scene.address;
            let show = if full { SWP_HIDEWINDOW } else { SWP_SHOWWINDOW };
            let _ = SetWindowPos(self.edit, None, px(a.x), px(a.y), px(a.w).max(1), px(a.h + 2.0), SWP_NOZORDER | SWP_NOACTIVATE | show);
            let pretty = core::pretty(&url);
            if !look.editing && window_text(self.edit) != pretty {
                let _ = SetWindowTextW(self.edit, &HSTRING::from(pretty));
            }
            if window_text(self.window) != title {
                let _ = SetWindowTextW(self.window, &HSTRING::from(title));
            }
        }
        if self.top_scene.borrow().as_ref() != Some(&scene) {
            *self.top_scene.borrow_mut() = Some(scene);
            let r = RECT { left: 0, top: 0, right: px(look.width), bottom: px(look::height(false)) };
            unsafe {
                let _ = InvalidateRect(Some(self.window), Some(&r), false);
            }
        }
        self.show_stairs(&look);
        self.show_toast(look.dark);
        self.show_cover();
        unsafe {
            if self.motion.busy(clock()) {
                SetTimer(Some(self.window), FRAME, 15, None);
            } else {
                let _ = KillTimer(Some(self.window), FRAME);
            }
        }
    }

    /// Minimise, maximise and close, at the top right as everywhere on Windows.
    fn caption_buttons(&self, scene: &mut Scene, look: &Look) {
        let c = look::colors(look.dark, look.private);
        let (hover, big) = (self.st(|s| s.caption), unsafe { IsZoomed(self.window) }.as_bool());
        for i in 0..3 {
            let at = look::bx(look.width - CAPTION_W * (3 - i) as f64, 0.0, CAPTION_W, 32.0);
            let (cx, cy) = (at.x + at.w / 2.0, 16.0);
            let (on, close) = (hover == Some(i), i == 2);
            if on {
                scene.shapes.push(Shape::Fill { at, r: 0.0, color: if close { Rgba(0xc42b1c, 1.0) } else { c.press } });
            }
            let ink = Rgba(if on && close { 0xffffff } else { c.text }, if look.focused || on { 1.0 } else { 0.55 });
            let path = match i {
                0 => "M 3 8.5 L 13 8.5",
                1 if big => "M 3 5.5 L 10.5 5.5 L 10.5 13 L 3 13 Z M 5.5 5 L 5.5 3 L 13 3 L 13 10.5 L 11 10.5",
                1 => "M 3 3 L 13 3 L 13 13 L 3 13 Z",
                _ => "M 3 3 L 13 13 M 13 3 L 3 13",
            };
            scene.shapes.push(Shape::Icon { at: look::bx(cx - 8.0, cy - 8.0, 16.0, 16.0), path, solid: false, color: ink });
        }
    }

    fn show_stairs(&self, look: &Look) {
        let steps = look.open_stack.and_then(|id| look::stack(look, id));
        unsafe {
            let Some((at, scene)) = steps else {
                let _ = ShowWindow(self.stairs, SW_HIDE);
                *self.stairs_scene.borrow_mut() = None;
                return;
            };
            let scale = self.scale();
            let on = Surface::new((at.w * scale).ceil() as i32, (at.h * scale).ceil() as i32);
            self.painter.draw(&on, &scene, scale, &self.icons.borrow());
            let mut p = POINT { x: (at.x * scale) as i32, y: (at.y * scale) as i32 };
            let _ = ClientToScreen(self.window, &mut p);
            on.show_on(self.stairs, p.x, p.y, 1.0);
            let _ = ShowWindow(self.stairs, SW_SHOWNOACTIVATE);
            *self.stairs_scene.borrow_mut() = Some(scene);
        }
    }

    fn show_toast(&self, dark: bool) {
        let message = self.st(|s| s.message.clone());
        unsafe {
            if message.is_empty() || IsIconic(self.window).as_bool() {
                let _ = ShowWindow(self.toast, SW_HIDE);
                return;
            }
            let (w, h, scene) = look::toast(&message, dark);
            let scale = self.scale();
            let on = Surface::new((w * scale).ceil() as i32, (h * scale).ceil() as i32);
            self.painter.draw(&on, &scene, scale, &self.icons.borrow());
            let (width, height) = self.size();
            let part = self.motion.at(Move::Toast, clock());
            let mut p = POINT { x: ((width - w) / 2.0 * scale) as i32, y: ((height - h - 24.0 + (1.0 - part) * 18.0) * scale) as i32 };
            let _ = ClientToScreen(self.window, &mut p);
            on.show_on(self.toast, p.x, p.y, part.clamp(0.0, 1.0));
            let _ = ShowWindow(self.toast, SW_SHOWNOACTIVATE);
        }
    }

    pub(super) fn paint(&self, h: HWND) {
        let scale = self.scale();
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            let mut r = RECT::default();
            let _ = GetClientRect(h, &mut r);
            let tall = (self.top() * scale).round() as i32;
            if ps.rcPaint.top < tall {
                if let Some(s) = self.top_scene.borrow().as_ref() {
                    let on = Surface::new(r.right, tall);
                    self.painter.draw(&on, s, scale, &self.icons.borrow());
                    on.copy_to(dc, 0, 0);
                }
            }
            // Under the page, for the moment before there is one.
            fill(dc, RECT { top: tall, ..r }, look::colors(self.is_dark(), false).pill);
            let _ = EndPaint(h, &ps);
        }
    }

    pub(super) fn edit_colors(&self, dc: HDC) -> LRESULT {
        let c = look::colors(self.is_dark(), self.st(|s| s.now().is_some_and(|t| t.private)));
        unsafe {
            SetTextColor(dc, colorref(c.text));
            SetBkColor(dc, colorref(c.pill));
        }
        LRESULT(self.pill.get().0 as isize)
    }

    // ---------------------------------------------------------------- the loading screen

    fn covering(&self) -> Option<(u64, String, f64)> {
        self.st(|s| {
            let on = s.settings.splash;
            s.now().and_then(|t| Some((t.id, core::lasting(&t.url), t.cover.filter(|_| on)?)))
        })
    }

    fn show_cover(&self) {
        unsafe {
            let Some((id, _, _)) = self.covering() else {
                if self.st(|s| s.covered.take()).is_some() {
                    self.st(|s| s.cover_part = 0.0);
                    let _ = ShowWindow(self.cover, SW_HIDE);
                    let _ = KillTimer(Some(self.window), COVER);
                }
                return;
            };
            if self.st(|s| s.covered.replace(id)) != Some(id) {
                self.st(|s| s.cover_part = 0.0);
                SetTimer(Some(self.window), COVER, if theme::still() { 150 } else { 33 }, None);
                self.place_page();
                let _ = InvalidateRect(Some(self.cover), None, false);
            }
        }
    }

    pub(super) fn uncover(&self) {
        self.st(|s| {
            if let Some(t) = s.now() {
                t.cover = None;
            }
        });
        self.refresh_soon();
    }

    pub(super) fn cover_tick(&self) {
        let Some((_, url, start)) = self.covering() else { return self.refresh_soon() };
        let (ready, loading) = self.st(|s| s.now().map_or((true, false), |t| (t.ready, t.loading || t.making)));
        let age = clock() - start;
        let limit = match (splash::known(&url), loading) {
            (true, true) => 15.0,
            (false, true) => 10.0,
            _ => 9.0,
        };
        if ready && age > 0.35 || age > limit {
            return self.uncover();
        }
        // WebView2 doesn't say how far a page is, so the bar gets closer and waits.
        let goal = if ready { 1.0 } else if loading { 0.75 } else { 0.93 };
        self.st(|s| s.cover_part += (goal - s.cover_part).max(0.0) * 0.045);
        unsafe {
            let _ = InvalidateRect(Some(self.cover), None, false);
        }
    }

    pub(super) fn paint_cover(&self, h: HWND) {
        unsafe {
            let mut ps = PAINTSTRUCT::default();
            let dc = BeginPaint(h, &mut ps);
            if let Some((_, url, start)) = self.covering() {
                let scale = self.scale();
                let (w, full) = self.size();
                let (dark, private, part) = (self.is_dark(), self.st(|s| s.now().is_some_and(|t| t.private)), self.st(|s| s.cover_part));
                let (name, motif, hot) = splash::of(&url);
                let t = if theme::still() { 2.3 } else { clock() - start };
                let (at, mut scene) = splash::screen(&name, t > 5.0, w, full - self.top(), dark, private);
                for mut s in splash::draw(motif, hot, t, part, dark, private).shapes {
                    look::place(&mut s, at.x, at.y);
                    scene.shapes.push(s);
                }
                // Only the middle moves. The rest is one colour, and costs nothing.
                let mut r = RECT::default();
                let _ = GetClientRect(h, &mut r);
                let y0 = (((at.y - 8.0).max(0.0)) * scale) as i32;
                let y1 = (((at.y + at.h + 90.0) * scale) as i32).clamp(y0 + 1, r.bottom.max(y0 + 1));
                for s in &mut scene.shapes {
                    look::place(s, 0.0, -f64::from(y0) / scale);
                }
                let back = look::colors(dark, private).pill;
                fill(dc, RECT { bottom: y0, ..r }, back);
                fill(dc, RECT { top: y1, ..r }, back);
                let on = Surface::new(r.right, y1 - y0);
                self.painter.draw(&on, &scene, scale, &self.icons.borrow());
                on.copy_to(dc, 0, y0);
            }
            let _ = EndPaint(h, &ps);
        }
    }

    // ---------------------------------------------------------------- where things are

    pub(super) fn layout(&self) {
        self.place_page();
        self.refresh_soon();
    }

    pub(super) fn place_page(&self) {
        let mut r = RECT::default();
        unsafe {
            let _ = GetClientRect(self.window, &mut r);
            r.top = (self.top() * self.scale()).round() as i32;
            if r.bottom <= r.top {
                return; // minimised
            }
            if let Some(w) = self.active_web() {
                let _ = w.control.SetBounds(r);
                let _ = w.control.SetIsVisible(true);
            }
            if self.covering().is_some() {
                let _ = SetWindowPos(self.cover, Some(HWND_TOP), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOACTIVATE | SWP_SHOWWINDOW);
            }
        }
    }

    pub(super) fn focus_page(&self) {
        unsafe {
            if let Some(w) = self.active_web() {
                let _ = w.control.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
            } else if GetFocus() == self.edit {
                let _ = SetFocus(Some(self.window));
            }
        }
    }
    pub(super) fn focus_edit(&self) {
        unsafe {
            let _ = SetFocus(Some(self.edit));
        }
        self.select_all();
    }

    pub(super) fn full_screen(&self, on: bool) {
        if self.st(|s| std::mem::replace(&mut s.full, on)) == on {
            return;
        }
        unsafe {
            let (style, r) = if on {
                let mut r = RECT::default();
                let _ = GetWindowRect(self.window, &mut r);
                self.st(|s| s.before_full = r);
                let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
                let _ = GetMonitorInfoW(MonitorFromWindow(self.window, MONITOR_DEFAULTTONEAREST), &mut info);
                (WS_POPUP, info.rcMonitor)
            } else {
                (WS_OVERLAPPEDWINDOW, self.st(|s| s.before_full))
            };
            SetWindowLongW(self.window, GWL_STYLE, (style | WS_VISIBLE | WS_CLIPCHILDREN).0 as i32);
            let _ = SetWindowPos(self.window, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_FRAMECHANGED | SWP_NOZORDER);
        }
        self.layout();
    }

    // ---------------------------------------------------------------- the address field

    /// Changes the address without treating it as typing.
    fn write_address(&self, text: &str) {
        self.st(|s| s.typed_len = None);
        unsafe {
            let _ = SetWindowTextW(self.edit, &HSTRING::from(text));
        }
    }

    pub(super) fn edit_focused(&self, on: bool) {
        if on {
            let url = self.st(|s| s.now().map(|t| core::lasting(&t.url))).unwrap_or_default();
            let url = if core::is_web(&url) { url } else { String::new() };
            self.write_address(&url);
            self.select_all();
            self.st(|s| s.typed_len = Some(0));
        } else {
            self.st(|s| s.answer = None);
        }
        self.refresh_soon();
    }

    /// Something was typed in the address field.
    pub(super) fn typed(&self) {
        let Some(before) = self.st(|s| s.typed_len).filter(|_| unsafe { GetFocus() } == self.edit) else { return };
        let typed = window_text(self.edit);
        let n = typed.chars().count();
        let sum = study::is_formula(&typed).then(|| study::calculate(&typed).map(study::show_number)).flatten();
        let full = self.st(|s| {
            s.answer = sum.or_else(|| theme::run(&typed));
            // Nothing is completed while deleting, or the delete key wouldn't get anywhere.
            let guess = s.settings.guess;
            (n > before).then(|| s.habits.complete(&typed, local_time()).filter(|_| guess).or_else(|| core::complete(&typed, &s.bookmarks, &s.history))).flatten()
        });
        if let Some(full) = full.filter(|f| f.len() > typed.len()) {
            self.write_address(&full);
            unsafe { SendMessageW(self.edit, EM_SETSEL, Some(WPARAM(typed.encode_utf16().count())), Some(LPARAM(-1))) };
            let private = self.st(|s| s.now().is_none_or(|t| t.private));
            if !full.contains('/') && !private {
                let url = self.st(|s| s.habits.proper(&format!("https://{}", full.to_lowercase())));
                self.connect_early(&url, false);
            }
        }
        self.st(|s| s.typed_len = Some(n));
        self.refresh_soon();
    }

    pub(super) fn entered(&'static self) {
        let typed = window_text(self.edit);
        let typed = typed.trim();
        if typed.is_empty() {
            return;
        }
        let (url, id) = self.st(|s| (if typed.starts_with("peak://") { typed.to_string() } else { core::resolve(typed, s.settings.google) }, s.active));
        let url = self.st(|s| {
            let private = s.tab(id).is_none_or(|t| {
                t.trail = None;
                t.private
            });
            let url = s.habits.proper(&url);
            if !private {
                s.habits.typed(&url);
            }
            url
        });
        self.go(id, &url);
        self.focus_page();
    }

    // ---------------------------------------------------------------- the mouse

    pub(super) fn caption_at(&self, x: f64, y: f64) -> Option<usize> {
        let w = self.size().0;
        let from = w - CAPTION_W * 3.0;
        (y < 32.0 && x >= from && x < w).then(|| (((x - from) / CAPTION_W) as usize).min(2))
    }

    pub(super) fn spot(&self, x: f64, y: f64) -> Spot {
        self.top_scene.borrow().as_ref().map_or(Spot::Empty, |s| look::spot_at(s, x, y))
    }

    pub(super) fn mouse_moved(&self, x: f64, y: f64) {
        if let Some(id) = self.st(|s| s.dragging) {
            let to = look::tab_index_at(&self.make_look(), x);
            self.st(|s| {
                let fronts: Vec<bool> = s.tabs.iter().filter(|t| t.parent.is_none()).map(|t| t.pinned).collect();
                let pinned = s.tab(id).is_some_and(|t| t.pinned);
                if fronts.get(to) == Some(&pinned) {
                    s.move_front(id, to);
                }
            });
            self.refresh_soon();
            return;
        }
        if self.st(|s| s.caption.take()).is_some() {
            self.refresh_soon();
        }
        self.hover(false, Some(self.spot(x, y)));
    }

    pub(super) fn hover(&self, stairs: bool, spot: Option<Spot>) {
        let (changed, leave) = self.st(|s| {
            if s.dragging.is_some() {
                return (false, false);
            }
            let mut changed = std::mem::replace(&mut s.hover, spot) != spot;
            s.stack_keep = match spot {
                Some(_) if stairs => true,
                Some(Spot::Tab(id) | Spot::CloseTab(id)) => {
                    let stack = s.tabs.iter().any(|t| t.parent == Some(id));
                    if stack && s.open_stack != Some(id) {
                        s.open_stack = Some(id);
                        changed = true;
                    }
                    stack
                }
                _ => false,
            };
            (changed, !s.stack_keep && s.open_stack.is_some())
        });
        if leave {
            // A moment of grace, to cross from the tab to its steps.
            unsafe { SetTimer(Some(self.window), HIDE_STACK, 300, None) };
        }
        if changed {
            self.refresh_soon();
        }
    }
}
