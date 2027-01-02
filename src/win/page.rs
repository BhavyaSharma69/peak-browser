//! Web pages on Windows: making them, where they may go, what they may load,
//! and what their scripts report.

use super::*;
use crate::core::Facts;
use crate::study::{self, Article};
use crate::theme;
use webview2_com::*;
use windows::core::{BOOL, HSTRING, PWSTR};
use windows::Win32::System::Com::{IStream, STREAM_SEEK_SET};
use windows::Win32::UI::Shell::SHCreateMemStream;

/// Reads a text that WebView2 hands out.
pub(super) fn text(f: impl FnOnce(*mut PWSTR) -> windows::core::Result<()>) -> String {
    let mut p = PWSTR::null();
    match f(&mut p) {
        Ok(()) => take_pwstr(p),
        Err(_) => String::new(),
    }
}

pub(super) fn flag(f: impl FnOnce(*mut BOOL) -> windows::core::Result<()>) -> bool {
    let mut b = BOOL(0);
    f(&mut b).is_ok() && b.as_bool()
}

fn read_stream(s: &IStream) -> Vec<u8> {
    let mut out = vec![];
    let mut buf = [0u8; 8192];
    unsafe {
        let _ = s.Seek(0, STREAM_SEEK_SET, None);
        loop {
            let mut n = 0u32;
            if s.Read(buf.as_mut_ptr().cast(), buf.len() as u32, Some(&mut n)).is_err() || n == 0 || out.len() > 4_000_000 {
                return out;
            }
            out.extend_from_slice(&buf[..n as usize]);
        }
    }
}

/// Scripts answer with JSON. This is the text in it.
pub(super) fn from_json(s: &str) -> Option<String> {
    serde_json::from_str::<String>(s).ok()
}

/// The colour behind a page that has none of its own.
fn page_color(control: &ICoreWebView2Controller, c: u32) {
    if let Ok(c2) = control.cast::<ICoreWebView2Controller2>() {
        unsafe {
            let _ = c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: (c >> 16) as u8, G: (c >> 8) as u8, B: c as u8 });
        }
    }
}

/// Windows writes "peak://start/" for "peak://start".
fn own(url: String) -> String {
    if url.starts_with("peak://") { url.replacen("/?", "?", 1).trim_end_matches('/').to_string() } else { url }
}

/// Turns a function into an event handler that always goes on.
macro_rules! on {
    ($view:expr, $add:ident, $handler:ident, $f:expr) => {{
        let mut token = 0i64;
        let f = $f;
        $view.$add(
            &$handler::create(Box::new(move |a, b| {
                f(a, b);
                Ok(())
            })),
            &mut token,
        )?;
    }};
}

impl App {
    pub(super) fn make_environment(&'static self) {
        let options = CoreWebView2EnvironmentOptions::default();
        let scheme = CoreWebView2CustomSchemeRegistration::new("peak".into());
        unsafe {
            scheme.set_treat_as_secure(true);
            scheme.set_has_authority_component(true);
            options.set_scheme_registrations(vec![Some(scheme.into())]);
            // Videos may start by themselves. Peak decides which one is heard. Swipes on
            // the touchpad are Peak's own, see swipe.js, and would count twice.
            options.set_additional_browser_arguments("--autoplay-policy=no-user-gesture-required --disable-features=TouchpadOverscrollHistoryNavigation".into());
        }
        let options: ICoreWebView2EnvironmentOptions = options.into();
        let data = HSTRING::from(self.file("WebView2").as_os_str());
        let ready = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |r, env| {
            match env.filter(|_| r.is_ok()) {
                Some(env) => {
                    let _ = self.env.set(env);
                    self.later(|app| app.wake(app.st(|s| s.active)));
                }
                None => self.no_webview(),
            }
            Ok(())
        }));
        if unsafe { CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &data, &options, &ready) }.is_err() {
            self.no_webview();
        }
    }

    fn no_webview(&self) {
        let text = "Peak needs Microsoft's WebView2, which most PCs already have. Open the page to download it?\n\nChoose \"Evergreen Bootstrapper\" there, then start Peak again.";
        if self.ask("WebView2 is missing", text) {
            self.open_outside("https://developer.microsoft.com/microsoft-edge/webview2/");
        }
        std::process::exit(1);
    }

    pub(super) fn wake(&'static self, id: u64) {
        let Some(env) = self.env.get() else { return }; // it wakes when WebView2 is ready
        let private = self.st(|s| {
            let splash = s.settings.splash;
            let t = s.tab(id).filter(|t| t.web.is_none() && !t.making)?;
            (t.making, t.ready) = (true, false);
            t.on.clear();
            t.cover = (splash && core::is_web(&t.url)).then(clock);
            Some(t.private)
        });
        let Some(private) = private else { return };
        let failed = move |why: &str| {
            self.st(|s| {
                if let Some(t) = s.tab(id) {
                    (t.making, t.cover) = (false, None);
                }
            });
            self.say(why);
        };
        let made = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |r, control| {
            let Some(control) = control.filter(|_| r.is_ok()) else {
                failed("This tab couldn't be opened");
                return Ok(());
            };
            if self.st(|s| s.tab(id).is_none_or(|t| !t.making)) {
                return unsafe { control.Close() }; // closed while it was being made
            }
            self.set_up(id, control)
        }));
        unsafe {
            if !private {
                if env.CreateCoreWebView2Controller(self.window, &made).is_err() {
                    failed("This tab couldn't be opened");
                }
                return;
            }
            let special = env.cast::<ICoreWebView2Environment10>().and_then(|e| {
                let o = e.CreateCoreWebView2ControllerOptions()?;
                o.SetIsInPrivateModeEnabled(true)?;
                e.CreateCoreWebView2ControllerWithOptions(self.window, &o, &made)
            });
            // Never open a private tab as a normal one.
            if special.is_err() {
                failed("Private tabs need a newer WebView2");
            }
        }
    }

    fn set_up(&'static self, id: u64, control: ICoreWebView2Controller) -> windows::core::Result<()> {
        unsafe {
            let view = control.CoreWebView2()?;
            if let Ok(s) = view.Settings().and_then(|s| s.cast::<ICoreWebView2Settings4>()) {
                let _ = s.SetIsPasswordAutosaveEnabled(self.st(|s| s.settings.save_logins));
            }
            // What shows before there is a page, so that nothing flashes white.
            page_color(&control, look::colors(self.is_dark(), false).pill);
            view.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)?;
            on!(view, add_WebResourceRequested, WebResourceRequestedEventHandler, move |_, a: Option<ICoreWebView2WebResourceRequestedEventArgs>| {
                if let (Some(a), Some(env)) = (a, self.env.get()) {
                    let _ = self.requested(id, &a, env);
                }
            });
            on!(view, add_NavigationStarting, NavigationStartingEventHandler, move |_, a: Option<ICoreWebView2NavigationStartingEventArgs>| {
                let Some(a) = a else { return };
                let url = own(text(|p| a.Uri(p)));
                let by_hand = flag(|b| a.IsUserInitiated(b));
                let mut kind = COREWEBVIEW2_NAVIGATION_KIND_NEW_DOCUMENT;
                if let Ok(a3) = a.cast::<ICoreWebView2NavigationStartingEventArgs3>() {
                    let _ = a3.NavigationKind(&mut kind);
                }
                if !self.may_go(id, &url, by_hand, kind != COREWEBVIEW2_NAVIGATION_KIND_NEW_DOCUMENT) {
                    let _ = a.SetCancel(true);
                }
            });
            on!(view, add_ContentLoading, ContentLoadingEventHandler, move |view: Option<ICoreWebView2>, _| {
                let url = view.map(|v| text(|p| v.Source(p))).unwrap_or_default();
                let (dark, themed) = (self.st(|s| s.settings.dark), look::colors(self.is_dark(), false).pill);
                if let Some(w) = self.web(id) {
                    // Websites count on white, unless they are made dark.
                    page_color(&w.control, if core::is_web(&url) && !dark { 0xffffff } else { themed });
                }
                let full = self.st(|s| {
                    let Some(t) = s.tab(id) else { return false };
                    (t.dirty, t.heard, t.playing) = (false, false, false);
                    t.on = core::site(&url).unwrap_or("-".into());
                    t.full_video
                });
                self.sound_changed(false);
                self.eval(id, &format!("globalThis.peakBusy={};globalThis.peakFullYouTube={full}", self.busy_for(id)));
            });
            on!(view, add_SourceChanged, SourceChangedEventHandler, move |view: Option<ICoreWebView2>, _| self.pull(id, view.as_ref()));
            on!(view, add_DocumentTitleChanged, DocumentTitleChangedEventHandler, move |view: Option<ICoreWebView2>, _| self.pull(id, view.as_ref()));
            on!(view, add_HistoryChanged, HistoryChangedEventHandler, move |_, _| self.refresh_soon());
            on!(view, add_NavigationCompleted, NavigationCompletedEventHandler, move |view: Option<ICoreWebView2>, a: Option<ICoreWebView2NavigationCompletedEventArgs>| {
                let Some(a) = a else { return };
                let mut why = COREWEBVIEW2_WEB_ERROR_STATUS_UNKNOWN;
                let _ = a.WebErrorStatus(&mut why);
                self.finished(id, view.as_ref(), flag(|b| a.IsSuccess(b)), why);
            });
            on!(view, add_NewWindowRequested, NewWindowRequestedEventHandler, move |_, a: Option<ICoreWebView2NewWindowRequestedEventArgs>| {
                let Some(a) = a else { return };
                let url = text(|p| a.Uri(p));
                // Small windows, such as for signing in, need the page that opened them.
                let small = a.WindowFeatures().is_ok_and(|f| flag(|b| f.HasSize(b)));
                if small || !core::is_web(&url) {
                    return;
                }
                let _ = a.SetHandled(true);
                let menu = self.st(|s| s.behind.take().is_some_and(|t| t.elapsed().as_secs() < 6));
                let behind = menu || held(VK_CONTROL) && !held(VK_SHIFT);
                let url = core::clean_link(&url).unwrap_or(url);
                self.later(move |app| app.new_window(id, &url, behind));
            });
            on!(view, add_WebMessageReceived, WebMessageReceivedEventHandler, move |_, a: Option<ICoreWebView2WebMessageReceivedEventArgs>| {
                if let Some(a) = a {
                    self.page_says(id, &text(|p| a.TryGetWebMessageAsString(p)));
                }
            });
            on!(view, add_ProcessFailed, ProcessFailedEventHandler, move |_, a: Option<ICoreWebView2ProcessFailedEventArgs>| {
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND_UNKNOWN_PROCESS_EXITED;
                if let Some(a) = a {
                    let _ = a.ProcessFailedKind(&mut kind);
                }
                // Helpers start again by themselves. A page that crashed sleeps, or loads again.
                if [COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED].contains(&kind) {
                    self.later(move |app| {
                        app.sleep_tab(id);
                        app.say("A page stopped working");
                    });
                }
            });
            on!(view, add_WindowCloseRequested, WindowCloseRequestedEventHandler, move |_, _| self.later(move |app| app.close(id)));
            on!(view, add_ContainsFullScreenElementChanged, ContainsFullScreenElementChangedEventHandler, move |view: Option<ICoreWebView2>, _| {
                let on = view.is_some_and(|v| flag(|b| v.ContainsFullScreenElement(b)));
                self.later(move |app| app.full_screen(on));
            });
            if let Ok(v4) = view.cast::<ICoreWebView2_4>() {
                on!(v4, add_DownloadStarting, DownloadStartingEventHandler, move |_, a: Option<ICoreWebView2DownloadStartingEventArgs>| {
                    let Some(a) = a else { return };
                    let Ok(op) = a.DownloadOperation() else { return };
                    let _ = a.SetHandled(true); // Peak has a list of its own
                    let (path, url) = (PathBuf::from(text(|p| a.ResultFilePath(p))), text(|p| op.Uri(p)));
                    let mut total = 0i64;
                    let _ = op.TotalBytesToReceive(&mut total);
                    let down = self.st(|s| {
                        let private = s.tab(id).is_some_and(|t| t.private);
                        s.desk.add_down(&path, &url, total.max(0) as u64, private)
                    });
                    self.downs.borrow_mut().push((down, id, op));
                    self.say(&format!("Downloading {}", path.file_name().unwrap_or_default().to_string_lossy()));
                });
            }
            if let Ok(v8) = view.cast::<ICoreWebView2_8>() {
                on!(v8, add_IsDocumentPlayingAudioChanged, IsDocumentPlayingAudioChangedEventHandler, move |view: Option<ICoreWebView2>, _| {
                    let on = view.and_then(|v| v.cast::<ICoreWebView2_8>().ok()).is_some_and(|v| flag(|b| v.IsDocumentPlayingAudio(b)));
                    self.st(|s| {
                        if let Some(t) = s.tab(id) {
                            t.sounds = on;
                        }
                    });
                    self.refresh_soon();
                });
                let _ = v8.SetIsMuted(self.st(|s| s.tab(id).is_some_and(|t| t.muted)));
            }
            if let Ok(v11) = view.cast::<ICoreWebView2_11>() {
                on!(v11, add_ContextMenuRequested, ContextMenuRequestedEventHandler, move |_, _| self.st(|s| s.behind = Some(Instant::now())));
            }
            if let Ok(v15) = view.cast::<ICoreWebView2_15>() {
                on!(v15, add_FaviconChanged, FaviconChangedEventHandler, move |view: Option<ICoreWebView2>, _| {
                    if let Some(v) = view.and_then(|v| v.cast::<ICoreWebView2_15>().ok()) {
                        self.fetch_icon(id, &v);
                    }
                });
            }
            on!(control, add_AcceleratorKeyPressed, AcceleratorKeyPressedEventHandler, move |_, a: Option<ICoreWebView2AcceleratorKeyPressedEventArgs>| {
                let Some(a) = a else { return };
                let (mut kind, mut key) = (COREWEBVIEW2_KEY_EVENT_KIND_KEY_UP, 0);
                let _ = a.KeyEventKind(&mut kind);
                let _ = a.VirtualKey(&mut key);
                let down = kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN || kind == COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN;
                if down && self.key(key) {
                    let _ = a.SetHandled(true);
                }
            });
            let web = Rc::new(Web { control, view, script: RefCell::default() });
            let url = self.st(|s| {
                let t = s.tab(id)?;
                (t.web, t.making) = (Some(web.clone()), false);
                Some(t.url.clone())
            });
            self.color_scheme(&web);
            self.add_scripts(&web);
            let active = self.st(|s| s.active) == id;
            if active {
                self.place_page();
            } else {
                let _ = web.control.SetIsVisible(false);
            }
            self.load(&web, &url.unwrap_or_default());
            if active && GetFocus() != self.edit {
                self.focus_page();
            }
        }
        self.refresh_soon();
        Ok(())
    }

    fn color_scheme(&self, web: &Web) {
        let scheme = if self.st(|s| s.settings.dark) { COREWEBVIEW2_PREFERRED_COLOR_SCHEME_DARK } else { COREWEBVIEW2_PREFERRED_COLOR_SCHEME_AUTO };
        unsafe {
            if let Ok(p) = web.view.cast::<ICoreWebView2_13>().and_then(|v| v.Profile()) {
                let _ = p.SetPreferredColorScheme(scheme);
            }
        }
    }

    fn load(&self, web: &Web, url: &str) {
        unsafe {
            if web.view.Navigate(&HSTRING::from(url)).is_err() {
                self.say("That address isn't valid");
            }
        }
    }

    pub(super) fn go(&'static self, id: u64, url: &str) {
        let web = self.st(|s| {
            let t = s.tab(id)?;
            (t.url, t.error) = (url.into(), false);
            Some(t.web.clone())
        });
        match web {
            Some(Some(w)) => self.load(&w, url),
            Some(None) => self.wake(id),
            None => {}
        }
        self.refresh_soon();
    }

    /// Runs a script in a page.
    pub(super) fn eval(&self, id: u64, js: &str) {
        self.ask_page(id, js, |_, _| {});
    }
    /// Runs a script in a page and hands over what it returns, as JSON.
    pub(super) fn ask_page(&self, id: u64, js: &str, then: impl FnOnce(&'static App, String) + 'static) {
        let (Some(w), Some(app)) = (self.web(id), APP.with(Cell::get)) else { return };
        let done = ExecuteScriptCompletedHandler::create(Box::new(move |_, r| {
            then(app, r);
            Ok(())
        }));
        unsafe {
            let _ = w.view.ExecuteScript(&HSTRING::from(js), &done);
        }
    }

    /// Decides about a page that a tab is going to. False stops it.
    fn may_go(&'static self, id: u64, url: &str, by_hand: bool, again: bool) -> bool {
        let Some((here, asked, full)) = self.st(|s| s.tab(id).map(|t| (t.url.clone(), t.url == url, t.full_video))) else { return true };
        let source = self.web(id).map(|w| text(|p| unsafe { w.view.Source(p) })).unwrap_or_default();
        if let Some(rest) = url.strip_prefix("peak://") {
            if let Some(name) = rest.strip_prefix("set/") {
                // Only a click on one of Peak's own pages counts.
                if by_hand && core::may_set(source.split(['?', '#']).next().unwrap_or(""), name) {
                    let name = name.to_string();
                    self.later(move |app| app.setting(id, &name));
                }
                return false;
            }
            // Peak's own pages show your history, so websites may not open them.
            return asked || again || !core::is_web(&source);
        }
        if !core::is_web(url) {
            return true; // blob: and data:, or an app, which WebView2 asks about
        }
        let host = core::site(url).unwrap_or_default();
        let (clean, light, stack, splash) = self.st(|s| (s.settings.clean_links, s.settings.light_video, s.settings.stack, s.settings.splash));
        // One that only leads on does so in its own tab.
        let leading = core::leads_away(&here) || core::leads_away(&source);
        if by_hand && stack && !asked && !again && !leading && core::light_video(url).is_none() {
            // A link to another website opens under this tab.
            if core::site(&source).is_some_and(|now| !core::same_site(&now, &host) || core::leads_away(url)) {
                let url = core::clean_link(url).unwrap_or(url.to_string());
                self.later(move |app| app.open_under(id, &url, false));
                return false;
            }
        }
        if let Some(better) = core::clean_link(url).filter(|_| clean && !again) {
            // Once per link, so a site that adds it back can't cause a loop.
            if self.st(|s| s.tab(id).is_some_and(|t| std::mem::replace(&mut t.cleaned, better.clone()) != better)) {
                self.later(move |app| app.go(id, &better));
                return false;
            }
        }
        if let Some(player) = core::light_video(url).filter(|_| light && !again) {
            if full || core::is_player(&here) && !asked {
                self.st(|s| s.tab(id).map(|t| t.full_video = true));
            } else {
                let on_youtube = youtube(&source) && !core::is_player(&source);
                self.later(move |app| {
                    if asked || !on_youtube {
                        app.go(id, &player);
                    } else {
                        app.open_under(id, &player, false);
                        app.sleep_tab(id); // the heavy page waits without memory
                    }
                });
                return false;
            }
        }
        self.st(|s| {
            if let Some(t) = s.tab(id) {
                (t.loading, t.again) = (true, again);
                if splash && (t.on.is_empty() || !again && !core::same_site(&t.on, &host)) {
                    t.cover = t.cover.or(Some(clock()));
                    t.ready = false;
                }
            }
        });
        self.refresh_soon();
        true
    }

    fn new_window(&'static self, id: u64, url: &str, behind: bool) {
        // The YouTube icon in the small player leads to the same video on YouTube.
        let video = study::video_id(url);
        if video.is_some() && self.st(|s| s.tab(id).is_some_and(|t| core::is_player(&t.url) && study::video_id(&t.url) == video)) {
            self.switch_player();
        } else {
            self.open_under(id, url, behind);
        }
    }

    /// Takes over the address and title that a page has now.
    fn pull(&self, id: u64, view: Option<&ICoreWebView2>) {
        let Some(v) = view else { return };
        let (url, title) = unsafe { (own(text(|p| v.Source(p))), text(|p| v.DocumentTitle(p))) };
        self.st(|s| {
            let Some(t) = s.tabs.iter_mut().find(|t| t.id == id) else { return };
            if t.error || !url.starts_with("http") && !url.starts_with("peak:") {
                return;
            }
            if t.url != url {
                t.title.clear();
            }
            t.url = url.clone();
            // Until a page has a title, WebView2 uses its address.
            if !title.is_empty() && !url.contains(title.trim_end_matches('/')) {
                t.title = title;
            }
            if !t.loading && !t.private && core::is_web(&url) && !core::leads_away(&url) {
                core::add_history(&mut s.history, &core::lasting(&url), &t.title);
                s.history_changed = true;
                if id == s.active && s.settings.guess {
                    s.habits.visit(&url, &t.title, local_time());
                }
            }
        });
        self.refresh_soon();
    }

    fn finished(&self, id: u64, view: Option<&ICoreWebView2>, good: bool, why: COREWEBVIEW2_WEB_ERROR_STATUS) {
        let was_error = self.st(|s| {
            let Some(t) = s.tab(id) else { return false };
            t.loading = false;
            if !good {
                t.cover = None;
            }
            t.error
        });
        #[cfg(feature = "drive")]
        drive::note(&format!("  page {id} finished at {:.3} s", clock()));
        if good && !was_error {
            self.pull(id, view);
        }
        let message = match why {
            _ if good => "",
            COREWEBVIEW2_WEB_ERROR_STATUS_HOST_NAME_NOT_RESOLVED => "There is no website with that address, or you are offline.",
            COREWEBVIEW2_WEB_ERROR_STATUS_DISCONNECTED => "You are offline.",
            COREWEBVIEW2_WEB_ERROR_STATUS_TIMEOUT => "The website took too long to answer.",
            COREWEBVIEW2_WEB_ERROR_STATUS_CANNOT_CONNECT | COREWEBVIEW2_WEB_ERROR_STATUS_CONNECTION_RESET | COREWEBVIEW2_WEB_ERROR_STATUS_SERVER_UNREACHABLE => "The website didn't answer.",
            // A stopped page stays as it is, and problems with certificates have a page of their own.
            _ => "",
        };
        if let Some(v) = view.filter(|_| !message.is_empty()) {
            let url = unsafe { text(|p| v.Source(p)) };
            let url = self.st(|s| {
                let Some(t) = s.tab(id) else { return String::new() };
                if core::is_web(&url) {
                    t.url = url;
                }
                (t.error, t.title) = (true, "Page didn't open".into());
                t.url.clone()
            });
            self.use_theme();
            let html = core::error_page(&url, message, self.is_dark());
            unsafe {
                let _ = v.NavigateToString(&HSTRING::from(html));
            }
        }
        self.refresh_soon();
    }

    /// Peak's own pages, and everything that a page wants to load.
    fn requested(&self, id: u64, a: &ICoreWebView2WebResourceRequestedEventArgs, env: &ICoreWebView2Environment) -> windows::core::Result<()> {
        unsafe {
            let request = a.Request()?;
            let url = text(|p| request.Uri(p));
            let answer = |bytes: &[u8], code: i32, why: PCWSTR, kind: &str| {
                let body = SHCreateMemStream(Some(bytes));
                let r = env.CreateWebResourceResponse(body.as_ref(), code, why, &HSTRING::from(format!("Content-Type: {kind}\r\nCache-Control: no-store")))?;
                a.SetResponse(&r)
            };
            if let Some(rest) = url.strip_prefix("peak://") {
                let path = rest.split(['?', '#']).next().unwrap_or("").trim_end_matches('/');
                if let Some(site) = path.strip_prefix("icon/") {
                    let bytes = self.icon_path(site).and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
                    return match core::picture_type(&bytes) {
                        Some(kind) => answer(&bytes, 200, w!("OK"), kind),
                        // A plain tile, where a missing picture would look broken.
                        None => answer(br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16"><rect width="16" height="16" rx="4" fill="#8794a8"/><circle cx="8" cy="8" r="3" fill="#fff"/></svg>"##, 200, w!("OK"), "image/svg+xml"),
                    };
                }
                let query = url.split_once("?q=").map_or(String::new(), |(_, q)| core::decode(q.split('&').next().unwrap_or("")));
                let html = self.own_page(&format!("peak://{path}"), query, self.st(|s| s.tab(id).is_none_or(|t| t.private)));
                return answer(html.as_bytes(), 200, w!("OK"), "text/html; charset=utf-8");
            }
            let mut kind = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
            a.ResourceContext(&mut kind)?;
            if kind == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT && core::is_player(&url) {
                // YouTube's player refuses to run unless the app says who it is.
                request.Headers()?.SetHeader(w!("Referer"), w!("https://in.peak.browser/"))?;
            }
            let (page, ads, lite) = self.st(|s| {
                let page = s.tab(id).map(|t| t.url.clone()).unwrap_or_default();
                let ads = s.settings.ads_blocked && !core::site(&page).is_some_and(|h| s.settings.ads_off.contains(&h));
                (page, ads, s.settings.lite)
            });
            let heavy = kind == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE || kind == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT;
            if lite && heavy || ads && self.refuse.borrow().refuses(&url, &page) {
                return answer(b"", 403, w!("Blocked"), "text/plain");
            }
            Ok(())
        }
    }

    fn own_page(&self, url: &str, query: String, private: bool) -> String {
        self.use_theme();
        let dark = self.is_dark();
        let articles = if url.starts_with(core::READING) { self.articles() } else { vec![] };
        let hits = if url == core::HISTORY && query.trim().len() > 1 {
            study::search_read(&std::fs::read_to_string(self.file("read.jsonl")).unwrap_or_default(), &query, 20)
        } else {
            vec![]
        };
        let jokes = std::fs::read_to_string(self.file("jokes.txt")).unwrap_or_default();
        if url == core::START && !private {
            let sure = self.st(|s| s.habits.sure_of(local_time()).filter(|_| s.settings.guess));
            if let Some(g) = sure {
                self.connect_early(&g.url, false);
            }
        }
        let html = self.st(|s| {
            let (start, local) = (url == core::START && s.settings.guess && !private, local_time());
            let facts = Facts {
                next: if start { s.habits.guesses(local, 3) } else { vec![] },
                score: s.habits.score(),
                desk: (!private || url != core::START).then_some(&s.desk),
                dark,
                hour: hour(),
                name: s.settings.name.clone().unwrap_or_default(),
                memory: s.memory,
                asleep: s.tabs.iter().filter(|t| t.web.is_none()).count(),
                tabs: s.tabs.len(),
                battery: s.battery,
                local: local_time(),
                jokes,
                bookmarks: &s.bookmarks,
                history: &s.history,
                notes: &s.notes,
                articles,
                logins: vec![],
                query,
                hits,
            };
            core::page(url, &s.settings, &facts)
        });
        html.unwrap_or_else(|| core::error_page("", "There is no built-in page with that name.", dark))
    }

    // ---------------------------------------------------------------- page scripts

    /// The scripts for every page. On the Mac they run apart from it. Here they
    /// share its world, so nothing that a page could misuse is given to them.
    fn scripts(&self) -> Vec<String> {
        let (s, sounding) = self.st(|s| (s.settings.clone(), s.sounding));
        let mut js = String::from("(()=>{if(window.top!==window.self||!window.chrome?.webview)return;const out=window.chrome.webview;const webkit={messageHandlers:{peak:{postMessage:m=>out.postMessage(m)}}};\n");
        let mut add = |code: &str| {
            js.push_str(&core::slim(code));
            js.push_str(";\n");
        };
        add(&format!("globalThis.peakBusy={sounding};globalThis.peakZapped={};", core::json(&s.zapped)));
        add(&format!("globalThis.peakDarkCfg={{on:{},skip:{},kind:{}}};", s.dark, core::json(&s.dark_off), core::json(&s.dark_kind)));
        for (on, code) in [
            (true, include_str!("../../assets/inject.js")),
            (true, include_str!("../../assets/dark.js")),
            (true, include_str!("../../assets/zap.js")),
            (true, include_str!("../../assets/loading.js")),
            (s.early > 0, include_str!("../../assets/near.js")),
            (true, include_str!("../../assets/notes.js")),
            (s.swipes, include_str!("../../assets/swipe.js")),
            (s.sponsors, include_str!("../../assets/sponsor.js")),
            (s.page_memory, include_str!("../../assets/remember.js")),
            (s.light_video, include_str!("../../assets/youtube-light.js")),
        ] {
            if on {
                add(code);
            }
        }
        if s.ads_blocked {
            let css = core::json(&core::AD_CSS);
            add(&format!("if(!{}.includes(location.hostname.replace(/^www\\./,''))){{const c=document.createElement('style');c.textContent={css};(document.head||document.documentElement)?.append(c)}}", core::json(&s.ads_off)));
        }
        add("addEventListener('auxclick',e=>{if(e.button===1)webkit.messageHandlers.peak.postMessage('behind')},true)");
        js.push_str("})();");
        let mut out = vec![js];
        out.extend(self.st(|s| s.desk.fun(&s.settings, local_time())).iter().map(|f| format!("(()=>{{if(window.top!==window.self||!window.chrome?.webview)return;const out=window.chrome.webview;const webkit={{messageHandlers:{{peak:{{postMessage:m=>out.postMessage(m)}}}}}};\n{}}})();", core::slim(f))));
        if s.refuse_cookies {
            out.push(core::slim(include_str!("../../assets/cookies.js")));
        }
        if s.ads_blocked && !s.ads_off.contains("youtube.com") {
            out.push(core::slim(include_str!("../../assets/youtube.js")));
        }
        out
    }

    fn add_scripts(&self, web: &Rc<Web>) {
        for old in web.script.take() {
            unsafe {
                let _ = web.view.RemoveScriptToExecuteOnDocumentCreated(&HSTRING::from(old));
            }
        }
        for js in self.scripts() {
            let w = Rc::downgrade(web);
            let done = AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |_, name| {
                if let Some(w) = w.upgrade() {
                    w.script.borrow_mut().push(name);
                }
                Ok(())
            }));
            unsafe {
                let _ = web.view.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(js), &done);
            }
        }
    }

    pub(super) fn scripts_changed(&self) {
        let webs: Vec<_> = self.st(|s| s.tabs.iter().filter_map(|t| t.web.clone()).collect());
        for w in webs {
            self.add_scripts(&w);
            self.color_scheme(&w);
        }
    }

    /// Something a page script reports. Pages could fake these, so nothing here
    /// does more than change how that page is treated.
    fn page_says(&'static self, id: u64, body: &str) {
        let (kind, rest) = body.split_once('|').unwrap_or((body, ""));
        let Some((url, title, private)) = self.st(|s| s.tab(id).map(|t| (t.url.clone(), t.title.clone(), t.private))) else { return };
        let active = self.st(|s| s.active == id);
        let key = study::note_key(&url);
        match kind {
            "behind" => self.st(|s| s.behind = Some(Instant::now())),
            "dirty" => self.st(|s| {
                if let Some(t) = s.tab(id) {
                    t.dirty = rest == "1";
                }
            }),
            "keys" if active && self.st(|s| s.settings.keys) => match rest {
                "new" => self.later(|a| a.act("New tab")),
                "close" => self.later(|a| a.close(a.st(|s| s.active))),
                "left" => self.later(|a| a.step(-1)),
                "right" => self.later(|a| a.step(1)),
                "find" => self.find(id),
                _ => {
                    if let Some(url) = rest.strip_prefix("behind|").filter(|u| core::is_web(u)) {
                        let url = url.to_string();
                        self.later(move |a| a.open_under(id, &url, true));
                    }
                }
            },
            "near" if !private => self.connect_early(rest, true),
            "ready" => self.st(|s| {
                let here = core::site(&url).unwrap_or_default();
                if let Some(t) = s.tab(id).filter(|t| t.on == here) {
                    t.ready = true;
                    t.cover = t.cover.filter(|_| active);
                }
            }),
            "trail" | "swipe?" | "swipe" if active => self.swipe(id, url, kind, rest),
            "held" if active && core::is_video(&url) && self.st(|s| s.settings.swipes) => {
                self.eval(id, "globalThis.peakWaiting=true");
                self.say("Space plays this one instead");
            }
            "held" if active => self.say("Another tab is playing. Press play to hear both"),
            "ended" => self.st(|s| {
                // Wait a little before the next one: a playlist goes on by itself.
                s.ended = Some((id, s.ticks + 3));
                if let Some(t) = s.tab(id) {
                    t.watched = Some(core::now());
                }
            }),
            "media" => self.media(id, rest),
            "dark" => {
                let Some((_, k @ ("own" | "theme" | "filter"))) = rest.split_once('|') else { return };
                let Some(site) = core::site(&url).filter(|_| !private) else { return };
                let changed = self.st(|s| {
                    let map = &mut s.settings.dark_kind;
                    if map.len() > 500 {
                        map.clear();
                    }
                    map.insert(site, k.to_string()).as_deref() != Some(k)
                });
                if changed {
                    self.change(|_| ());
                }
            }
            "zap" => {
                let (Some((_, selector)), Some(site)) = (rest.split_once('|'), core::site(&url)) else { return };
                self.change(|s| {
                    let list = s.zapped.entry(site).or_default();
                    if list.len() < 100 && selector.len() < 500 && !list.iter().any(|x| x == selector) {
                        list.push(selector.to_string());
                    }
                });
                self.scripts_changed();
                self.say("Hidden on this site");
            }
            "marks?" => {
                let list: Vec<Note> = self.st(|s| s.notes.iter().filter(|n| n.url == key).cloned().collect());
                if !list.is_empty() {
                    self.eval(id, &format!("globalThis.peakMarks&&peakMarks({})", core::json(&list)));
                }
            }
            "mark" => {
                let Ok(n) = serde_json::from_str::<Note>(rest) else { return };
                if private {
                    self.say("Private tab: this highlight won't be kept");
                    return;
                }
                self.st(|s| {
                    s.notes.retain(|o| o.id != n.id || o.url != key);
                    if s.notes.len() < 20_000 {
                        s.notes.push(Note { url: key, title, time: core::now(), ..n });
                    }
                });
                self.save_notes();
            }
            "markset" | "markdel" => {
                let (n, text) = rest.split_once('|').unwrap_or((rest, ""));
                let n: u64 = n.parse().unwrap_or(0);
                self.st(|s| {
                    if kind == "markdel" {
                        s.notes.retain(|o| o.id != n || o.url != key);
                    } else if let Some(o) = s.notes.iter_mut().find(|o| o.id == n && o.url == key) {
                        o.note = text.to_string();
                    }
                });
                self.save_notes();
            }
            "read" if !private && core::is_web(&url) && !study::too_private(&url) && self.st(|s| s.settings.page_memory) => {
                use std::io::Write;
                let text: String = rest.chars().take(8000).collect();
                let line = core::json(&study::Read { url: key, title, time: core::now(), text }) + "\n";
                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(self.file("read.jsonl")) {
                    let _ = f.write_all(line.as_bytes());
                }
            }
            "sponsors?" if !private && self.st(|s| s.settings.sponsors) => {
                let Some(video) = study::video_id(&format!("https://youtu.be/{rest}")) else { return };
                std::thread::spawn(move || {
                    let ask = format!("https://sponsor.ajay.app/api/skipSegments/{}?category=sponsor&category=selfpromo", study::sponsor_prefix(&video));
                    let got = curl(&["--max-filesize", "4000000", "--url", &ask]);
                    let parts = got.map(|b| study::sponsor_parts(&String::from_utf8_lossy(&b), &video)).unwrap_or_default();
                    if !parts.is_empty() {
                        done(Done::Sponsors(id, video, parts));
                    }
                });
            }
            "skipped" if active => self.say(&format!("Skipped {} seconds of sponsor", rest.parse::<u32>().unwrap_or(0))),
            _ => {}
        }
    }

    /// What swipe.js reports: clicks in a list, and swipes. On a YouTube stack they
    /// move through the videos.
    fn swipe(&'static self, id: u64, url: String, kind: &str, rest: &str) {
        if kind == "trail" {
            let clicked = core::Trail::parse(rest).map(|trail| core::Clicked { when: Instant::now(), tab: id, page: url, trail });
            self.st(|s| s.clicked = clicked);
            return;
        }
        let parent = self.st(|s| {
            let t = s.tab(id)?;
            let p = t.opener.or(t.parent)?;
            s.tab(p).map(|t| t.id)
        });
        let stack = self.st(|s| {
            let first = s.tab(id)?.stack();
            s.tab(first).filter(|t| youtube(&t.url))?;
            Some(s.tabs.iter().filter(|t| t.stack() == first).map(|t| (t.id, t.audible())).collect::<Vec<_>>())
        });
        let stack = stack.filter(|l| l.len() > 1 && (l[0].0 == id || core::is_video(&url)));
        let (back, forward) = self.web(id).map_or((false, false), |w| unsafe { (flag(|b| w.view.CanGoBack(b)), flag(|b| w.view.CanGoForward(b))) });
        if kind == "swipe?" {
            let ahead = if self.st(|s| core::coasting(&s.swiped)) {
                core::Ahead::default()
            } else if let Some(l) = &stack {
                let home = l[0].0 == id;
                core::Ahead {
                    up: if home { back.then(|| "Back".into()) } else { Some("YouTube home".into()) },
                    next: core::swipe_to(l, id, true).map(|_| if home { "To the video" } else { "Next video" }.into()),
                    close: !home,
                    ..Default::default()
                }
            } else {
                self.st(|s| {
                    let moved = s.clicked.as_ref().is_some_and(|c| c.tab == id && c.page != url);
                    let trail = if moved { s.clicked.take().map(|c| c.trail) } else { None };
                    let Some(t) = s.tab(id) else { return Default::default() };
                    t.trail = trail.or(t.trail.take());
                    core::swipe_ahead(&core::Around { trail: t.trail.as_ref(), url: &url, list: rest == "1", back, forward, parent: parent.is_some(), system: false })
                })
            };
            self.eval(id, &format!("globalThis.peakSwipe&&peakSwipe({})", core::json(&ahead)));
            return;
        }
        self.st(|s| s.swiped = Some(Instant::now()));
        if rest == "play" {
            let others: Vec<u64> = self.st(|s| {
                let loud = s.tabs.iter_mut().filter(|t| t.id != id && t.heard);
                loud.map(|t| {
                    t.heard = false;
                    t.id
                }).collect()
            });
            for o in others {
                self.eval(o, "globalThis.peakHold&&peakHold()");
            }
            self.sound_changed(false);
            self.eval(id, "globalThis.peakBusy=false;document.querySelector('video')?.play()");
            return;
        }
        if rest == "close" {
            // Away first, so that closing doesn't wake the next one on the way.
            let to = stack.as_ref().map(|l| l[0].0).filter(|h| *h != id).or(parent);
            return self.later(move |a| {
                if let Some(to) = to {
                    a.select(to);
                }
                a.close(id);
            });
        }
        if let Some(to) = stack.as_ref().and_then(|l| core::swipe_to(l, id, rest == "next")) {
            return self.later(move |a| a.select(to));
        }
        match rest {
            "next" if forward => self.back(false),
            "next" => {
                let Some((to, line)) = self.st(|s| s.tab(id)?.trail.as_mut()?.step()) else { return };
                let light = self.st(|s| s.settings.light_video);
                match core::light_video(&to).filter(|_| light) {
                    Some(player) => self.later(move |a| a.go(id, &player)),
                    None => {
                        // In place of this item, so that going back leads to the list.
                        self.st(|s| s.tab(id).map(|t| t.url = to.clone()));
                        self.eval(id, &format!("location.replace({})", core::json(&to)));
                    }
                }
                self.say(&line);
            }
            "back" if back => self.back(true),
            "back" => {
                if let Some(p) = parent {
                    self.later(move |a| a.select(p));
                }
            }
            _ => {}
        }
    }

    pub(super) fn save_notes(&self) {
        let list = self.st(|s| s.notes.clone());
        core::save(&self.file("notes.json"), &list);
    }

    // ---------------------------------------------------------------- sound and video

    fn media(&self, id: u64, rest: &str) {
        let parts: Vec<&str> = rest.split('|').collect();
        let [_, playing, loud, allowed] = parts[..] else { return };
        let (new, speed) = self.st(|s| {
            let Some(t) = s.tab(id) else { return (false, 1.0) };
            let new = loud == "1" && !t.muted && !t.heard;
            (t.heard, t.playing) = (loud == "1", playing == "1");
            if t.playing {
                t.watched = None;
            }
            (new, t.speed)
        });
        if new && allowed != "1" && self.busy_for(id) {
            self.eval(id, "globalThis.peakHold&&peakHold()");
        }
        if playing == "1" && speed != 1.0 {
            self.eval(id, &format!("globalThis.peakSpeed&&peakSpeed({speed})"));
        }
        self.sound_changed(false);
        self.refresh_soon();
    }

    fn busy_for(&self, id: u64) -> bool {
        self.st(|s| s.settings.one_sound && s.tabs.iter().any(|t| t.id != id && !t.muted && t.heard))
    }

    /// Tells every page whether something else is playing.
    pub(super) fn sound_changed(&self, always: bool) {
        let (changed, tabs) = self.st(|s| {
            let now = s.settings.one_sound && s.tabs.iter().any(|t| !t.muted && t.heard);
            let changed = std::mem::replace(&mut s.sounding, now) != now;
            (changed, s.tabs.iter().filter(|t| t.web.is_some()).map(|t| t.id).collect::<Vec<_>>())
        });
        if changed {
            self.scripts_changed(); // so that new pages know from their first moment
        }
        if changed || always {
            for id in tabs {
                self.eval(id, &format!("globalThis.peakBusy={}", self.busy_for(id)));
            }
        }
    }

    pub(super) fn play_next(&'static self, ended: u64) -> bool {
        let next = self.st(|s| {
            let list: Vec<_> = s.tabs.iter().map(|t| (t.id, t.stack(), t.queued)).collect();
            core::next_in_queue(&list, ended)
        });
        let Some(next) = next else { return false };
        // Quiet the old one first, or the next would wait for it.
        let (active, player) = self.st(|s| {
            let active = s.active;
            if let Some(t) = s.tab(next) {
                t.queued = false;
            }
            let Some(t) = s.tab(ended) else { return (active, false) };
            t.heard = false;
            t.watched = t.watched.or(Some(core::now()));
            (active, core::is_player(&t.url))
        });
        self.eval(ended, "globalThis.peakHold&&peakHold()");
        self.sound_changed(false);
        // Watching it: move on to the next one. Reading something else: stay there.
        if active == ended && player {
            self.select(next);
        } else {
            self.wake(next);
        }
        if active != ended || player {
            self.sleep_tab(ended);
        }
        self.refresh_soon();
        true
    }

    /// The player alone, or all of YouTube, from the same moment.
    pub(super) fn switch_player(&'static self) {
        let Some((id, url)) = self.st(|s| s.now().map(|t| (t.id, t.url.clone()))) else { return };
        if !core::is_video(&url) {
            if youtube(&url) {
                let on = self.change(|s| {
                    s.light_video = !s.light_video;
                    s.light_video
                });
                self.scripts_changed();
                self.say(if on { "Videos now open in the player only. Reloading" } else { "Videos now open on full YouTube. Reloading" });
                self.reload();
            }
            return;
        }
        let to_player = !core::is_player(&url);
        let js = "Math.floor([...document.querySelectorAll('video')].map(v=>v.currentTime||0).sort((a,b)=>b-a)[0]||0)";
        self.ask_page(id, js, move |app, r| {
            let Some(full) = core::video_at(&url, r.parse().unwrap_or(0)) else { return };
            let to = if to_player { core::light_video(&full).unwrap_or(full) } else { full };
            app.st(|s| s.tab(id).map(|t| t.full_video = !to_player));
            app.later(move |app| app.go(id, &to));
        });
    }

    // ---------------------------------------------------------------- loading again, lists, icons

    /// Draws Peak's own pages again, which show settings and wear the theme.
    pub(super) fn reload_own(&self, but: Option<u64>) {
        let webs: Vec<_> = self.st(|s| s.tabs.iter().filter(|t| t.url.starts_with("peak://") && Some(t.id) != but).filter_map(|t| t.web.clone()).collect());
        for w in webs {
            unsafe {
                let _ = w.view.Reload();
            }
        }
    }

    pub(super) fn reload(&'static self) {
        let Some((id, url, error, loading)) = self.st(|s| s.now().map(|t| (t.id, t.url.clone(), t.error, t.loading))) else { return };
        let Some(w) = self.active_web() else { return self.wake(id) };
        unsafe {
            if loading {
                let _ = w.view.Stop();
                self.st(|s| {
                    if let Some(t) = s.tab(id) {
                        (t.loading, t.cover) = (false, None);
                    }
                });
                self.refresh_soon();
            } else if error {
                self.go(id, &url);
            } else {
                let _ = w.view.Reload();
            }
        }
    }

    /// Looks up a server that you will probably go to next. See mac.rs.
    pub(super) fn connect_early(&self, url: &str, pointed: bool) {
        let Some(origin) = habits::origin(url) else { return };
        let host = core::site(&origin).unwrap_or_default();
        let (early, often) = self.st(|s| (s.settings.early, s.habits.familiar(&host)));
        if early == 0 || early == 1 && !often || !pointed && !often {
            return;
        }
        // WebView2 keeps the connections of every website apart, so one made from
        // another page isn't used after the click: measured, it saves nothing.
        // Looking up the address of the server does help, because Windows remembers it.
        std::thread::spawn(move || {
            let _ = std::net::ToSocketAddrs::to_socket_addrs(&(host.as_str(), 443));
        });
    }

    /// Opens the find box of WebView2, which has no other way in than Ctrl+F.
    fn find(&self, _id: u64) {
        unsafe {
            let key = |k: VIRTUAL_KEY, up: bool| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, dwFlags: if up { KEYEVENTF_KEYUP } else { Default::default() }, ..Default::default() } } };
            let f = VIRTUAL_KEY(b'F'.into());
            SendInput(&[key(VK_CONTROL, false), key(f, false), key(f, true), key(VK_CONTROL, true)], size_of::<INPUT>() as i32);
        }
    }

    /// The cat or the keyboard mode was switched, or the theme is another one.
    pub(super) fn fun_changed(&self) {
        self.scripts_changed();
        if self.st(|s| s.settings.cat < 2) {
            let ids: Vec<u64> = self.st(|s| s.tabs.iter().filter(|t| t.web.is_some() && core::is_web(&t.url)).map(|t| t.id).collect());
            for id in ids {
                self.eval(id, "globalThis.peakCatAway&&peakCatAway()");
            }
        }
    }

    /// Reads the downloaded block lists, and gets new ones once a week.
    pub(super) fn use_lists(&self) {
        let size = self.st(|s| s.settings.lists);
        let path = self.file(&format!("blocklist-{size}.txt"));
        let heavy = self.st(|s| s.settings.heavy);
        // Reading a big list takes a moment, and the window shouldn't wait for it.
        // Until it is there, the built-in one is used.
        let from = path.clone();
        std::thread::spawn(move || {
            let text = std::fs::read_to_string(&from).unwrap_or_default();
            done(Done::Refuse(size, heavy, Refuse::new(&[text], heavy)));
        });
        let age = std::fs::metadata(&path).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
        if size > 0 && age.is_none_or(|a| a.as_secs() > 7 * 86_400) {
            std::thread::spawn(move || {
                let from = core::list_sources(size);
                let texts: Vec<Vec<u8>> = from.iter().filter_map(|u| curl(&["--max-filesize", "20000000", "--url", u])).collect();
                if texts.len() == from.len() && std::fs::write(&path, texts.join(&b'\n')).is_ok() {
                    done(Done::Lists);
                }
            });
        }
    }

    pub(super) fn icon_path(&self, site: &str) -> Option<PathBuf> {
        let ok = site.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') && !site.starts_with('.') && !site.ends_with('.');
        // Names such as "con" mean devices on Windows, hence the start.
        (ok && !site.is_empty()).then(|| self.file("icons").join(format!("i-{site}.png")))
    }

    fn fetch_icon(&'static self, id: u64, view: &ICoreWebView2_15) {
        // Without an icon of its own, a site keeps its letter.
        if text(|p| unsafe { view.FaviconUri(p) }).is_empty() {
            return;
        }
        let Some(site) = self.st(|s| s.tab(id).filter(|t| !t.private).and_then(|t| core::site(&core::lasting(&t.url)))) else { return };
        let got = GetFaviconCompletedHandler::create(Box::new(move |_, data| {
            let bytes = data.map(|s| read_stream(&s)).unwrap_or_default();
            if let Some(path) = self.icon_path(&site).filter(|_| core::picture_type(&bytes).is_some()) {
                let _ = std::fs::write(path, bytes);
                self.icons.borrow_mut().remove(&site);
                *self.top_scene.borrow_mut() = None; // the scene is the same, but not its picture
                self.refresh_soon();
            }
            Ok(())
        }));
        unsafe {
            let _ = view.GetFavicon(COREWEBVIEW2_FAVICON_IMAGE_FORMAT_PNG, &got);
        }
    }

    // ---------------------------------------------------------------- articles, notes, citations

    fn articles(&self) -> Vec<Article> {
        let files = std::fs::read_dir(self.file("reading")).into_iter().flatten().flatten();
        let mut list: Vec<Article> = files.filter_map(|f| serde_json::from_str(&std::fs::read_to_string(f.path()).ok()?).ok()).collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.time));
        list
    }

    pub(super) fn save_article(&self) {
        let Some((id, url)) = self.st(|s| s.now().map(|t| (t.id, core::lasting(&t.url)))) else { return };
        self.ask_page(id, concat!("globalThis.peakKeep=true;", include_str!("../../assets/reader.js")), move |app, r| {
            let found = from_json(&r).and_then(|t| serde_json::from_str::<Article>(&t).ok()).filter(|a| !a.html.is_empty());
            let Some(a) = found else { return app.say("No article found on this page") };
            let time = core::now();
            core::save(&app.file("reading").join(format!("{time}.json")), &Article { id: time, url, time, ..a });
            app.say("Saved for offline");
        });
    }

    pub(super) fn reader(&self) {
        let id = self.st(|s| s.active);
        self.ask_page(id, concat!("globalThis.peakKeep=false;", include_str!("../../assets/reader.js")), |app, r| {
            if from_json(&r).is_none_or(|r| r == "none") {
                app.say("No article found on this page");
            }
        });
    }

    pub(super) fn highlight(&self) {
        let (id, n) = self.st(|s| (s.active, s.notes.iter().map(|n| n.id).max().unwrap_or(0) + 1));
        self.ask_page(id, &format!("globalThis.peakMark?peakMark({n}):'none'"), |app, r| {
            app.say(if from_json(&r).as_deref() == Some("ok") { "Highlighted. Click it to add a note" } else { "Select some text first" });
        });
    }

    pub(super) fn cite(&self, bibtex: bool) {
        let id = self.st(|s| s.active);
        self.ask_page(id, include_str!("../../assets/cite.js"), move |app, r| {
            let Some(s) = from_json(&r).and_then(|t| serde_json::from_str::<study::Source>(&t).ok()) else { return app.say("This page can't be cited") };
            app.copy(&if bibtex { study::bibtex(&s, core::now()) } else { study::apa(&s) });
            app.say(if bibtex { "BibTeX citation copied. Check it before you use it" } else { "APA citation copied. Check it before you use it" });
        });
    }

    pub(super) fn clear_data(&'static self) {
        let text = "This removes history, cookies and saved site data, including passwords that Peak saved. You will be signed out of websites. Bookmarks stay.";
        if !self.ask("Clear browsing data?", text) {
            return;
        }
        self.st(|s| {
            s.history.clear();
            s.habits.clear();
            s.desk.clear();
            s.closed.clear();
            s.history_changed = true;
        });
        self.save_all();
        let _ = std::fs::remove_file(self.file("read.jsonl"));
        let cleared = ClearBrowsingDataCompletedHandler::create(Box::new(move |r| {
            self.say(if r.is_ok() { "Browsing data cleared" } else { "Some browsing data couldn't be cleared" });
            Ok(())
        }));
        unsafe {
            let profile = self.active_web().and_then(|w| w.view.cast::<ICoreWebView2_13>().ok()?.Profile().ok()?.cast::<ICoreWebView2Profile2>().ok());
            if let Some(p) = profile {
                let _ = p.ClearBrowsingDataAll(&cleared);
            }
        }
    }

    /// Something in the theme changed for pages that are not loaded again.
    pub(super) fn theme_of_pages(&self) {
        theme::set_change(None);
        self.reload_own(None);
    }
}
