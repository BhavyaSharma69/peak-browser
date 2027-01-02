//! The macOS side: window, tabs, menus and WebKit.
//!
//! Rule used all through this file: state is only borrowed inside `st(..)`,
//! and never while calling into AppKit or WebKit, because those can call
//! straight back into this delegate.

use crate::look::{self, Box2, Look, Scene, Shape, Spot, Step, TabLook};
use crate::core::{self, Facts, Page, Session, Settings, TabInfo, Workspace};
use crate::desk::{self, Desk, Stage};
use crate::habits::{self, Habits};
use crate::study;
use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool, NSObject, NSObjectProtocol, ProtocolObject, Sel};
use objc2::{
    define_class, msg_send, sel, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message,
};
use objc2_app_kit::*;
use objc2_foundation::*;
use objc2_web_kit::*;
use std::cell::{OnceCell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
use crate::theme::{self, Move, Theme};
use std::sync::Mutex;

mod extras;
use extras::Extra;
use std::time::Instant;

/// Set by the download thread when a new block list is on disk.
static LIST_READY: AtomicBool = AtomicBool::new(false);
/// Set by the download thread when a site icon is on disk.
static ICON_READY: AtomicBool = AtomicBool::new(false);
/// Video titles that arrived from YouTube, by tab.
static TITLES: Mutex<Vec<(u64, String)>> = Mutex::new(Vec::new());
/// A week, in seconds.
const LIST_AGE: u64 = 7 * 86_400;

const SPEEDS: [f64; 7] = [0.75, 1.0, 1.25, 1.5, 1.75, 2.0, 3.0];

struct Tab {
    id: u64,
    web: Option<Retained<WKWebView>>,
    /// Back/forward list and scroll position, kept while the tab sleeps.
    state: Option<Retained<AnyObject>>,
    url: String,
    title: String,
    private: bool,
    /// The first tab of the stack this one is in. None for tabs in the tab bar.
    parent: Option<u64>,
    /// The tab to go back to when this one closes.
    opener: Option<u64>,
    /// Opened by a page as its own window, so it needs that page alive.
    popup: bool,
    error: bool,
    dirty: bool,
    keep_awake: bool,
    pinned: bool,
    muted: bool,
    /// Shows the whole YouTube site, not the small player.
    full_video: bool,
    /// Waiting in the play queue, not loaded.
    queued: bool,
    /// When its video played to the end, or was skipped.
    watched: Option<u64>,
    /// The other Google accounts were added under this tab once.
    laddered: bool,
    /// The frame with a sign-in form, and the site it belongs to.
    login: Option<(Retained<WKFrameInfo>, String)>,
    /// The last link that had its tracking removed, so a site that adds it back can't cause a loop.
    cleaned: String,
    /// The list it was opened from, for swiping on to the next item.
    trail: Option<core::Trail>,
    loading: bool,
    /// The website on display. Empty until the first page is there.
    on: String,
    /// Going back, forward or reloading, which needs no loading screen.
    again: bool,
    /// When the loading screen came up, and whether the page is ready below it.
    cover: Option<f64>,
    ready: bool,
    used: Instant,
    zoom: f64,
    speed: f64,
    crashes: u32,
    /// Frames that are playing something with sound.
    audible: BTreeSet<String>,
    media_frame: Option<Retained<WKFrameInfo>>,
}

#[derive(Default)]
struct State {
    settings: Settings,
    bookmarks: Vec<Page>,
    history: Vec<Page>,
    workspaces: Vec<Workspace>,
    /// What the page scripts were made from last time, and what was last saved.
    scripts: Vec<(String, bool, bool)>,
    session_saved: u64,
    /// Settings that page scripts use have changed.
    scripts_stale: bool,
    /// The last click on an item of a list.
    clicked: Option<core::Clicked>,
    /// When a swipe last led somewhere.
    swiped: Option<Instant>,
    tabs: Vec<Tab>,
    active: u64,
    next_id: u64,
    closed: Vec<String>,
    ready: bool,
    waiting_urls: Vec<String>,
    ads_list: Option<Retained<WKContentRuleList>>,
    lite_list: Option<Retained<WKContentRuleList>>,
    big_list: Option<Retained<WKContentRuleList>>,
    private_store: Option<Retained<WKWebsiteDataStore>>,
    /// Running downloads, and their number in the list.
    downloads: Vec<(Retained<WKDownload>, u64)>,
    desk: Desk,
    /// Peak closes once this many downloads have said where they stopped.
    leaving: Option<usize>,
    message: String,
    message_ticks: u32,
    ticks: u64,
    memory: u64,
    finding: bool,
    find_note: String,
    hover: Option<Spot>,
    pressed: Option<Spot>,
    dragging: Option<u64>,
    open_stack: Option<u64>,
    /// The pointer is on the open stack or its tab.
    stack_keep: bool,
    progress_queued: bool,
    /// Set when a right-click menu item asked for the next new window to open behind.
    behind: Option<Instant>,
    /// What the changed right-click items did before.
    menu_items: Vec<(Retained<NSMenuItem>, Option<Retained<AnyObject>>, Option<Sel>)>,
    /// Some tab is making sound, as the scripts for new pages were told.
    sounding: bool,
    /// The tab whose video just ended.
    ended: Option<u64>,
    /// Peek, split view, mini player, notes, passwords and the rest.
    extra: Extra,
    /// The text colour the fields have now.
    ink: u32,
    /// Icons by site. None means there is none on disk yet.
    icons: HashMap<String, Option<Retained<NSImage>>>,
    icons_asked: BTreeSet<String>,
    refresh_queued: bool,
    history_changed: bool,
    habits: Habits,
    typed_len: usize,
}

struct Ui {
    window: Retained<NSWindow>,
    /// Tabs and toolbar.
    top: Retained<Canvas>,
    /// The stairs under a tab.
    stack: Retained<Canvas>,
    toast: Retained<Canvas>,
    /// The dimmed page with the peek card.
    veil: Retained<Canvas>,
    command: Retained<Canvas>,
    ask: Retained<Canvas>,
    divider: Retained<Canvas>,
    preview: Retained<Canvas>,
    /// The loading screen, and the drawing on it.
    cover: Retained<Canvas>,
    motif: Retained<Canvas>,
    command_field: Retained<NSTextField>,
    page: Retained<NSView>,
    address: Retained<AddressField>,
    find_field: Retained<NSTextField>,
    controller: Retained<WKUserContentController>,
    user_agent: Retained<NSString>,
}

struct App {
    dir: PathBuf,
    st: RefCell<State>,
    ui: OnceCell<Ui>,
    workspace_menu: OnceCell<Retained<NSMenu>>,
}

// ------------------------------------------------- address field

define_class!(
    /// A text field that selects everything when it is clicked.
    #[unsafe(super(NSTextField))]
    #[thread_kind = MainThreadOnly]
    #[name = "PeakAddressField"]
    struct AddressField;

    impl AddressField {
        #[unsafe(method(becomeFirstResponder))]
        fn become_first_responder(&self) -> bool {
            let ok: bool = unsafe { msg_send![super(self), becomeFirstResponder] };
            if ok {
                // After the click has finished, otherwise it clears the selection.
                unsafe { self.performSelector_withObject_afterDelay(sel!(selectEverything:), None, 0.0) };
            }
            ok
        }
        #[unsafe(method(selectEverything:))]
        fn select_everything(&self, _s: Option<&AnyObject>) {
            // The delegate puts the full address in and selects it.
            if let Some(target) = self.target() {
                let _: () = unsafe { msg_send![&*target, addressFocused: self] };
            }
        }
    }
);

define_class!(
    /// A web page whose right-click menu can open links behind the current tab.
    #[unsafe(super(WKWebView))]
    #[thread_kind = MainThreadOnly]
    #[name = "PeakWebView"]
    struct PageView;

    impl PageView {
        #[unsafe(method(willOpenMenu:withEvent:))]
        fn will_open_menu(&self, menu: &NSMenu, event: &NSEvent) {
            unsafe {
                let _: () = msg_send![super(self), willOpenMenu: menu, withEvent: event];
                if let Some(d) = self.UIDelegate() {
                    let _: () = msg_send![&*d, adjustMenu: menu];
                }
            }
        }
    }
);

// ------------------------------------------------- canvas

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Top,
    Stack,
    Toast,
    Veil,
    Command,
    Ask,
    Divider,
    Preview,
    Cover,
    Motif,
}

struct CanvasVars {
    kind: Kind,
    scene: RefCell<Option<Scene>>,
    icons: RefCell<HashMap<String, Retained<NSImage>>>,
    /// Fonts and corners come from the theme, and are not part of the scene.
    theme: std::cell::Cell<Theme>,
    app: Retained<Delegate>,
}

define_class!(
    /// Draws a `Scene` from look.rs and passes the mouse on.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "PeakCanvas"]
    #[ivars = CanvasVars]
    struct Canvas;

    impl Canvas {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true // count from the top, like look.rs
        }
        #[unsafe(method(mouseDownCanMoveWindow))]
        fn can_move_window(&self) -> bool {
            false
        }
        #[unsafe(method(acceptsFirstMouse:))]
        fn first_mouse(&self, _e: Option<&NSEvent>) -> bool {
            true
        }
        #[unsafe(method_id(hitTest:))]
        fn hit_test(&self, point: NSPoint) -> Option<Retained<NSView>> {
            if self.ivars().kind == Kind::Toast {
                None // clicks go through a message
            } else {
                unsafe { msg_send![super(self), hitTest: point] }
            }
        }
        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            if let Some(scene) = &*self.ivars().scene.borrow() {
                for s in &scene.shapes {
                    draw(s, &self.ivars().icons.borrow());
                }
            }
        }
        #[unsafe(method(viewDidChangeEffectiveAppearance))]
        fn appearance_changed(&self) {
            self.ivars().app.refresh_soon();
        }
        #[unsafe(method(mouseEntered:))]
        fn entered(&self, e: &NSEvent) {
            self.ivars().app.hover(self.ivars().kind, Some(self.spot(e)));
        }
        #[unsafe(method(mouseMoved:))]
        fn moved(&self, e: &NSEvent) {
            self.ivars().app.hover(self.ivars().kind, Some(self.spot(e)));
        }
        #[unsafe(method(mouseExited:))]
        fn exited(&self, _e: &NSEvent) {
            self.ivars().app.hover(self.ivars().kind, None);
        }
        #[unsafe(method(mouseDown:))]
        fn down(&self, e: &NSEvent) {
            self.ivars().app.mouse_down(self, self.spot(e), e);
        }
        #[unsafe(method(mouseDragged:))]
        fn dragged(&self, e: &NSEvent) {
            self.ivars().app.mouse_dragged(self.ivars().kind, self.place(e).x, e);
        }
        #[unsafe(method(mouseUp:))]
        fn up(&self, e: &NSEvent) {
            self.ivars().app.mouse_up(self, self.spot(e), e);
        }
        #[unsafe(method(rightMouseDown:))]
        fn right_down(&self, e: &NSEvent) {
            self.ivars().app.right_click(self, self.spot(e), e);
        }
        #[unsafe(method(otherMouseUp:))]
        fn other_up(&self, e: &NSEvent) {
            if let (2, Spot::Tab(id) | Spot::CloseTab(id)) = (e.buttonNumber(), self.spot(e)) {
                self.ivars().app.close(id);
            }
        }
    }
);

impl Canvas {
    fn new(kind: Kind, app: &Delegate, mtm: MainThreadMarker) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(CanvasVars {
            kind,
            scene: RefCell::new(None),
            icons: RefCell::default(),
            theme: Default::default(),
            app: app.retain(),
        });
        let view: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: rect(0.0, 0.0, 100.0, 40.0)] };
        if kind != Kind::Toast {
            let options = NSTrackingAreaOptions::MouseMoved
                | NSTrackingAreaOptions::MouseEnteredAndExited
                | NSTrackingAreaOptions::ActiveInActiveApp
                | NSTrackingAreaOptions::InVisibleRect;
            let area = unsafe {
                NSTrackingArea::initWithRect_options_owner_userInfo(
                    NSTrackingArea::alloc(),
                    rect(0.0, 0.0, 0.0, 0.0),
                    options,
                    Some(&view),
                    None,
                )
            };
            view.addTrackingArea(&area);
        }
        view
    }
    fn place(&self, e: &NSEvent) -> NSPoint {
        self.convertPoint_fromView(e.locationInWindow(), None)
    }
    fn spot(&self, e: &NSEvent) -> Spot {
        let p = self.place(e);
        self.ivars().scene.borrow().as_ref().map_or(Spot::Empty, |s| look::spot_at(s, p.x, p.y))
    }
    fn show(&self, scene: Scene, icons: &HashMap<String, Option<Retained<NSImage>>>) {
        let used = scene.shapes.iter().filter_map(|s| match s {
            Shape::Site { site, .. } => icons.get(site)?.clone().map(|i| (site.clone(), i)),
            _ => None,
        });
        let used: HashMap<String, Retained<NSImage>> = used.collect();
        // Most refreshes change only one part of the window. The rest stays as it is.
        let same = {
            let icons = self.ivars().icons.borrow();
            let alike = |(k, v): (&String, &Retained<NSImage>)| used.get(k).is_some_and(|u| std::ptr::eq(Retained::as_ptr(u), Retained::as_ptr(v)));
            self.ivars().theme.get() == theme::now()
                && icons.len() == used.len()
                && icons.iter().all(alike)
                && self.ivars().scene.borrow().as_ref() == Some(&scene)
        };
        if same {
            return;
        }
        self.ivars().theme.set(theme::now());
        *self.ivars().icons.borrow_mut() = used;
        *self.ivars().scene.borrow_mut() = Some(scene);
        self.setNeedsDisplay(true);
    }
}

fn color(c: look::Rgba) -> Retained<NSColor> {
    let part = |shift: u32| ((c.0 >> shift) & 255) as f64 / 255.0;
    NSColor::colorWithSRGBRed_green_blue_alpha(part(16), part(8), part(0), c.1)
}

fn area(b: &Box2) -> NSRect {
    rect(b.x, b.y, b.w, b.h)
}

/// The theme's font, or the system's if it isn't on this Mac.
fn font(size: f64, bold: bool) -> Retained<NSFont> {
    let t = theme::now();
    let named = t.fonts().and_then(|f| NSFont::fontWithName_size(&ns(if bold { f.1 } else { f.0 }), t.size(size)));
    named.unwrap_or_else(|| if bold { NSFont::boldSystemFontOfSize(size) } else { NSFont::systemFontOfSize(size) })
}

fn see_through(web: &WKWebView, on: bool) {
    if responds(web, sel!(_setDrawsBackground:)) {
        let _: () = unsafe { msg_send![web, _setDrawsBackground: !on] };
    }
}

fn youtube(url: &str) -> bool {
    core::site(&core::lasting(url)).is_some_and(|h| h == "youtube.com" || h.ends_with(".youtube.com"))
}

/// Seconds, for animations.
fn clock() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// `size` is the size that the design was made for. Fonts sit at different
/// heights, so this lines each of them up with the system font.
fn write(text: &str, mut at: NSRect, size: f64, font: &NSFont, ink: &NSColor, align: NSTextAlignment) {
    if theme::now().fonts().is_some() {
        at.origin.y += NSFont::systemFontOfSize(size).ascender() - font.ascender();
        at.size.height += 4.0;
    }
    let style = NSMutableParagraphStyle::new();
    style.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
    style.setAlignment(align);
    unsafe {
        let attrs = NSDictionary::<NSAttributedStringKey, AnyObject>::from_slices(
            &[NSFontAttributeName, NSForegroundColorAttributeName, NSParagraphStyleAttributeName],
            &[font as &AnyObject, ink as &AnyObject, &*style as &AnyObject],
        );
        ns(text).drawInRect_withAttributes(at, Some(&attrs));
    }
}

fn draw(shape: &Shape, icons: &HashMap<String, Retained<NSImage>>) {
    match shape {
        Shape::Fill { at, r, color: c } => {
            color(*c).setFill();
            let r = theme::now().round(*r).min(at.w / 2.0).min(at.h / 2.0).max(0.0);
            NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(area(at), r, r).fill();
        }
        Shape::Line { at, r, color: c } => {
            color(*c).setStroke();
            let inside = rect(at.x + 0.5, at.y + 0.5, at.w - 1.0, at.h - 1.0);
            let r = (theme::now().round(*r) - 0.5).min(inside.size.width / 2.0).min(inside.size.height / 2.0).max(0.0);
            NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(inside, r, r).stroke();
        }
        Shape::Text { at, text, size, bold, center, color: c } => {
            if at.w > 4.0 {
                write(text, area(at), *size, &font(*size, *bold), &color(*c), if *center { NSTextAlignment::Center } else { NSTextAlignment::Left });
            }
        }
        Shape::Right { at, text, size, color: c } => {
            write(text, area(at), *size, &font(*size, false), &color(*c), NSTextAlignment::Right);
        }
        Shape::Icon { at, path, solid, color: c } => {
            let p = NSBezierPath::bezierPath();
            for step in look::steps(path, *at) {
                match step {
                    Step::Move(x, y) => p.moveToPoint(NSPoint::new(x, y)),
                    Step::Line(x, y) => p.lineToPoint(NSPoint::new(x, y)),
                    Step::Curve([a, b, c, d, x, y]) => p.curveToPoint_controlPoint1_controlPoint2(
                        NSPoint::new(x, y),
                        NSPoint::new(a, b),
                        NSPoint::new(c, d),
                    ),
                    Step::Close => p.closePath(),
                }
            }
            if *solid {
                color(*c).setFill();
                p.fill();
            } else {
                color(*c).setStroke();
                p.setLineWidth(1.5);
                p.setLineCapStyle(NSLineCapStyle::Round);
                p.setLineJoinStyle(NSLineJoinStyle::Round);
                p.stroke();
            }
        }
        Shape::Site { at, site, mark } => {
            if let Some(image) = icons.get(site) {
                unsafe {
                    image.drawInRect_fromRect_operation_fraction_respectFlipped_hints(
                        area(at),
                        rect(0.0, 0.0, 0.0, 0.0),
                        NSCompositingOperation::SourceOver,
                        1.0,
                        true,
                        None,
                    )
                };
            } else {
                color(look::Rgba(look::site_color(site), 1.0)).setFill();
                NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(area(at), 4.0, 4.0).fill();
                let line = rect(at.x, at.y + 1.5, at.w, at.h);
                write(&mark.to_string(), line, 10.0, &font(10.0, true), &NSColor::whiteColor(), NSTextAlignment::Center);
            }
        }
    }
}

// ------------------------------------------------- delegate

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PeakDelegate"]
    #[ivars = App]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_launch(&self, _n: &NSNotification) {
            self.build();
        }
        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn quit_with_window(&self, _a: &NSApplication) -> bool {
            true
        }
        #[unsafe(method(applicationShouldTerminate:))]
        fn may_quit(&self, _a: &NSApplication) -> NSApplicationTerminateReply {
            let ids: Vec<u64> = self.st(|s| s.downloads.iter().map(|d| d.1).collect());
            if ids.is_empty() {
                return NSApplicationTerminateReply::TerminateNow;
            }
            // Each says how to go on later. That takes a moment, but never long.
            self.st(|s| s.leaving = Some(ids.len()));
            for id in ids {
                self.pause_download(id, Stage::Waiting);
            }
            unsafe { self.performSelector_withObject_afterDelay(sel!(leaveNow:), None, 3.0) };
            NSApplicationTerminateReply::TerminateLater
        }
        #[unsafe(method(applicationWillTerminate:))]
        fn will_quit(&self, _n: &NSNotification) {
            self.save_all();
        }
        #[unsafe(method(application:openURLs:))]
        fn open_urls(&self, _a: &NSApplication, urls: &NSArray<NSURL>) {
            let list: Vec<String> = urls
                .iter()
                .filter_map(|u| u.absoluteString())
                .map(|s| s.to_string())
                .filter(|s| core::is_web(s))
                .collect();
            if self.st(|s| s.ready) {
                for u in list {
                    self.open_tab(&u, false, false);
                }
            } else {
                self.st(|s| s.waiting_urls.extend(list));
            }
        }
    }

    unsafe impl NSWindowDelegate for Delegate {
        #[unsafe(method(windowDidResize:))]
        fn did_resize(&self, _n: &NSNotification) {
            self.layout();
        }
        #[unsafe(method(windowDidEnterFullScreen:))]
        fn full_screen_on(&self, _n: &NSNotification) {
            self.layout();
        }
        #[unsafe(method(windowDidExitFullScreen:))]
        fn full_screen_off(&self, _n: &NSNotification) {
            self.layout();
        }
        #[unsafe(method(windowDidBecomeKey:))]
        fn became_key(&self, _n: &NSNotification) {
            self.refresh_soon();
        }
        #[unsafe(method(windowDidResignKey:))]
        fn resigned_key(&self, _n: &NSNotification) {
            self.refresh_soon();
        }
    }

    unsafe impl NSControlTextEditingDelegate for Delegate {
        #[unsafe(method(controlTextDidChange:))]
        fn text_changed(&self, n: &NSNotification) {
            self.autocomplete(n);
            self.typed_more(n);
        }
        #[unsafe(method(controlTextDidEndEditing:))]
        fn text_ended(&self, _n: &NSNotification) {
            self.st(|s| s.extra.answer = None);
            self.refresh_soon();
        }
        #[unsafe(method(control:textView:doCommandBySelector:))]
        fn text_command(&self, control: &NSControl, _v: &NSTextView, cmd: Sel) -> bool {
            let escape = cmd == sel!(cancelOperation:);
            let taken = control.tag() == 3 && self.command_key(cmd);
            if taken {
            } else if escape && control.tag() == 2 {
                self.hide_find();
            } else if escape {
                self.ui().address.abortEditing();
                self.focus_page();
                self.refresh_soon();
            }
            escape || taken
        }
    }
    unsafe impl NSTextFieldDelegate for Delegate {}

    unsafe impl NSMenuItemValidation for Delegate {
        #[unsafe(method(validateMenuItem:))]
        fn validate(&self, item: &NSMenuItem) -> bool {
            self.validate_item(item)
        }
    }

    // ---- WebKit: navigation
    unsafe impl WKNavigationDelegate for Delegate {
        #[unsafe(method(webView:decidePolicyForNavigationAction:preferences:decisionHandler:))]
        fn decide_action(
            &self,
            web: &WKWebView,
            action: &WKNavigationAction,
            prefs: &WKWebpagePreferences,
            reply: &DynBlock<dyn Fn(WKNavigationActionPolicy, NonNull<WKWebpagePreferences>)>,
        ) {
            let (policy, after) = self.policy(web, action, prefs);
            // Only a new window can be the one that the right-click menu asked for.
            let behind = unsafe { action.targetFrame() }.is_none() && self.wants_behind(policy == WKNavigationActionPolicy::Cancel);
            reply.call((policy, NonNull::from(prefs)));
            match after {
                After::Nothing => {}
                After::Background(url) => self.open_under(web, &url, true),
                After::OtherApp(url) => self.ask_other_app(&url),
                After::Instead(url) => self.load(web, &url),
                After::Player(url, typed) => self.open_player(web, &url, typed, behind),
                After::Under(url) => self.open_under(web, &url, behind),
                After::Setting(name) => self.setting(web, &name),
                After::Peek(url) => self.open_peek(web, &url),
            }
        }

        #[unsafe(method(webView:decidePolicyForNavigationResponse:decisionHandler:))]
        fn decide_response(
            &self,
            _web: &WKWebView,
            response: &WKNavigationResponse,
            reply: &DynBlock<dyn Fn(WKNavigationResponsePolicy)>,
        ) {
            let show = unsafe { response.canShowMIMEType() };
            let attachment = unsafe { response.response() }
                .downcast::<NSHTTPURLResponse>()
                .ok()
                .and_then(|r| r.valueForHTTPHeaderField(&ns("Content-Disposition")))
                .is_some_and(|v| v.to_string().trim_start().to_lowercase().starts_with("attachment"));
            reply.call((if show && !attachment {
                WKNavigationResponsePolicy::Allow
            } else {
                WKNavigationResponsePolicy::Download
            },));
        }

        #[unsafe(method(webView:didStartProvisionalNavigation:))]
        fn did_start(&self, web: &WKWebView, _n: Option<&WKNavigation>) {
            let url = web_url(web);
            let wanted = self.st(|s| s.settings.splash);
            self.tab_by_web(web, |t| {
                t.loading = true;
                if !core::is_web(&url) || !wanted {
                    t.cover = None;
                    return;
                }
                let to = core::site(&url).unwrap_or_default();
                if t.on.is_empty() || !t.again && !core::same_site(&t.on, &to) {
                    t.cover = t.cover.or(Some(clock()));
                    t.ready = false;
                }
            });
            self.refresh_soon();
        }

        #[unsafe(method(webView:didCommitNavigation:))]
        fn did_commit(&self, web: &WKWebView, _n: Option<&WKNavigation>) {
            let url = web_url(web);
            if core::is_web(&url) {
                see_through(web, false);
            }
            self.tab_by_web(web, |t| {
                t.dirty = false;
                t.login = None;
                t.on = core::site(&url).unwrap_or("-".into());
                t.audible.clear();
                t.media_frame = None;
                if !(t.error && url.starts_with("about:")) {
                    t.error = false;
                    t.url = url.clone();
                    t.title.clear();
                }
            });
            self.sound_changed(false);
            if let Some(id) = self.tab_by_web(web, |t| t.id) {
                let busy = self.busy_for(id);
                self.eval(web, &format!("globalThis.peakBusy={busy}"), None);
            }
            if self.tab_by_web(web, |t| t.full_video) == Some(true) {
                self.eval(web, "globalThis.peakFullYouTube=true", None);
            }
            self.refresh_soon();
        }

        #[unsafe(method(webView:didFinishNavigation:))]
        fn did_finish(&self, web: &WKWebView, _n: Option<&WKNavigation>) {
            self.tab_by_web(web, |t| t.loading = false);
            self.pull(web);
            self.add_ladder(web);
            self.refresh_soon();
        }

        #[unsafe(method(webView:didFailNavigation:withError:))]
        fn did_fail(&self, web: &WKWebView, _n: Option<&WKNavigation>, _e: &NSError) {
            self.tab_by_web(web, |t| {
                t.loading = false;
                t.ready = true;
            });
            self.refresh_soon();
        }

        #[unsafe(method(webView:didFailProvisionalNavigation:withError:))]
        fn did_fail_early(&self, web: &WKWebView, _n: Option<&WKNavigation>, e: &NSError) {
            self.tab_by_web(web, |t| t.loading = false);
            self.refresh_soon();
            let domain = e.domain().to_string();
            // Nothing else is coming: a download, or the page could not be reached.
            if e.code() != -999 && !unsafe { web.isLoading() } {
                self.tab_by_web(web, |t| t.cover = None);
            }
            // -999: replaced by another load. WebKitErrorDomain: became a download.
            if e.code() == -999 || domain == "WebKitErrorDomain" {
                return;
            }
            let info = e.userInfo();
            let key = ns("NSErrorFailingURLStringKey");
            let failed = info
                .objectForKey(&key)
                .and_then(|o| o.downcast::<NSString>().ok())
                .map(|s| s.to_string())
                .unwrap_or_default();
            if !core::is_web(&failed) {
                return;
            }
            self.tab_by_web(web, |t| {
                t.error = true;
                t.url = failed.clone();
                t.title = "Page didn't open".into();
            });
            let html = core::error_page(&failed, &e.localizedDescription().to_string(), self.is_dark());
            unsafe { web.loadHTMLString_baseURL(&ns(&html), None) };
        }

        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn page_crashed(&self, web: &WKWebView) {
            // Usually macOS freeing memory. Reload if on screen, otherwise let it sleep.
            let info = self.tab_by_web(web, |t| {
                t.crashes += 1;
                t.cover = None;
                t.audible.clear();
                t.dirty = false;
                t.loading = false;
                (t.id, t.crashes)
            });
            let Some((id, crashes)) = info else { return };
            if id == self.st(|s| s.active) && crashes <= 3 {
                unsafe { web.reload() };
            } else {
                if id != self.st(|s| s.active) {
                    self.sleep_tab(id);
                }
            }
            self.say("A page ran out of memory and was restarted");
        }

        #[unsafe(method(webView:navigationAction:didBecomeDownload:))]
        fn action_download(&self, _w: &WKWebView, _a: &WKNavigationAction, d: &WKDownload) {
            self.adopt_download(d);
        }
        #[unsafe(method(webView:navigationResponse:didBecomeDownload:))]
        fn response_download(&self, _w: &WKWebView, _r: &WKNavigationResponse, d: &WKDownload) {
            self.adopt_download(d);
        }
    }

    // ---- WebKit: new windows and dialogs
    unsafe impl WKUIDelegate for Delegate {
        #[unsafe(method_id(webView:createWebViewWithConfiguration:forNavigationAction:windowFeatures:))]
        fn create_web_view(
            &self,
            web: &WKWebView,
            config: &WKWebViewConfiguration,
            action: &WKNavigationAction,
            _features: &WKWindowFeatures,
        ) -> Option<Retained<WKWebView>> {
            let url = unsafe { action.request() }.URL().and_then(|u| u.absoluteString()).map(|s| s.to_string());
            // The YouTube icon in the small player leads to the same video on YouTube.
            // That is a switch in this tab, not a second copy of the video.
            let same = url.as_deref().and_then(study::video_id).is_some_and(|v| {
                self.tab_by_web(web, |t| core::is_player(&t.url) && study::video_id(&t.url) == Some(v)) == Some(true)
            });
            if same && self.is_active(web) {
                unsafe { self.performSelector_withObject_afterDelay(sel!(fullVideo:), None, 0.0) };
            }
            let url = url.filter(|u| !same && core::is_video(u) && self.st(|s| s.settings.queue));
            if same {
                None
            } else if let Some(url) = url.filter(|_| self.wants_behind(false)) {
                self.wants_behind(true);
                self.open_under(web, &url, true);
                None
            } else {
            let (opener, private, full) = self
                .tab_by_web(web, |t| (t.id, t.private, t.full_video || core::is_player(&t.url)))
                .unwrap_or_default();
            // WebKit loads the address itself, and needs this exact configuration.
            let new = self.make_web(private, Some(config));
            let id = self.push_tab("about:blank", private, Some(new.clone()));
            self.st(|s| {
                if let Some(t) = s.tabs.last_mut() {
                    t.opener = Some(opener);
                    t.popup = true;
                    t.full_video = full;
                }
            });
            self.nest(id, opener);
            if self.wants_behind(true) {
                self.opened_behind();
            } else {
                self.select(id);
            }
            Some(new)
            }
        }

        #[unsafe(method(webViewDidClose:))]
        fn web_closed(&self, web: &WKWebView) {
            if let Some(id) = self.tab_by_web(web, |t| t.id) {
                self.close(id);
            }
        }

        #[unsafe(method(webView:runJavaScriptAlertPanelWithMessage:initiatedByFrame:completionHandler:))]
        fn js_alert(&self, web: &WKWebView, text: &NSString, frame: &WKFrameInfo, done: &DynBlock<dyn Fn()>) {
            if self.is_active(web) {
                self.dialog(&frame_host(frame), &text.to_string(), &["OK"], None);
            }
            done.call(());
        }

        #[unsafe(method(webView:runJavaScriptConfirmPanelWithMessage:initiatedByFrame:completionHandler:))]
        fn js_confirm(&self, web: &WKWebView, text: &NSString, frame: &WKFrameInfo, done: &DynBlock<dyn Fn(Bool)>) {
            let yes = self.is_active(web)
                && self.dialog(&frame_host(frame), &text.to_string(), &["OK", "Cancel"], None) == 0;
            done.call((Bool::new(yes),));
        }

        #[unsafe(method(webView:runJavaScriptTextInputPanelWithPrompt:defaultText:initiatedByFrame:completionHandler:))]
        fn js_prompt(
            &self,
            web: &WKWebView,
            text: &NSString,
            initial: Option<&NSString>,
            frame: &WKFrameInfo,
            done: &DynBlock<dyn Fn(*mut NSString)>,
        ) {
            let mut answer = None;
            if self.is_active(web) {
                let field = NSTextField::textFieldWithString(initial.unwrap_or(&ns("")), self.mtm());
                field.setFrame(rect(0.0, 0.0, 280.0, 24.0));
                if self.dialog(&frame_host(frame), &text.to_string(), &["OK", "Cancel"], Some(&field)) == 0 {
                    answer = Some(field.stringValue());
                }
            }
            done.call((answer.as_ref().map_or(std::ptr::null_mut(), |a| Retained::as_ptr(a).cast_mut()),));
        }

        #[unsafe(method(webView:runOpenPanelWithParameters:initiatedByFrame:completionHandler:))]
        fn choose_files(
            &self,
            _web: &WKWebView,
            params: &WKOpenPanelParameters,
            _frame: &WKFrameInfo,
            done: &DynBlock<dyn Fn(*mut NSArray<NSURL>)>,
        ) {
            let panel = NSOpenPanel::openPanel(self.mtm());
            panel.setCanChooseFiles(true);
            unsafe {
                panel.setAllowsMultipleSelection(params.allowsMultipleSelection());
                panel.setCanChooseDirectories(params.allowsDirectories());
            }
            let urls = (panel.runModal() == NSModalResponseOK).then(|| panel.URLs());
            done.call((urls.as_ref().map_or(std::ptr::null_mut(), |u| Retained::as_ptr(u).cast_mut()),));
        }
    }

    // ---- WebKit: downloads, built-in pages, messages from inject.js
    unsafe impl WKDownloadDelegate for Delegate {
        #[unsafe(method(download:decideDestinationUsingResponse:suggestedFilename:completionHandler:))]
        fn download_place(
            &self,
            download: &WKDownload,
            _r: &NSURLResponse,
            name: &NSString,
            done: &DynBlock<dyn Fn(*mut NSURL)>,
        ) {
            let path = core::free_path(&home().join("Downloads"), &name.to_string());
            let url = NSURL::fileURLWithPath(&ns(&path.to_string_lossy()));
            self.say(&format!("Downloading {}", file_name(&path)));
            let private = unsafe { download.webView() }.and_then(|w| self.tab_by_web(&w, |t| t.private)).unwrap_or(false);
            let from = unsafe { download.originalRequest() }.and_then(|r| r.URL()).and_then(|u| u.absoluteString()).map(|s| s.to_string()).unwrap_or_default();
            self.st(|s| {
                let known = s.downloads.iter().find(|(d, _)| std::ptr::eq(Retained::as_ptr(d), download)).map(|d| d.1);
                match known {
                    // One that goes on, but from the beginning.
                    Some(id) => {
                        if let Some(d) = s.desk.down(id) {
                            d.path = path;
                        }
                    }
                    None => {
                        let id = s.desk.add_down(&path, &from, 0, private);
                        s.downloads.push((download.retain(), id));
                    }
                }
            });
            self.refresh_soon();
            done.call((Retained::as_ptr(&url).cast_mut(),));
        }
        #[unsafe(method(downloadDidFinish:))]
        fn download_done(&self, d: &WKDownload) {
            if let Some(id) = self.take_download(d) {
                let name = self.st(|s| {
                    s.desk.stage(id, Stage::Done);
                    s.desk.down(id).map(|d| d.name.clone()).unwrap_or_default()
                });
                self.say(&format!("Saved {name} to Downloads"));
            }
        }
        #[unsafe(method(download:didFailWithError:resumeData:))]
        fn download_failed(&self, d: &WKDownload, e: &NSError, resume: Option<&NSData>) {
            let Some(id) = self.take_download(d) else { return };
            self.keep_resume(id, resume);
            let why = e.localizedDescription().to_string();
            let name = self.st(|s| {
                s.desk.stage(id, Stage::Failed(why.trim_end_matches('.').into()));
                s.desk.down(id).map(|d| d.name.clone()).unwrap_or_default()
            });
            self.say(&format!("{name} stopped: {why}"));
        }
    }

    unsafe impl WKURLSchemeHandler for Delegate {
        #[unsafe(method(webView:startURLSchemeTask:))]
        fn serve(&self, w: &WKWebView, task: &ProtocolObject<dyn WKURLSchemeTask>) {
            let Some(url) = (unsafe { task.request() }).URL() else { return };
            let text = url.absoluteString().map(|s| s.to_string()).unwrap_or_default();
            let query = text.split_once("?q=").map_or(String::new(), |(_, q)| core::decode(q.split('&').next().unwrap_or("")));
            let text = text.split(['?', '#']).next().unwrap_or("").to_string();
            if let Some(site) = text.strip_prefix("peak://icon/") {
                self.serve_icon(task, &url, site);
                return;
            }
            let (dark, hour, name) = (self.is_dark(), hour(), self.st(|s| s.settings.name.clone()).unwrap_or_default());
            let (articles, hits, logins) = self.page_facts(&text, &query);
            let (battery, local, jokes) = (extras::battery_now(), local_time(), self.jokes());
            let private = self.tab_by_web(w, |t| t.private).unwrap_or(true);
            if text == core::START && !private {
                // You will go to the surest guess soon, so the connection can be made now.
                let sure = self.st(|s| s.habits.sure_of(local).filter(|_| s.settings.guess));
                if let Some(g) = sure {
                    self.connect_early(w, &g.url, false);
                }
            }
            let html = self
                .st(|s| {
                    let facts = Facts {
                        next: if text == core::START && s.settings.guess && !private { s.habits.guesses(local, 3) } else { vec![] },
                        score: s.habits.score(),
                        desk: (!private || text != core::START).then_some(&s.desk),
                        notes: &s.extra.notes,
                        articles,
                        hits,
                        logins,
                        query,
                        dark,
                        hour,
                        name,
                        memory: s.memory,
                        battery,
                        local,
                        jokes,
                        tabs: s.tabs.len(),
                        asleep: s.tabs.iter().filter(|t| t.web.is_none()).count(),
                        bookmarks: &s.bookmarks,
                        history: &s.history,
                    };
                    core::page(&text, &s.settings, &facts)
                })
                .unwrap_or_else(|| core::error_page("", "There is no built-in page with that name.", dark));
            let data = NSData::with_bytes(html.as_bytes());
            let response = NSURLResponse::initWithURL_MIMEType_expectedContentLength_textEncodingName(
                NSURLResponse::alloc(),
                &url,
                Some(&ns("text/html")),
                html.len() as isize,
                Some(&ns("utf-8")),
            );
            unsafe {
                task.didReceiveResponse(&response);
                task.didReceiveData(&data);
                task.didFinish();
            }
        }
        #[unsafe(method(webView:stopURLSchemeTask:))]
        fn stop_serving(&self, _w: &WKWebView, _t: &ProtocolObject<dyn WKURLSchemeTask>) {}
    }

    unsafe impl WKScriptMessageHandler for Delegate {
        #[unsafe(method(userContentController:didReceiveScriptMessage:))]
        fn script_message(&self, _c: &WKUserContentController, m: &WKScriptMessage) {
            let Some(web) = (unsafe { m.webView() }) else { return };
            let Ok(body) = (unsafe { m.body() }).downcast::<NSString>() else { return };
            let body = body.to_string();
            if let Some(rest) = body.strip_prefix("zap|") {
                if let Some((_, selector)) = rest.split_once('|') {
                    self.zapped(&web, selector);
                }
                return;
            }
            if let Some(origin) = body.strip_prefix("near|") {
                let private = self.tab_by_web(&web, |t| t.private).unwrap_or(true);
                if !private {
                    self.connect_early(&web, origin, true);
                }
                return;
            }
            if let Some(key) = body.strip_prefix("keys|") {
                if self.is_active(&web) && self.st(|s| s.settings.keys) {
                    let later = |s: Sel| unsafe { self.performSelector_withObject_afterDelay(s, None, 0.0) };
                    match key {
                        "new" => later(sel!(newTab:)),
                        "close" => later(sel!(closeTab:)),
                        "left" => later(sel!(prevTab:)),
                        "right" => later(sel!(nextTab:)),
                        "find" => later(sel!(showFind:)),
                        _ => {
                            if let Some(url) = key.strip_prefix("behind|").filter(|u| core::is_web(u)) {
                                self.open_under(&web, url, true);
                            }
                        }
                    }
                }
                return;
            }
            if self.extra_message(&web, m, &body) {
                return;
            }
            if let Some(json) = body.strip_prefix("accounts|") {
                self.found_accounts(&web, json);
                return;
            }
            if let Some(href) = body.strip_prefix("icon|") {
                self.fetch_icon(&web, href);
                return;
            }
            if self.swipe_message(&web, &body) {
                return;
            }
            let parts: Vec<&str> = body.split('|').collect();
            match parts[..] {
                ["dark", _, kind @ ("own" | "theme" | "filter")] => self.remember_dark(&web, kind),
                ["ready"] => {
                    let site = core::site(&web_url(&web)).unwrap_or_default();
                    let active = self.is_active(&web);
                    self.tab_by_web(&web, |t| {
                        // Not from the page that is being left.
                        if t.on == site {
                            t.ready = true;
                            t.cover = t.cover.filter(|_| active);
                        }
                    });
                }
                ["dirty", v] => {
                    self.tab_by_web(&web, |t| t.dirty = v == "1");
                }
                ["ended"] => {
                    let id = self.tab_by_web(&web, |t| {
                        t.watched = Some(core::now());
                        t.id
                    });
                    self.st(|s| s.ended = id);
                    // Wait a little: a playlist or the video after an ad goes on by itself.
                    unsafe { self.performSelector_withObject_afterDelay(sel!(videoEnded:), None, 3.0) };
                }
                ["held"] => {
                    if self.is_active(&web) {
                        self.say("Another tab is playing. Press play to hear both");
                    }
                }
                ["media", id, playing, audible, allowed] => {
                    let frame = unsafe { m.frameInfo() };
                    let mut new_sound = false;
                    let speed = self.tab_by_web(&web, |t| {
                        new_sound = audible == "1" && !t.muted && !t.audible.contains(id);
                        if audible == "1" {
                            t.audible.insert(id.to_string());
                        } else {
                            t.audible.remove(id);
                        }
                        if playing == "1" {
                            // Playing again, perhaps because you went back.
                            t.watched = None;
                            t.media_frame = Some(frame.clone());
                        }
                        (t.speed, t.muted)
                    });
                    // Frames inside a page may not have heard that something is playing.
                    let tab = self.tab_by_web(&web, |t| t.id).unwrap_or(0);
                    if new_sound && allowed != "1" && self.busy_for(tab) {
                        self.eval(&web, "peakHold()", Some(&frame));
                    }
                    self.sound_changed(false);
                    if new_sound && !self.is_active(&web) {
                        web.removeFromSuperview(); // it plays on without being drawn
                    }
                    if let Some((speed, muted)) = speed.filter(|_| playing == "1") {
                        if speed != 1.0 {
                            self.eval(&web, &format!("peakSpeed({speed})"), Some(&frame));
                        }
                        if muted {
                            self.eval(&web, "peakMute(true)", Some(&frame));
                        }
                    }
                    self.refresh_soon();
                }
                _ => {}
            }
        }
    }

    // ---- Buttons and menus
    #[allow(non_snake_case)]
    impl Delegate {
        // "Download Linked File" and "Download Image" in the right-click menu.
        #[unsafe(method(_webView:contextMenuDidCreateDownload:))]
        fn context_download(&self, _w: &WKWebView, d: &WKDownload) {
            self.adopt_download(d);
        }

        #[unsafe(method(tick:))]
        fn tick_(&self, _t: &NSTimer) {
            self.tick();
        }
        #[unsafe(method(checkSleep:))]
        fn check_sleep(&self, _s: Option<&AnyObject>) {
            self.manage_sleep();
        }
        #[unsafe(method(refreshUI:))]
        fn refresh_(&self, _s: Option<&AnyObject>) {
            self.refresh();
        }
        #[unsafe(method(adjustMenu:))]
        fn adjust_menu(&self, menu: &NSMenu) {
            let mut kept = vec![];
            for item in menu.itemArray().to_vec() {
                let id = item.identifier().map(|i| i.to_string()).unwrap_or_default();
                let title = match id.strip_prefix("WKMenuItemIdentifierOpen") {
                    Some("LinkInNewWindow") => "Open Link in New Tab",
                    Some("ImageInNewWindow") => "Open Image in New Tab",
                    Some("MediaInNewWindow") => "Open Video in New Tab",
                    Some("FrameInNewWindow") => "Open Frame in New Tab",
                    _ => continue,
                };
                kept.push((item.clone(), item.target(), item.action()));
                item.setTitle(&ns(title));
                unsafe {
                    item.setTarget(Some(self));
                    item.setAction(Some(sel!(openBehind:)));
                }
            }
            self.st(|s| s.menu_items = kept);
        }
        #[unsafe(method(openBehind:))]
        fn open_behind(&self, item: &NSMenuItem) {
            let was = self.st(|s| {
                s.behind = Some(Instant::now());
                s.menu_items.iter().find(|(i, ..)| std::ptr::eq(Retained::as_ptr(i), item)).cloned()
            });
            if let Some((_, target, Some(action))) = was {
                let app = NSApplication::sharedApplication(self.mtm());
                unsafe { app.sendAction_to_from(action, target.as_deref(), Some(item)) };
            }
        }
        #[unsafe(method(showCommand:))]
        fn showCommand(&self, _s: Option<&AnyObject>) {
            self.toggle_command();
        }
        #[unsafe(method(commandEntered:))]
        fn commandEntered(&self, _s: Option<&AnyObject>) {
            let n = self.st(|s| s.extra.command.as_ref().map(|c| c.chosen));
            if let Some(n) = n {
                self.command_run(n);
            }
        }
        #[unsafe(method(toggleFocus:))]
        fn toggleFocus(&self, _s: Option<&AnyObject>) {
            let on = self.st(|s| {
                s.extra.focus = !s.extra.focus;
                s.extra.focus_out = false;
                s.extra.focus
            });
            self.layout();
            if on {
                self.say("Move the pointer to the top edge for the toolbar. ⇧⌘F ends focus mode");
            }
        }
        #[unsafe(method(hideFocusBar:))]
        fn hideFocusBar(&self, _s: Option<&AnyObject>) {
            self.hide_focus_bar();
        }
        #[unsafe(method(toggleSplit:))]
        fn toggleSplit(&self, _s: Option<&AnyObject>) {
            self.toggle_split();
        }
        #[unsafe(method(toggleMini:))]
        fn toggleMini(&self, _s: Option<&AnyObject>) {
            self.toggle_mini();
        }
        #[unsafe(method(highlight:))]
        fn highlight(&self, _s: Option<&AnyObject>) {
            self.highlight_text();
        }
        #[unsafe(method(showNotes:))]
        fn showNotes(&self, _s: Option<&AnyObject>) {
            self.open_tab(core::NOTES, false, false);
        }
        #[unsafe(method(saveArticle:))]
        fn saveArticle(&self, _s: Option<&AnyObject>) {
            self.save_article();
        }
        #[unsafe(method(showReading:))]
        fn showReading(&self, _s: Option<&AnyObject>) {
            self.open_tab(core::READING, false, false);
        }
        #[unsafe(method(citeBibtex:))]
        fn citeBibtex(&self, _s: Option<&AnyObject>) {
            self.cite(true);
        }
        #[unsafe(method(citeApa:))]
        fn citeApa(&self, _s: Option<&AnyObject>) {
            self.cite(false);
        }
        #[unsafe(method(showPasswords:))]
        fn showPasswords(&self, _s: Option<&AnyObject>) {
            self.open_tab(core::PASSWORDS, false, false);
        }
        #[unsafe(method(fillFrom:))]
        fn fillFrom(&self, item: &NSMenuItem) {
            self.fill_with(item.tag() as u64);
        }
        #[unsafe(method(unlockTick:))]
        fn unlockTick(&self, _s: Option<&AnyObject>) {
            self.unlock_tick();
        }
        #[unsafe(method(forgetCopied:))]
        fn forgetCopied(&self, _s: Option<&AnyObject>) {
            self.forget_copied();
        }
        #[unsafe(method(backUpNow:))]
        fn backUpNow(&self, _s: Option<&AnyObject>) {
            self.back_up(true);
        }
        #[unsafe(method(restoreBackup:))]
        fn restoreBackup(&self, _s: Option<&AnyObject>) {
            self.restore_backup();
        }
        #[unsafe(method(windowWillClose:))]
        fn window_will_close(&self, n: &NSNotification) {
            self.mini_closed(n);
        }
        #[unsafe(method(videoEnded:))]
        fn video_ended(&self, _s: Option<&AnyObject>) {
            let Some(id) = self.st(|s| s.ended.take()) else { return };
            let quiet = self.st(|s| s.settings.queue && !s.tabs.iter().any(|t| !t.muted && !t.audible.is_empty()));
            if quiet {
                self.play_next(id);
            }
        }
        #[unsafe(method(playNext:))]
        fn playNext(&self, _s: Option<&AnyObject>) {
            let now = self.st(|s| s.tabs.iter().find(|t| !t.audible.is_empty()).map_or(s.active, |t| t.id));
            if !self.play_next(now) {
                self.say("Nothing is waiting to play");
            }
        }
        #[unsafe(method(toggleOneSound:))]
        fn toggleOneSound(&self, _s: Option<&AnyObject>) {
            self.change(|s| s.one_sound = !s.one_sound);
            self.sound_changed(true);
        }
        #[unsafe(method(hideStack:))]
        fn hide_stack(&self, _s: Option<&AnyObject>) {
            if self.st(|s| !s.stack_keep && s.open_stack.take().is_some()) {
                self.refresh_soon();
            }
        }
        #[unsafe(method(progressTick:))]
        fn progress_tick(&self, _s: Option<&AnyObject>) {
            self.st(|s| s.progress_queued = false);
            self.refresh_soon();
        }
        #[unsafe(method(addressFocused:))]
        fn address_focused(&self, field: &NSTextField) {
            if let Some(editor) = field.currentEditor() {
                let url = self.active_tab(|t| core::lasting(&t.url)).unwrap_or_default();
                let hidden = url == core::START || url.starts_with("about:");
                editor.setString(&ns(if hidden { "" } else { &url }));
                unsafe { editor.selectAll(None) };
            }
            self.refresh_soon();
        }
        #[unsafe(method(showSettings:))]
        fn showSettings(&self, _s: Option<&AnyObject>) {
            let open = self.st(|s| s.tabs.iter().find(|t| t.url == core::SETTINGS).map(|t| t.id));
            match open {
                Some(id) => self.select(id),
                None => self.open_tab(core::SETTINGS, false, false),
            }
        }
        #[unsafe(method(toggleStack:))]
        fn toggleStack(&self, _s: Option<&AnyObject>) {
            self.change(|s| s.stack = !s.stack);
        }
        #[unsafe(method(newTab:))]
        fn newTab(&self, _s: Option<&AnyObject>) {
            self.open_tab(core::START, false, false);
        }
        #[unsafe(method(newPrivateTab:))]
        fn newPrivateTab(&self, _s: Option<&AnyObject>) {
            self.open_tab(core::START, true, false);
        }
        #[unsafe(method(reopenTab:))]
        fn reopenTab(&self, _s: Option<&AnyObject>) {
            if let Some(url) = self.st(|s| s.closed.pop()) {
                self.open_tab(&url, false, false);
            }
        }
        #[unsafe(method(openLocation:))]
        fn openLocation(&self, _s: Option<&AnyObject>) {
            self.focus_address();
        }
        #[unsafe(method(closeTab:))]
        fn closeTab(&self, _s: Option<&AnyObject>) {
            let id = self.st(|s| s.active);
            self.close(id);
        }
        #[unsafe(method(gotoTab:))]
        fn gotoTab(&self, item: &NSMenuItem) {
            let n = item.tag() as usize;
            let id = self.st(|s| {
                let mut first = s.tabs.iter().filter(|t| t.parent.is_none());
                if n == 9 { first.next_back() } else { first.nth(n - 1) }.map(|t| t.id)
            });
            if let Some(id) = id {
                self.select(id);
            }
        }
        #[unsafe(method(nextTab:))]
        fn nextTab(&self, _s: Option<&AnyObject>) {
            self.step(1);
        }
        #[unsafe(method(prevTab:))]
        fn prevTab(&self, _s: Option<&AnyObject>) {
            self.step(-1);
        }
        #[unsafe(method(sleepOthers:))]
        fn sleepOthers(&self, _s: Option<&AnyObject>) {
            let ids = self.st(|s| {
                let a = s.active;
                s.tabs.iter().filter(|t| t.id != a && !t.protected()).map(|t| t.id).collect::<Vec<_>>()
            });
            for id in ids {
                self.sleep_tab(id);
            }
            self.measure();
        }
        #[unsafe(method(toggleKeepAwake:))]
        fn toggleKeepAwake(&self, _s: Option<&AnyObject>) {
            self.active_tab(|t| t.keep_awake = !t.keep_awake);
        }
        #[unsafe(method(pageBack:))]
        fn pageBack(&self, _s: Option<&AnyObject>) {
            if let Some(w) = self.active_web() {
                unsafe { w.goBack() };
            }
        }
        #[unsafe(method(pageForward:))]
        fn pageForward(&self, _s: Option<&AnyObject>) {
            if let Some(w) = self.active_web() {
                unsafe { w.goForward() };
            }
        }
        #[unsafe(method(reloadPage:))]
        fn reloadPage(&self, _s: Option<&AnyObject>) {
            self.reload();
        }
        #[unsafe(method(reloadOrStop:))]
        fn reloadOrStop(&self, _s: Option<&AnyObject>) {
            match self.active_web() {
                Some(w) if self.active_tab(|t| t.loading) == Some(true) => {
                    unsafe { w.stopLoading() };
                    self.active_tab(|t| t.loading = false);
                    self.uncover();
                }
                _ => self.reload(),
            }
        }
        #[unsafe(method(addressEntered:))]
        fn addressEntered(&self, _s: Option<&AnyObject>) {
            let text = self.ui().address.stringValue().to_string();
            let url = core::resolve(&text, self.st(|s| s.settings.google));
            let private = self.active_tab(|t| {
                t.trail = None;
                t.private
            });
            let (id, url) = self.st(|s| {
                let url = s.habits.proper(&url);
                if private == Some(false) {
                    s.habits.typed(&url);
                }
                s.typed_len = 0;
                (s.active, url)
            });
            self.focus_page();
            self.go(id, &url);
        }
        #[unsafe(method(toggleBookmark:))]
        fn toggleBookmark(&self, _s: Option<&AnyObject>) {
            let Some((url, title)) = self.active_tab(|t| (core::lasting(&t.url), t.title.clone())) else { return };
            if !core::is_web(&url) {
                return;
            }
            let (list, added) = self.st(|s| {
                let before = s.bookmarks.len();
                s.bookmarks.retain(|b| b.url != url);
                let added = s.bookmarks.len() == before;
                if added {
                    s.bookmarks.push(Page::new(&url, &title));
                }
                (s.bookmarks.clone(), added)
            });
            core::save(&self.file("bookmarks.json"), &list);
            self.say(if added { "Bookmarked" } else { "Bookmark removed" });
        }
        #[unsafe(method(showBookmarks:))]
        fn showBookmarks(&self, _s: Option<&AnyObject>) {
            self.open_tab(core::BOOKMARKS, false, false);
        }
        #[unsafe(method(showHistory:))]
        fn showHistory(&self, _s: Option<&AnyObject>) {
            self.open_tab(core::HISTORY, false, false);
        }
        #[unsafe(method(speedTest:))]
        fn speedTest(&self, _s: Option<&AnyObject>) {
            self.open_tab(core::SPEEDTEST, false, false);
        }
        #[unsafe(method(clearData:))]
        fn clearData(&self, _s: Option<&AnyObject>) {
            self.clear_data();
        }
        #[unsafe(method(toggleReader:))]
        fn toggleReader(&self, _s: Option<&AnyObject>) {
            self.reader();
        }
        #[unsafe(method(toggleDark:))]
        fn toggleDark(&self, _s: Option<&AnyObject>) {
            let on = self.change(|s| {
                s.dark = !s.dark;
                s.dark
            });
            self.apply_appearance();
            self.install_scripts();
            let webs: Vec<_> = self.st(|s| s.tabs.iter().filter_map(|t| t.web.clone()).collect());
            for w in webs {
                self.eval(&w, &format!("globalThis.peakDark&&peakDark({on})"), None);
            }
            self.say(if on { "Dark mode is on for all websites" } else { "Dark mode is off" });
        }
        #[unsafe(method(toggleSiteDark:))]
        fn toggleSiteDark(&self, _s: Option<&AnyObject>) {
            if let Some(site) = self.active_site() {
                self.change(|s| flip(&mut s.dark_off, site));
                self.install_scripts();
                self.reload();
            }
        }
        #[unsafe(method(toggleCleanLinks:))]
        fn toggleCleanLinks(&self, _s: Option<&AnyObject>) {
            self.change(|s| s.clean_links = !s.clean_links);
        }
        #[unsafe(method(toggleCookies:))]
        fn toggleCookies(&self, _s: Option<&AnyObject>) {
            self.change(|s| s.refuse_cookies = !s.refuse_cookies);
            self.install_scripts();
        }
        #[unsafe(method(setTheme:))]
        fn setTheme(&self, item: &NSMenuItem) {
            let v = item.tag() as u8;
            self.change(|s| s.theme = v);
        }
        #[unsafe(method(motionTick:))]
        fn motionTick(&self, _s: Option<&AnyObject>) {
            self.st(|s| s.extra.moving = false);
            self.refresh();
        }
        #[unsafe(method(swipeDone:))]
        fn swipeDone(&self, _s: Option<&AnyObject>) {
            self.swipe_done();
        }
        #[unsafe(method(coverTick:))]
        fn coverTick(&self, _s: Option<&AnyObject>) {
            self.st(|s| s.extra.cover_queued = false);
            self.cover_tick();
        }
        #[unsafe(method(thumbTick:))]
        fn thumbTick(&self, _s: Option<&AnyObject>) {
            self.thumb_tick();
        }
        #[unsafe(method(askName:))]
        fn askName(&self, _s: Option<&AnyObject>) {
            self.ask_name();
        }
        #[unsafe(method(showTour:))]
        fn showTour(&self, _s: Option<&AnyObject>) {
            self.change(|s| s.toured = true);
            self.open_tab(core::TOUR, false, false);
        }
        #[unsafe(method(playClimb:))]
        fn playClimb(&self, _s: Option<&AnyObject>) {
            self.open_tab(core::CLIMB, false, false);
        }
        #[unsafe(method(setLists:))]
        fn setLists(&self, item: &NSMenuItem) {
            let v = item.tag() as u8;
            self.change(|s| s.lists = v);
            self.use_big_list(false);
        }
        #[unsafe(method(updateLists:))]
        fn updateLists(&self, _s: Option<&AnyObject>) {
            self.use_big_list(true);
        }
        #[unsafe(method(toggleLightVideo:))]
        fn toggleLightVideo(&self, _s: Option<&AnyObject>) {
            let on = self.change(|s| {
                s.light_video = !s.light_video;
                s.light_video
            });
            self.install_scripts();
            self.say(if on { "YouTube videos open in the light player" } else { "YouTube videos open on the full site" });
        }
        #[unsafe(method(fullVideo:))]
        fn fullVideo(&self, _s: Option<&AnyObject>) {
            self.switch_player();
        }
        #[unsafe(method(zapElement:))]
        fn zapElement(&self, _s: Option<&AnyObject>) {
            if let Some(w) = self.active_web() {
                self.focus_page();
                self.eval(&w, "globalThis.peakZap&&peakZap()", None);
                self.say("Click the part to hide. Esc cancels");
            }
        }
        #[unsafe(method(blastPage:))]
        fn blastPage(&self, _s: Option<&AnyObject>) {
            if let Some(w) = self.active_web() {
                self.focus_page();
                self.eval(&w, "globalThis.peakBlast&&peakBlast()", None);
            }
        }
        #[unsafe(method(unzapSite:))]
        fn unzapSite(&self, _s: Option<&AnyObject>) {
            let (Some(site), Some(w)) = (self.active_site(), self.active_web()) else { return };
            self.change(|s| s.zapped.remove(&site));
            self.install_scripts();
            self.eval(&w, "globalThis.peakUnzap&&peakUnzap()", None);
        }
        #[unsafe(method(togglePin:))]
        fn togglePin(&self, _s: Option<&AnyObject>) {
            self.st(|s| {
                let id = s.front();
                if let Some(t) = s.tabs.iter_mut().find(|t| t.id == id) {
                    t.pinned = !t.pinned;
                }
                s.arrange();
            });
            self.refresh_soon();
        }
        #[unsafe(method(toggleMute:))]
        fn toggleMute(&self, _s: Option<&AnyObject>) {
            let info = self.active_tab(|t| {
                t.muted = !t.muted;
                (t.muted, t.web.clone(), t.media_frame.clone())
            });
            let Some((on, Some(web), frame)) = info else { return };
            let js = format!("globalThis.peakMute&&peakMute({on})");
            self.eval(&web, &js, None);
            if let Some(f) = frame.filter(|f| !unsafe { f.isMainFrame() }) {
                self.eval(&web, &js, Some(&f));
            }
            self.sound_changed(false);
            self.refresh_soon();
        }
        #[unsafe(method(moveTabLeft:))]
        fn moveTabLeft(&self, _s: Option<&AnyObject>) {
            self.shift(-1);
        }
        #[unsafe(method(moveTabRight:))]
        fn moveTabRight(&self, _s: Option<&AnyObject>) {
            self.shift(1);
        }
        #[unsafe(method(closeOthers:))]
        fn closeOthers(&self, _s: Option<&AnyObject>) {
            let ids = self.st(|s| {
                let a = s.front();
                let pinned: Vec<u64> = s.tabs.iter().filter(|t| t.pinned).map(|t| t.id).collect();
                // Stacked tabs first, so none move up while their stack closes.
                s.tabs
                    .iter()
                    .rev()
                    .filter(|t| t.stack() != a && !pinned.contains(&t.stack()))
                    .map(|t| t.id)
                    .collect::<Vec<_>>()
            });
            for id in ids {
                self.close(id);
            }
        }
        #[unsafe(method(copyLink:))]
        fn copyLink(&self, _s: Option<&AnyObject>) {
            let Some(url) = self.active_tab(|t| t.url.clone()).filter(|u| core::is_web(u)) else { return };
            let url = core::full_video(&url).or_else(|| core::clean_link(&url)).unwrap_or(url);
            let board = NSPasteboard::generalPasteboard();
            board.clearContents();
            board.setString_forType(&ns(&url), unsafe { NSPasteboardTypeString });
            self.say("Link copied");
        }
        #[unsafe(method(saveWorkspace:))]
        fn saveWorkspace(&self, _s: Option<&AnyObject>) {
            self.save_workspace();
        }
        #[unsafe(method(openWorkspace:))]
        fn openWorkspace(&self, item: &NSMenuItem) {
            let n = item.tag() as usize;
            let Some(w) = self.st(|s| s.workspaces.get(n).cloned()) else { return };
            let ids = self.add_pages(&w.tabs);
            if let Some(id) = ids.first() {
                self.select(*id);
            }
        }
        #[unsafe(method(deleteWorkspace:))]
        fn deleteWorkspace(&self, item: &NSMenuItem) {
            let n = item.tag() as usize;
            let Some(name) = self.st(|s| s.workspaces.get(n).map(|w| w.name.clone())) else { return };
            let text = "Open tabs are not affected.";
            if self.dialog(&format!("Delete the workspace “{name}”?"), text, &["Delete", "Cancel"], None) == 0 {
                self.st(|s| s.workspaces.remove(n));
                self.workspaces_changed();
            }
        }
        #[unsafe(method(importBookmarks:))]
        fn importBookmarks(&self, _s: Option<&AnyObject>) {
            self.import_bookmarks();
        }
        #[unsafe(method(toggleLite:))]
        fn toggleLite(&self, _s: Option<&AnyObject>) {
            self.change(|s| s.lite = !s.lite);
            if self.st(|s| s.settings.lite && s.lite_list.is_none()) {
                self.compile_lite();
            }
            self.apply_rules();
            // Autoplay is fixed when a page is created, so rebuild them.
            let (active, ids) = self.st(|s| {
                let ids = s.tabs.iter().filter(|t| t.id == s.active || !t.protected()).map(|t| t.id);
                (s.active, ids.collect::<Vec<_>>())
            });
            for id in ids {
                self.sleep_tab(id);
            }
            self.select(active);
        }
        #[unsafe(method(toggleAds:))]
        fn toggleAds(&self, _s: Option<&AnyObject>) {
            self.change(|s| s.ads_blocked = !s.ads_blocked);
            self.install_scripts();
            self.apply_rules();
            self.reload();
        }
        #[unsafe(method(toggleSiteAds:))]
        fn toggleSiteAds(&self, _s: Option<&AnyObject>) {
            if let Some(site) = self.active_site() {
                self.change(|s| flip(&mut s.ads_off, site));
                self.install_scripts();
                self.use_ads(true);
            }
        }
        #[unsafe(method(toggleSiteJS:))]
        fn toggleSiteJS(&self, _s: Option<&AnyObject>) {
            if let Some(site) = self.active_site() {
                self.change(|s| flip(&mut s.js_off, site));
                self.reload();
            }
        }
        #[unsafe(method(setSleepAfter:))]
        fn setSleepAfter(&self, item: &NSMenuItem) {
            let v = item.tag() as u64;
            self.change(|s| s.sleep_secs = v);
        }
        #[unsafe(method(setLiveLimit:))]
        fn setLiveLimit(&self, item: &NSMenuItem) {
            let v = item.tag() as usize;
            self.change(|s| s.live_limit = v);
            self.manage_sleep();
        }
        #[unsafe(method(setSearch:))]
        fn setSearch(&self, item: &NSMenuItem) {
            let google = item.tag() == 1;
            self.change(|s| s.google = google);
        }
        #[unsafe(method(setSpeed:))]
        fn setSpeed(&self, item: &NSMenuItem) {
            self.speed(item.tag() as f64 / 100.0);
        }
        #[unsafe(method(faster:))]
        fn faster(&self, _s: Option<&AnyObject>) {
            let now = self.active_tab(|t| t.speed).unwrap_or(1.0);
            self.speed(SPEEDS.into_iter().find(|v| *v > now).unwrap_or(3.0));
        }
        #[unsafe(method(slower:))]
        fn slower(&self, _s: Option<&AnyObject>) {
            let now = self.active_tab(|t| t.speed).unwrap_or(1.0);
            self.speed(SPEEDS.into_iter().rev().find(|v| *v < now).unwrap_or(0.75));
        }
        #[unsafe(method(cycleSpeed:))]
        fn cycleSpeed(&self, _s: Option<&AnyObject>) {
            let now = self.active_tab(|t| t.speed).unwrap_or(1.0);
            self.speed([1.25, 1.5, 2.0].into_iter().find(|v| *v > now).unwrap_or(1.0));
        }
        #[unsafe(method(zoomIn:))]
        fn zoomIn(&self, _s: Option<&AnyObject>) {
            self.zoom(1.1);
        }
        #[unsafe(method(zoomOut:))]
        fn zoomOut(&self, _s: Option<&AnyObject>) {
            self.zoom(1.0 / 1.1);
        }
        #[unsafe(method(zoomReset:))]
        fn zoomReset(&self, _s: Option<&AnyObject>) {
            self.zoom(0.0);
        }
        #[unsafe(method(showFind:))]
        fn showFind(&self, _s: Option<&AnyObject>) {
            self.st(|s| s.finding = true);
            self.layout();
            self.ui().window.makeFirstResponder(Some(&self.ui().find_field));
        }
        #[unsafe(method(closeFind:))]
        fn closeFind(&self, _s: Option<&AnyObject>) {
            self.hide_find();
        }
        #[unsafe(method(findNext:))]
        fn findNext(&self, _s: Option<&AnyObject>) {
            self.find(false);
        }
        #[unsafe(method(findPrev:))]
        fn findPrev(&self, _s: Option<&AnyObject>) {
            self.find(true);
        }
        #[unsafe(method(printPage:))]
        fn printPage(&self, _s: Option<&AnyObject>) {
            let Some(w) = self.active_web() else { return };
            unsafe {
                let op = w.printOperationWithPrintInfo(&NSPrintInfo::sharedPrintInfo());
                // WebKit prints blank pages unless the print view has a size.
                if let Some(v) = op.view() {
                    v.setFrame(w.bounds());
                }
                op.runOperationModalForWindow_delegate_didRunSelector_contextInfo(
                    &self.ui().window,
                    None,
                    None,
                    std::ptr::null_mut(),
                );
            }
        }
        #[unsafe(method(showDownloads:))]
        fn showDownloads(&self, _s: Option<&AnyObject>) {
            self.open_own(core::DOWNLOADS);
        }
        #[unsafe(method(leaveNow:))]
        fn leaveNow(&self, _s: Option<&AnyObject>) {
            self.leave();
        }
        #[unsafe(method(showPast:))]
        fn showPast(&self, _s: Option<&AnyObject>) {
            self.open_own(core::PAST);
        }
        #[unsafe(method(showMountain:))]
        fn showMountain(&self, _s: Option<&AnyObject>) {
            self.open_own(core::MOUNTAIN);
        }
        #[unsafe(method(editBlockList:))]
        fn editBlockList(&self, _s: Option<&AnyObject>) {
            let path = self.file("blocklist.txt");
            if !path.exists() {
                let _ = std::fs::write(
                    &path,
                    "# One site per line, for example:\n# annoying-ads.com\n# Save, then choose Tools > Reload My Blocked Sites.\n",
                );
            }
            open_path(&path);
        }
        #[unsafe(method(reloadBlockList:))]
        fn reloadBlockList(&self, _s: Option<&AnyObject>) {
            self.use_ads(true);
        }
    }
);

/// Runs a menu command.
macro_rules! menu {
    ($me:ident, $name:ident:) => {{
        let _: () = unsafe { msg_send![$me, $name: None::<&AnyObject>] };
    }};
}

enum After {
    Nothing,
    Background(String),
    /// Open in front, in the stack of the current tab.
    Under(String),
    /// A control on the settings page.
    Setting(String),
    /// Show on a card over the page.
    Peek(String),
    OtherApp(String),
    /// Load this address in place of the one that was asked for.
    Instead(String),
    /// Open this small YouTube player. True when its address was typed.
    Player(String, bool),
}

impl State {
    /// The tab in the tab bar that the current tab belongs to.
    fn front(&self) -> u64 {
        self.tabs.iter().find(|t| t.id == self.active).map_or(0, |t| t.stack())
    }
    /// Pinned tabs first, and every stack together.
    fn arrange(&mut self) {
        let all: Vec<u64> = self.tabs.iter().map(|t| t.id).collect();
        for t in &mut self.tabs {
            t.parent = t.parent.filter(|p| all.contains(p));
        }
        let now: Vec<_> = self.tabs.iter().map(|t| (t.id, t.parent, t.pinned)).collect();
        let order = core::stack_order(&now);
        self.tabs.sort_by_key(|t| order.iter().position(|id| *id == t.id).unwrap_or(usize::MAX));
    }
    /// Puts a tab of the tab bar at another position there.
    fn move_front(&mut self, id: u64, to: usize) {
        let mut first: Vec<u64> = self.tabs.iter().filter(|t| t.parent.is_none()).map(|t| t.id).collect();
        let Some(from) = first.iter().position(|x| *x == id).filter(|f| *f != to && to < first.len()) else { return };
        let moved = first.remove(from);
        first.insert(to, moved);
        self.tabs.sort_by_key(|t| first.iter().position(|x| *x == t.stack()).unwrap_or(usize::MAX));
        self.arrange();
    }
}

impl Tab {
    /// The first tab of this tab's stack, which can be itself.
    fn stack(&self) -> u64 {
        self.parent.unwrap_or(self.id)
    }
    fn page(&self) -> Page {
        Page { url: self.url.clone(), title: self.title.clone(), time: 0, pinned: self.pinned, nested: self.parent.is_some() }
    }
    fn protected(&self) -> bool {
        self.keep_awake || self.dirty || !self.audible.is_empty()
    }
}

// ------------------------------------------------- small helpers

fn ns(s: &str) -> Retained<NSString> {
    NSString::from_str(s)
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w.max(0.0), h.max(0.0)))
}

fn home() -> PathBuf {
    PathBuf::from(NSHomeDirectory().to_string())
}

fn file_name(p: &std::path::Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn open_path(p: &std::path::Path) {
    NSWorkspace::sharedWorkspace().openURL(&NSURL::fileURLWithPath(&ns(&p.to_string_lossy())));
}

fn web_url(w: &WKWebView) -> String {
    unsafe { w.URL() }.and_then(|u| u.absoluteString()).map(|s| s.to_string()).unwrap_or_default()
}

fn frame_host(f: &WKFrameInfo) -> String {
    let host = unsafe { f.securityOrigin().host() }.to_string();
    if host.is_empty() { "This page".into() } else { host }
}

fn flip(set: &mut BTreeSet<String>, v: String) {
    if !set.remove(&v) {
        set.insert(v);
    }
}

fn responds(o: &NSObject, s: Sel) -> bool {
    o.respondsToSelector(s)
}

/// Memory as Activity Monitor counts it.
fn footprint(pid: i32) -> u64 {
    let mut info: libc::rusage_info_v2 = unsafe { std::mem::zeroed() };
    let r = unsafe { libc::proc_pid_rusage(pid, libc::RUSAGE_INFO_V2, (&raw mut info).cast()) };
    if r == 0 { info.ri_phys_footprint } else { 0 }
}

// ------------------------------------------------- behaviour

impl Delegate {
    fn new(mtm: MainThreadMarker, dir: PathBuf) -> Retained<Self> {
        let this = mtm.alloc::<Self>().set_ivars(App {
            dir,
            st: RefCell::new(State { next_id: 1, ..Default::default() }),
            ui: OnceCell::new(),
            workspace_menu: OnceCell::new(),
        });
        unsafe { msg_send![super(this), init] }
    }

    fn st<R>(&self, f: impl FnOnce(&mut State) -> R) -> R {
        f(&mut self.ivars().st.borrow_mut())
    }
    fn ui(&self) -> &Ui {
        self.ivars().ui.get().expect("window is built at launch")
    }
    fn file(&self, name: &str) -> PathBuf {
        self.ivars().dir.join(name)
    }
    fn tab_by_web<R>(&self, web: &WKWebView, f: impl FnOnce(&mut Tab) -> R) -> Option<R> {
        self.st(|s| {
            s.tabs
                .iter_mut()
                .find(|t| t.web.as_ref().is_some_and(|w| std::ptr::eq(Retained::as_ptr(w), web)))
                .map(f)
        })
    }
    fn active_tab<R>(&self, f: impl FnOnce(&mut Tab) -> R) -> Option<R> {
        self.st(|s| {
            let id = s.active;
            s.tabs.iter_mut().find(|t| t.id == id).map(f)
        })
    }
    fn active_web(&self) -> Option<Retained<WKWebView>> {
        self.active_tab(|t| t.web.clone()).flatten()
    }
    fn active_site(&self) -> Option<String> {
        self.active_tab(|t| core::site(&t.url)).flatten()
    }
    fn is_active(&self, web: &WKWebView) -> bool {
        self.active_web().is_some_and(|w| std::ptr::eq(Retained::as_ptr(&w), web))
    }
    /// Changes a setting, saves it and redraws.
    fn change<R>(&self, f: impl FnOnce(&mut Settings) -> R) -> R {
        let (r, copy) = self.st(|s| (f(&mut s.settings), s.settings.clone()));
        core::save(&self.file("settings.json"), &copy);
        self.refresh_soon();
        r
    }

    // ---- start and quit

    fn build(&self) {
        let mtm = self.mtm();
        let (settings, bookmarks, history) = (
            core::load::<Settings>(&self.file("settings.json")),
            core::load::<Vec<Page>>(&self.file("bookmarks.json")),
            core::load::<Vec<Page>>(&self.file("history.json")),
        );
        let workspaces = core::load::<Vec<Workspace>>(&self.file("workspaces.json"));
        let me_habits = self.file("habits.json");
        self.st(|s| {
            s.workspaces = workspaces;
            s.settings = settings;
            s.bookmarks = bookmarks;
            s.history = history;
            s.habits = core::load(&me_habits);
            s.desk = Desk::load(me_habits.parent().unwrap_or(Path::new(".")), local_time());
            s.habits.begin(&s.history, local_time() as i64 - core::now() as i64);
        });
        if self.st(|s| s.settings.seen < 2) {
            // Version 2 turns dark websites on by itself, once.
            self.change(|s| {
                s.dark = true;
                s.seen = 2;
            });
        }
        let ui = self.make_ui(mtm);
        let _ = self.ivars().ui.set(ui);
        self.build_menu(mtm);
        self.apply_appearance();
        self.install_scripts();
        self.layout();
        self.ui().window.makeKeyAndOrderFront(None);
        #[allow(deprecated)]
        NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        // Opens the tabs as soon as the block list is there. Everything else can wait.
        self.use_ads(false);
        self.use_big_list(false);
        if self.st(|s| s.settings.lite) {
            self.compile_lite();
        }
        self.load_extras();
        let timer = unsafe {
            NSTimer::scheduledTimerWithTimeInterval_target_selector_userInfo_repeats(
                1.0,
                self,
                sel!(tick:),
                None,
                true,
            )
        };
        timer.setTolerance(0.4); // lets macOS group wake-ups, which saves battery
    }

    fn restore(&self) {
        if self.st(|s| std::mem::replace(&mut s.ready, true)) {
            return;
        }
        let saved = core::load::<Session>(&self.file("session.json"));
        let ids = self.add_pages(&saved.tabs);
        // Only the tab you were on loads. The others wake when you click them.
        match ids.get(saved.active).or(ids.last()) {
            Some(id) => self.select(*id),
            None => self.open_tab(core::START, false, false),
        }
        for url in self.st(|s| std::mem::take(&mut s.waiting_urls)) {
            self.open_tab(&url, false, false);
        }
    }

    fn save_all(&self) {
        if !self.st(|s| s.ready && !s.extra.restored) {
            return; // tabs are not restored yet, so don't overwrite them
        }
        let (session, history) = self.st(|s| {
            let peek = s.extra.peek;
            let keep: Vec<&Tab> =
                s.tabs.iter().filter(|t| !t.private && !t.url.starts_with("about:") && t.url != core::TOUR && Some(t.id) != peek).collect();
            let session = Session {
                active: keep.iter().position(|t| t.id == s.active).unwrap_or(0),
                tabs: keep
                    .iter()
                    .map(|t| {
                        let whole = keep.iter().any(|f| Some(f.id) == t.parent);
                        Page { nested: whole, ..t.page() }
                    })
                    .collect(),
            };
            let h = std::mem::take(&mut s.history_changed).then(|| (s.history.clone(), s.habits.clone()));
            (session, h)
        });
        let mut last = self.st(|s| s.session_saved);
        core::save_if_new(&self.file("session.json"), &session, &mut last);
        self.st(|s| s.session_saved = last);
        if let Some((h, habits)) = history {
            core::save(&self.file("history.json"), &h);
            core::save(&self.file("habits.json"), &habits);
        }
        self.st(|s| s.desk.save());
    }

    // ---- tabs

    fn make_web(&self, private: bool, given: Option<&WKWebViewConfiguration>) -> Retained<WKWebView> {
        let mtm = self.mtm();
        let ui = self.ui();
        let lite = self.st(|s| s.settings.lite);
        unsafe {
            let config = match given {
                Some(c) => c.retain(),
                None => {
                    let c = WKWebViewConfiguration::new(mtm);
                    c.setUserContentController(&ui.controller);
                    c.setURLSchemeHandler_forURLScheme(Some(ProtocolObject::from_ref(self)), &ns("peak"));
                    c.setApplicationNameForUserAgent(Some(&ui.user_agent));
                    if private {
                        let store = self.st(|s| s.private_store.clone());
                        let store = store.unwrap_or_else(|| WKWebsiteDataStore::nonPersistentDataStore(mtm));
                        c.setWebsiteDataStore(&store);
                        self.st(|s| s.private_store = Some(store));
                    }
                    let p = c.preferences();
                    p.setJavaScriptCanOpenWindowsAutomatically(false);
                    if responds(&p, sel!(setElementFullscreenEnabled:)) {
                        p.setElementFullscreenEnabled(true); // full screen video, macOS 12.3+
                    }
                    c.setMediaTypesRequiringUserActionForPlayback(if lite {
                        WKAudiovisualMediaTypes::All
                    } else {
                        WKAudiovisualMediaTypes::None
                    });
                    c
                }
            };
            let web: Retained<PageView> =
                msg_send![PageView::alloc(mtm), initWithFrame: ui.page.bounds(), configuration: &*config];
            let web = web.into_super();
            web.setNavigationDelegate(Some(ProtocolObject::from_ref(self)));
            web.setUIDelegate(Some(ProtocolObject::from_ref(self)));
            web.setAllowsBackForwardNavigationGestures(true);
            // Until there is a page, the window's colour shows instead of white.
            see_through(&web, true);
            web.setAllowsMagnification(true);
            web.setAutoresizingMask(
                NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
            );
            web
        }
    }

    fn push_tab(&self, url: &str, private: bool, web: Option<Retained<WKWebView>>) -> u64 {
        self.st(|s| {
            let id = s.next_id;
            s.next_id += 1;
            s.tabs.push(Tab {
                id,
                web,
                state: None,
                url: url.into(),
                title: String::new(),
                private,
                parent: None,
                opener: None,
                popup: false,
                error: false,
                dirty: false,
                keep_awake: false,
                pinned: false,
                muted: false,
                full_video: false,
                queued: false,
                watched: None,
                laddered: false,
                login: None,
                cleaned: String::new(),
                trail: core::trail_for_new(&s.clicked, url),
                loading: false,
                on: String::new(),
                again: false,
                cover: None,
                ready: false,
                used: Instant::now(),
                zoom: 1.0,
                speed: 1.0,
                crashes: 0,
                audible: BTreeSet::new(),
                media_frame: None,
            });
            id
        })
    }

    fn open_tab(&self, url: &str, private: bool, background: bool) {
        let id = self.push_tab(url, private, None);
        if background {
            // Past the limit, background tabs wait and load when first opened.
            let room = self.st(|s| s.tabs.iter().filter(|t| t.web.is_some()).count() < s.settings.live_limit);
            if room {
                self.wake(id);
            }
            self.refresh_soon();
        } else {
            self.select(id);
            if url == core::START {
                self.focus_address();
            }
        }
    }

    /// Adds saved tabs, with their stacks. They load when they are first opened.
    fn add_pages(&self, pages: &[Page]) -> Vec<u64> {
        let mut first = None;
        let mut ids = vec![];
        for p in pages {
            let id = self.push_tab(&p.url.replacen("pankh://", "peak://", 1), false, None);
            let parent = first.filter(|_| p.nested);
            if parent.is_none() {
                first = Some(id);
            }
            self.st(|s| {
                if let Some(t) = s.tabs.last_mut() {
                    t.title = p.title.clone();
                    t.pinned = p.pinned && parent.is_none();
                    t.parent = parent;
                }
            });
            ids.push(id);
        }
        self.st(State::arrange);
        ids
    }

    /// Puts a tab in the stack that `under` is in.
    fn nest(&self, id: u64, under: u64) {
        self.st(|s| {
            if !s.settings.stack {
                return;
            }
            // A link on the peek card belongs to the tab behind it.
            let under = if s.extra.peek == Some(under) { s.active } else { under };
            let Some(top) = s.tabs.iter().find(|t| t.id == under).map(|t| t.stack()) else { return };
            if let Some(t) = s.tabs.iter_mut().find(|t| t.id == id && id != top) {
                t.parent = Some(top);
            }
            s.arrange();
        });
    }

    fn found_accounts(&self, web: &WKWebView, json: &str) {
        let gmail = web_url(web).starts_with("https://mail.google.com/");
        let private = self.tab_by_web(web, |t| t.private).unwrap_or(true);
        let list = core::parse_accounts(json);
        if !gmail || private || list.is_empty() {
            return;
        }
        if self.st(|s| s.settings.accounts != list) {
            self.change(|s| s.accounts = list);
        }
        self.add_ladder(web);
    }

    /// Puts your other Google accounts under a Google app, asleep.
    fn add_ladder(&self, web: &WKWebView) {
        let Some((base, now)) = core::google_app(&web_url(web)) else { return };
        let accounts = self.st(|s| if s.settings.ladder { s.settings.accounts.clone() } else { vec![] });
        if accounts.len() < 2 {
            return;
        }
        let Some((id, top)) = self.tab_by_web(web, |t| {
            let first = !t.private && !std::mem::replace(&mut t.laddered, true);
            first.then(|| (t.id, t.stack()))
        }).flatten() else {
            return;
        };
        for (n, email) in accounts {
            let have = n == now
                || self.st(|s| {
                    let same = |u: &str| core::google_app(u).is_some_and(|(b, m)| b == base && m == n);
                    s.tabs.iter().any(|t| t.stack() == top && same(&t.url))
                });
            if have {
                continue;
            }
            let new = self.push_tab(&format!("{base}u/{n}/"), false, None);
            self.st(|s| {
                if let Some(t) = s.tabs.last_mut() {
                    t.title = email;
                    t.laddered = true; // it is already on a ladder
                    t.parent = Some(top);
                }
                s.arrange();
            });
            debug_assert_ne!(new, id);
        }
        self.refresh_soon();
    }

    /// Opens a link in the stack of the tab it was clicked in.
    fn open_under(&self, web: &WKWebView, url: &str, background: bool) {
        let Some((from, private)) = self.tab_by_web(web, |t| (t.id, t.private)) else { return };
        let (queue, light) = self.st(|s| (s.settings.queue && background, s.settings.light_video));
        let player = core::light_video(url).filter(|_| light);
        let url = player.as_deref().unwrap_or(url);
        let id = self.push_tab(url, private, None);
        self.nest(id, from);
        if !background {
            self.st(|s| {
                if let Some(t) = s.tabs.iter_mut().find(|t| t.id == id) {
                    t.opener = Some(from); // closing it goes back there
                }
            });
            self.select(id);
            return;
        }
        if queue && core::is_video(url) {
            self.enqueue(id, url);
            return;
        }
        // Past the limit, background tabs wait and load when first opened.
        if self.st(|s| s.tabs.iter().filter(|t| t.web.is_some()).count() < s.settings.live_limit) {
            self.wake(id);
        }
        self.opened_behind();
    }

    /// True shortly after "Open Link in New Tab" in the right-click menu.
    fn wants_behind(&self, use_up: bool) -> bool {
        self.st(|s| {
            let yes = s.behind.is_some_and(|t| t.elapsed().as_secs() < 5);
            if use_up || !yes {
                s.behind = None;
            }
            yes
        })
    }

    fn opened_behind(&self) {
        let stack = self.st(|s| s.settings.stack);
        self.say(if stack { "Opened below this tab" } else { "Opened in a new tab" });
    }

    // ---- the play queue

    /// Puts a video behind the current tab without loading it.
    fn enqueue(&self, id: u64, url: &str) {
        let waiting = self.st(|s| {
            if let Some(t) = s.tabs.iter_mut().find(|t| t.id == id) {
                t.queued = true;
                t.title = "YouTube video".into();
            }
            s.tabs.iter().filter(|t| t.queued).count()
        });
        self.say(&if waiting == 1 { "Up next".to_string() } else { format!("Added to the queue, number {waiting}") });
        // Only the title, a few hundred bytes, so you can tell the videos apart.
        let ask = format!("https://www.youtube.com/oembed?format=json&url={}", core::lasting(url));
        std::thread::spawn(move || {
            let out = std::process::Command::new("/usr/bin/curl")
                .args(["-fsS", "--proto", "=https", "--max-time", "15", "--max-filesize", "100000", "--url", &ask])
                .output();
            let title = out.ok().and_then(|o| core::video_title(&String::from_utf8_lossy(&o.stdout)));
            if let (Some(t), Ok(mut list)) = (title, TITLES.lock()) {
                list.push((id, t));
            }
        });
    }

    /// Starts the next waiting video and puts the finished one to sleep.
    fn play_next(&self, ended: u64) -> bool {
        let next = self.st(|s| {
            let list: Vec<_> = s.tabs.iter().map(|t| (t.id, t.stack(), t.queued)).collect();
            core::next_in_queue(&list, ended)
        });
        let Some(next) = next else { return false };
        // Quiet the old one first, or the next would wait for it.
        let old = self.st(|s| {
            let t = s.tabs.iter_mut().find(|t| t.id == ended)?;
            t.audible.clear();
            t.watched = t.watched.or(Some(core::now()));
            t.web.clone()
        });
        if let Some(web) = old {
            self.eval(&web, "globalThis.peakHold&&peakHold()", None);
        }
        self.sound_changed(false);
        let (active, player) = self.st(|s| {
            (s.active, s.tabs.iter().any(|t| t.id == ended && core::is_player(&t.url)))
        });
        if self.st(|s| s.extra.mini == Some(ended)) {
            self.sleep_tab(ended);
            self.st(|s| {
                if let Some(t) = s.tabs.iter_mut().find(|t| t.id == next) {
                    t.queued = false;
                }
            });
            self.start_mini(next);
            return true;
        }
        if self.st(|s| s.extra.preview == Some(next)) {
            self.sleep_tab(ended);
            self.play_preview();
            return true;
        }
        // Watching it: move on to the next one. Reading something else: stay there.
        if active == ended && player {
            self.select(next);
            self.sleep_tab(ended);
            return true;
        }
        if active != ended {
            self.sleep_tab(ended);
        }
        self.st(|s| {
            if let Some(t) = s.tabs.iter_mut().find(|t| t.id == next) {
                t.queued = false;
            }
        });
        self.wake(next);
        // WebKit only starts a video in a page that is in a window, so it goes
        // under the page you are looking at until it plays. See `script_message`.
        let web = self.st(|s| s.tabs.iter().find(|t| t.id == next).and_then(|t| t.web.clone()));
        if let Some(web) = web {
            let page = &self.ui().page;
            web.setFrame(page.bounds());
            page.addSubview_positioned_relativeTo(&web, NSWindowOrderingMode::Below, None);
        }
        self.refresh_soon();
        true
    }

    // ---- one sound at a time

    /// Another tab than `id` is making sound that you can hear.
    fn busy_for(&self, id: u64) -> bool {
        self.st(|s| s.settings.one_sound && s.tabs.iter().any(|t| t.id != id && !t.muted && !t.audible.is_empty()))
    }

    /// Tells every page whether something else is playing.
    fn sound_changed(&self, always: bool) {
        let (now, changed, tabs) = self.st(|s| {
            let now = s.settings.one_sound && s.tabs.iter().any(|t| !t.muted && !t.audible.is_empty());
            let changed = std::mem::replace(&mut s.sounding, now) != now;
            (now, changed, s.tabs.iter().filter_map(|t| Some((t.id, t.web.clone()?))).collect::<Vec<_>>())
        });
        if changed {
            self.install_scripts(); // so that new pages know from their first moment
        }
        if changed || always || now {
            for (id, web) in tabs {
                let busy = self.busy_for(id);
                self.eval(&web, &format!("globalThis.peakBusy={busy}"), None);
            }
        }
    }

    /// Moves the current tab in the tab bar, with its stack.
    fn shift(&self, by: isize) {
        self.st(|s| {
            let id = s.front();
            let Some(i) = s.tabs.iter().filter(|t| t.parent.is_none()).position(|t| t.id == id) else { return };
            if let Some(j) = i.checked_add_signed(by) {
                s.move_front(id, j);
            }
        });
        self.refresh_soon();
    }

    // ---- workspaces and bookmarks

    fn save_workspace(&self) {
        let pages: Vec<Page> = self.st(|s| {
            s.tabs.iter().filter(|t| !t.private && core::is_web(&t.url)).map(|t| Page { pinned: false, ..t.page() }).collect()
        });
        if pages.is_empty() {
            self.say("Open some websites first");
            return;
        }
        let field = NSTextField::textFieldWithString(&ns(""), self.mtm());
        field.setFrame(rect(0.0, 0.0, 280.0, 24.0));
        let text = format!("Saves your {} open websites under one name, to open again later.", pages.len());
        if self.dialog("Name this workspace", &text, &["Save", "Cancel"], Some(&field)) != 0 {
            return;
        }
        let name = field.stringValue().to_string().trim().chars().take(40).collect::<String>();
        let name = if name.is_empty() { "Workspace".to_string() } else { name };
        self.st(|s| {
            // The same name replaces the old one.
            s.workspaces.retain(|w| w.name != name);
            s.workspaces.push(Workspace { name: name.clone(), tabs: pages });
        });
        self.workspaces_changed();
        self.say(&format!("Saved “{name}”"));
    }

    fn workspaces_changed(&self) {
        let list = self.st(|s| s.workspaces.clone());
        core::save(&self.file("workspaces.json"), &list);
        self.fill_workspace_menu();
    }

    fn fill_workspace_menu(&self) {
        let Some(m) = self.ivars().workspace_menu.get() else { return };
        let mtm = self.mtm();
        let none = NSEventModifierFlags::empty();
        m.removeAllItems();
        add_item(mtm, m, "Save Open Tabs as Workspace…", sel!(saveWorkspace:), "", none, 0);
        let names: Vec<String> =
            self.st(|s| s.workspaces.iter().map(|w| format!("{} ({})", w.name, w.tabs.len())).collect());
        if names.is_empty() {
            return;
        }
        m.addItem(&NSMenuItem::separatorItem(mtm));
        for (i, n) in names.iter().enumerate() {
            add_item(mtm, m, n, sel!(openWorkspace:), "", none, i as isize);
        }
        m.addItem(&NSMenuItem::separatorItem(mtm));
        let sub = add_submenu(mtm, m, "Delete");
        for (i, n) in names.iter().enumerate() {
            add_item(mtm, &sub, n, sel!(deleteWorkspace:), "", none, i as isize);
        }
    }

    fn import_bookmarks(&self) {
        let base = home().join("Library/Application Support");
        let apps = ["Google/Chrome", "BraveSoftware/Brave-Browser", "Microsoft Edge", "Vivaldi", "Chromium", "Arc/User Data"];
        let mut found = vec![];
        for app in apps {
            for profile in ["Default", "Profile 1", "Profile 2", "Profile 3"] {
                if let Ok(text) = std::fs::read_to_string(base.join(app).join(profile).join("Bookmarks")) {
                    found.extend(core::chromium_bookmarks(&text));
                }
            }
        }
        let (added, list) = self.st(|s| {
            let mut have: BTreeSet<String> = s.bookmarks.iter().map(|b| b.url.clone()).collect();
            let before = s.bookmarks.len();
            s.bookmarks.extend(found.into_iter().filter(|p| have.insert(p.url.clone())));
            (s.bookmarks.len() - before, s.bookmarks.clone())
        });
        if added > 0 {
            core::save(&self.file("bookmarks.json"), &list);
            self.say(&format!("Imported {added} bookmarks"));
        } else {
            self.say("No new bookmarks found in Chrome, Brave, Edge, Vivaldi or Arc");
        }
    }

    /// Gives a sleeping tab a live page again.
    fn wake(&self, id: u64) {
        let info = self.st(|s| {
            let t = s.tabs.iter_mut().find(|t| t.id == id)?;
            t.web.is_none().then(|| (t.url.clone(), t.private, t.zoom, t.state.take()))
        });
        let Some((url, private, zoom, state)) = info else { return };
        let web = self.make_web(private, None);
        let wanted = self.st(|s| s.settings.splash);
        self.st(|s| {
            if let Some(t) = s.tabs.iter_mut().find(|t| t.id == id) {
                t.web = Some(web.clone());
                t.used = Instant::now();
                t.on.clear();
                t.ready = false;
                // From the first moment, because an empty page is white.
                t.cover = (wanted && core::is_web(&url)).then(clock);
            }
        });
        if zoom != 1.0 {
            unsafe { web.setPageZoom(zoom) };
        }
        match state {
            Some(state) => unsafe { web.setInteractionState(Some(&state)) },
            None => self.load(&web, &url),
        }
    }

    fn sleep_tab(&self, id: u64) {
        let Some(web) = self.st(|s| s.tabs.iter().find(|t| t.id == id).and_then(|t| t.web.clone())) else { return };
        let keep_state = self.st(|s| s.tabs.iter().any(|t| t.id == id && !t.error && core::is_web(&t.url) && !core::is_player(&t.url)));
        let state = (keep_state && responds(&web, sel!(interactionState)))
            .then(|| unsafe { web.interactionState() })
            .flatten();
        self.st(|s| {
            if let Some(t) = s.tabs.iter_mut().find(|t| t.id == id) {
                t.state = state;
                t.web = None;
                t.audible.clear();
                t.media_frame = None;
                t.dirty = false;
                t.loading = false;
            }
        });
        self.leave_mini(id);
        discard(&web);
        self.sound_changed(false);
        self.refresh_soon();
    }

    fn select(&self, id: u64) {
        let exists = self.st(|s| {
            let old = s.active;
            for t in &mut s.tabs {
                if t.id == old || t.id == id {
                    t.used = Instant::now();
                }
            }
            let ok = s.tabs.iter().any(|t| t.id == id);
            if ok {
                s.extra.pane_select(old, id);
                s.extra.preview = None;
                s.active = id;
            }
            for t in s.tabs.iter_mut().filter(|t| t.id == id) {
                t.queued = false;
            }
            ok
        });
        if !exists {
            return;
        }
        self.st(|s| {
            let local = local_time();
            if let Some(t) = s.tabs.iter().find(|t| t.id == id && !t.private && !t.title.is_empty()) {
                s.habits.arrive(&t.url, local);
            }
        });
        self.leave_mini(id);
        self.wake(id);
        if self.active_web().is_none() {
            return;
        }
        self.place_panes();
        self.cover_at_once();
        self.ui().address.abortEditing();
        self.focus_page();
        self.st(|s| s.find_note.clear());
        // Later, because this can run while WebKit is in the middle of a callback.
        unsafe { self.performSelector_withObject_afterDelay(sel!(checkSleep:), None, 0.5) };
        self.refresh_soon();
    }

    fn step(&self, by: isize) {
        let id = self.st(|s| {
            let all: Vec<u64> = s.tabs.iter().map(|t| t.id).filter(|id| s.extra.peek != Some(*id)).collect();
            let i = all.iter().position(|id| *id == s.active)? as isize;
            all.get((i + by).rem_euclid(all.len() as isize) as usize).copied()
        });
        if let Some(id) = id {
            self.select(id);
        }
    }

    fn close(&self, id: u64) {
        let taken = self.st(|s| {
            let i = s.tabs.iter().position(|t| t.id == id)?;
            let only_start = s.tabs.len() == 1 && s.tabs[0].url == core::START;
            if only_start {
                return Some((None, 0, true));
            }
            let t = s.tabs.remove(i);
            // Closing the first tab of a stack keeps the rest: the next one takes its place.
            let heir = s.tabs.iter().find(|k| k.parent == Some(id)).map(|k| k.id);
            if let Some(heir) = heir {
                for k in &mut s.tabs {
                    if k.id == heir {
                        k.parent = None;
                        k.pinned = t.pinned;
                    } else if k.parent == Some(id) {
                        k.parent = Some(heir);
                    }
                }
            }
            if !t.private && core::is_web(&t.url) {
                s.closed.push(t.url.clone());
                if s.closed.len() > 30 {
                    s.closed.remove(0);
                }
            }
            if !s.tabs.iter().any(|t| t.private) {
                s.private_store = None; // private cookies end with the last private tab
            }
            let opener = t.opener.filter(|o| s.tabs.iter().any(|t| t.id == *o));
            let next = if s.active != id {
                s.active
            } else {
                opener.or(heir).or(t.parent).or(s.tabs.get(i).or(s.tabs.last()).map(|t| t.id)).unwrap_or(0)
            };
            s.arrange();
            if s.open_stack == Some(id) {
                s.open_stack = heir;
            }
            s.extra.gone(id);
            Some((Some(t), next, false))
        });
        let Some((tab, next, quit)) = taken else { return };
        if quit {
            self.ui().window.performClose(None);
            return;
        }
        self.leave_mini(id);
        if let Some(web) = tab.as_ref().and_then(|t| t.web.as_ref()) {
            discard(web);
        }
        drop(tab);
        self.sound_changed(false);
        if next == 0 {
            self.open_tab(core::START, false, false);
        } else if next != self.st(|s| s.active) {
            self.select(next);
        }
        self.refresh_soon();
    }

    /// The × on a tab. On a YouTube stack it takes one video off the stack.
    fn close_one(&self, id: u64) {
        let one = self.st(|s| {
            let first = s.tabs.iter().find(|t| t.id == id && t.parent.is_none() && youtube(&t.url))?;
            let kids = s.tabs.iter().filter(|t| t.parent == Some(id));
            let all: Vec<_> = std::iter::once(first).chain(kids).map(|t| (t.id, t.watched)).collect();
            core::first_to_close(&all)
        });
        self.close(one.unwrap_or(id));
    }

    /// ⌘ and the ×: the tab and everything stacked under it.
    fn close_stack(&self, id: u64) {
        let (all, away) = self.st(|s| {
            let all: Vec<u64> = s.tabs.iter().filter(|t| t.stack() == id || t.id == id).map(|t| t.id).collect();
            // Go to a tab outside the stack first, so that none inside wakes up on the way.
            let away = all.contains(&s.active).then(|| {
                let at = s.tabs.iter().position(|t| t.id == id).unwrap_or(0);
                let out = |t: &&Tab| !all.contains(&t.id) && t.parent.is_none() && !t.queued && s.extra.peek != Some(t.id) && s.extra.mini != Some(t.id);
                s.tabs[at..].iter().find(out).or(s.tabs[..at].iter().rev().find(out)).map(|t| t.id)
            });
            (all, away)
        });
        match away {
            Some(Some(other)) => self.select(other),
            Some(None) if all.len() > 1 => self.open_tab(core::START, false, false),
            _ => {}
        }
        // The stacked ones first, so none of them takes the first one's place.
        for id in all.iter().rev() {
            self.close(*id);
        }
        if all.len() > 1 {
            self.say(&format!("Closed {} tabs. ⇧⌘T brings them back one by one", all.len()));
        }
    }

    fn manage_sleep(&self) {
        self.sleep_idle(false);
    }

    /// Puts tabs to sleep that have been idle long enough. `now` is for when the
    /// Mac is short of memory, and doesn't wait.
    fn sleep_idle(&self, now: bool) -> usize {
        let ids = self.st(|s| {
            let list: Vec<TabInfo> = s
                .tabs
                .iter()
                .map(|t| TabInfo {
                    id: t.id,
                    idle: t.used.elapsed().as_secs(),
                    awake: t.web.is_some(),
                    active: t.id == s.active || s.extra.shows(t.id),
                    // A sign-in pop-up needs the page that opened it.
                    protected: t.protected() || s.tabs.iter().any(|o| o.popup && o.opener == Some(t.id)),
                })
                .collect();
            if now {
                return core::to_sleep(&list, 10, usize::MAX);
            }
            let (mut secs, mut live) = (s.settings.sleep_secs, s.settings.live_limit);
            if s.extra.saving {
                (secs, live) = (if secs == 0 { 60 } else { secs.min(60) }, live.min(2));
            }
            let (secs, live) = if s.settings.eager { habits::patience(free_memory(), secs, live) } else { (secs, live) };
            core::to_sleep(&list, secs, live)
        });
        let n = ids.len();
        for id in ids {
            self.sleep_tab(id);
        }
        n
    }

    // ---- pages

    fn load(&self, web: &WKWebView, url: &str) {
        match NSURL::URLWithString(&ns(url)) {
            Some(u) => {
                let request = NSMutableURLRequest::requestWithURL(&u);
                if core::is_player(url) {
                    // YouTube's player refuses to run unless the app says who it is.
                    request.setValue_forHTTPHeaderField(Some(&ns("https://in.peak.browser")), &ns("Referer"));
                }
                unsafe { web.loadRequest(&request) };
            }
            None => self.say("That address isn't valid"),
        }
    }

    fn go(&self, id: u64, url: &str) {
        let web = self.st(|s| {
            let t = s.tabs.iter_mut().find(|t| t.id == id)?;
            t.url = url.into();
            t.state = None;
            t.error = false;
            Some(t.web.clone())
        });
        match web {
            Some(Some(w)) => self.load(&w, url),
            Some(None) if self.st(|s| s.active == id) => self.select(id),
            Some(None) => self.wake(id),
            None => {}
        }
        self.refresh_soon();
    }

    /// Shows a YouTube video in the small player. Coming from YouTube itself, the
    /// video gets its own tab and the heavy page sleeps until you return.
    fn open_player(&self, web: &WKWebView, url: &str, typed: bool, behind: bool) {
        let here = web_url(web);
        let on_youtube = matches!(core::site(&here).as_deref(), Some("youtube.com" | "m.youtube.com"));
        let Some(id) = self.tab_by_web(web, |t| {
            if on_youtube && !typed {
                t.url = here.clone();
            }
            t.id
        }) else {
            return;
        };
        let peeking = self.st(|s| s.extra.peek == Some(id));
        if typed || peeking || !core::is_web(&here) || !on_youtube && !self.st(|s| s.settings.stack) {
            self.go(id, url);
            return;
        }
        self.open_under(web, url, behind);
        if on_youtube && !behind {
            self.sleep_tab(id);
        }
    }

    fn reload(&self) {
        let Some(web) = self.active_web() else { return };
        match self.active_tab(|t| (t.error, t.url.clone())) {
            Some((error, url)) if error || core::is_player(&url) => self.load(&web, &url),
            _ => {
                unsafe { web.reload() };
            }
        }
    }

    fn policy(
        &self,
        web: &WKWebView,
        action: &WKNavigationAction,
        prefs: &WKWebpagePreferences,
    ) -> (WKNavigationActionPolicy, After) {
        use WKNavigationActionPolicy as P;
        unsafe {
            let url = action.request().URL().and_then(|u| u.absoluteString()).map(|s| s.to_string());
            let url = url.unwrap_or_default();
            let scheme = url.split(':').next().unwrap_or("").to_lowercase();
            let target = action.targetFrame();
            let main = target.as_ref().is_none_or(|f| f.isMainFrame());

            if scheme == "peak" {
                if let Some(name) = url.strip_prefix("peak://set/") {
                    // Only a click on the settings page itself counts.
                    let real = main
                        && matches!(action.navigationType(), WKNavigationType::LinkActivated | WKNavigationType::FormSubmitted)
                        && core::may_set(&web_url(web), name);
                    let after = if real { After::Setting(name.to_string()) } else { After::Nothing };
                    return (P::Cancel, after);
                }
                // Built-in pages show your history, so websites may not open them.
                let from = action.sourceFrame().map(|f| f.securityOrigin().protocol().to_string());
                let web_page = matches!(from.as_deref(), Some("http" | "https"));
                let back = action.navigationType() == WKNavigationType::BackForward
                    || action.navigationType() == WKNavigationType::Reload;
                // True when you typed it or used a menu, see `go` and `push_tab`.
                let asked = self.tab_by_web(web, |t| t.url == url).unwrap_or(false);
                let ok = main && (!web_page || back || asked);
                return (if ok { P::Allow } else { P::Cancel }, After::Nothing);
            }
            if !matches!(scheme.as_str(), "http" | "https" | "about" | "blob" | "data" | "") {
                let ask = self.is_active(web) && !matches!(scheme.as_str(), "file" | "javascript");
                return (P::Cancel, if ask { After::OtherApp(url) } else { After::Nothing });
            }
            if action.shouldPerformDownload() {
                return (P::Download, After::Nothing);
            }
            let clicked = action.navigationType() == WKNavigationType::LinkActivated;
            let command = action.modifierFlags().contains(NSEventModifierFlags::Command);
            if clicked && core::is_web(&url) && (command || action.buttonNumber() > 1) {
                return (P::Cancel, After::Background(core::clean_link(&url).unwrap_or(url)));
            }
            if main {
                let host = core::site(&url).unwrap_or_default();
                let (js_off, ads_off, clean) = self.st(|s| {
                    let s = &s.settings;
                    (s.js_off.contains(&host), s.ads_off.contains(&host), s.clean_links)
                });
                let kind = action.navigationType();
                let again = kind == WKNavigationType::BackForward || kind == WKNavigationType::Reload;
                self.tab_by_web(web, |t| t.again = again);
                let here = web_url(web);
                let peeking = self.tab_by_web(web, |t| t.id).is_some_and(|id| self.st(|s| s.extra.peek == Some(id)));
                if clicked && action.modifierFlags().contains(NSEventModifierFlags::Shift) && core::is_web(&url) && !peeking {
                    return (P::Cancel, After::Peek(core::clean_link(&url).unwrap_or(url)));
                }
                let outside = clicked && target.is_some() && core::is_web(&url) && core::light_video(&url).is_none();
                if outside && !peeking && self.st(|s| s.settings.stack) {
                    if core::site(&here).is_some_and(|now| !core::same_site(&now, &host) || core::leads_away(&url)) {
                        return (P::Cancel, After::Under(core::clean_link(&url).unwrap_or(url)));
                    }
                }
                let get = action.request().HTTPMethod().is_none_or(|m| m.to_string() == "GET");
                if clean && get && (clicked || kind == WKNavigationType::Other) {
                    if let Some(better) = core::clean_link(&url) {
                        let first = self.tab_by_web(web, |t| {
                            let first = t.cleaned != better;
                            t.cleaned = better.clone();
                            first
                        });
                        if first == Some(true) {
                            return (P::Cancel, After::Instead(better));
                        }
                    }
                }
                if let Some(player) = core::light_video(&url).filter(|_| self.st(|s| s.settings.light_video)) {
                    // "Watch on YouTube" in the small player means the real page.
                    let full = self.tab_by_web(web, |t| {
                        t.full_video |= core::is_player(&t.url);
                        t.full_video
                    });
                    let back = kind == WKNavigationType::BackForward;
                    if full == Some(false) && !back {
                        let typed = self.tab_by_web(web, |t| t.url == url).unwrap_or(false);
                        return (P::Cancel, After::Player(player, typed));
                    }
                }
                prefs.setAllowsContentJavaScript(!js_off);
                // Not public API, so check first. Without it, "allow ads" on a
                // site only lifts the built-in list.
                if responds(prefs, sel!(_setContentBlockersEnabled:)) {
                    let _: () = msg_send![prefs, _setContentBlockersEnabled: !ads_off];
                }
            }
            (P::Allow, After::Nothing)
        }
    }

    fn ask_other_app(&self, url: &str) {
        let Some(u) = NSURL::URLWithString(&ns(url)) else { return };
        let Some(app) = NSWorkspace::sharedWorkspace().URLForApplicationToOpenURL(&u) else { return };
        let name = app.lastPathComponent().map(|n| n.to_string()).unwrap_or_default();
        let name = name.trim_end_matches(".app");
        let text = "This page wants to open a link in another app.";
        if self.dialog(&format!("Open {name}?"), text, &["Open", "Cancel"], None) == 0 {
            NSWorkspace::sharedWorkspace().openURL(&u);
        }
    }

    /// Copies the address and title out of a live page. Needed because sites
    /// like YouTube change both without a real page load.
    fn pull(&self, web: &WKWebView) -> bool {
        let url = web_url(web);
        let title = unsafe { web.title() }.map(|t| t.to_string()).unwrap_or_default();
        let loading = unsafe { web.isLoading() };
        let (changed, moved) = self.st(|s| {
            let Some(t) = s
                .tabs
                .iter_mut()
                .find(|t| t.web.as_ref().is_some_and(|w| std::ptr::eq(Retained::as_ptr(w), web)))
            else {
                return (false, false);
            };
            if t.error || url.is_empty() {
                return (false, false);
            }
            let moved = !loading && t.url != url;
            let changed = t.url != url || (t.title != title && !title.is_empty()) || t.loading != loading;
            // While a typed address is still loading, keep showing it.
            if !loading {
                t.url = url;
            }
            if !title.is_empty() {
                t.title = title;
            }
            t.loading = loading;
            if changed && !loading && !t.private && core::is_web(&t.url) {
                core::add_history(&mut s.history, &t.url, &t.title);
                s.history_changed = true;
                if t.id == s.active && s.settings.guess {
                    s.habits.visit(&t.url, &t.title, local_time());
                }
            }
            (changed, moved)
        });
        if moved && self.st(|s| s.settings.dark) {
            // The page changed without loading, so look at its colours again.
            self.eval(web, "globalThis.peakDark&&peakDark(true)", None);
        }
        changed
    }

    /// Remembers how a site went dark, so its next visit starts dark without a flash.
    fn remember_dark(&self, web: &WKWebView, kind: &str) {
        let info = self.tab_by_web(web, |t| (core::site(&t.url), t.private));
        let Some((Some(site), false)) = info else { return };
        let changed = self.st(|s| {
            let map = &mut s.settings.dark_kind;
            if map.get(&site).is_some_and(|k| k == kind) {
                return false;
            }
            if map.len() >= 400 {
                map.clear();
            }
            map.insert(site, kind.to_string());
            s.scripts_stale = true;
            true
        });
        if changed {
            self.change(|_| ());
        }
    }

    fn zapped(&self, web: &WKWebView, selector: &str) {
        let info = self.tab_by_web(web, |t| (core::site(&t.url), t.private));
        let Some((Some(site), private)) = info else { return };
        if private || selector.len() > 1000 {
            return; // stays hidden until the page reloads
        }
        self.change(|s| {
            let list = s.zapped.entry(site).or_default();
            if !list.iter().any(|x| x == selector) && list.len() < 100 {
                list.push(selector.to_string());
            }
        });
        self.st(|s| s.scripts_stale = true);
        self.say("Hidden on this site. Site > Show Hidden Parts undoes it");
    }

    fn eval(&self, web: &WKWebView, js: &str, frame: Option<&WKFrameInfo>) {
        unsafe {
            web.evaluateJavaScript_inFrame_inContentWorld_completionHandler(
                &ns(js),
                frame,
                &WKContentWorld::defaultClientWorld(self.mtm()),
                None,
            )
        };
    }

    fn speed(&self, v: f64) {
        let Some((Some(web), frame)) = self.active_tab(|t| {
            t.speed = v;
            (t.web.clone(), t.media_frame.clone())
        }) else {
            return;
        };
        let js = format!("globalThis.peakSpeed&&peakSpeed({v})");
        self.eval(&web, &js, None);
        if let Some(f) = frame.filter(|f| !unsafe { f.isMainFrame() }) {
            self.eval(&web, &js, Some(&f));
        }
        self.refresh_soon();
    }

    fn zoom(&self, by: f64) {
        let z = self.active_tab(|t| {
            t.zoom = if by == 0.0 { 1.0 } else { (t.zoom * by).clamp(0.5, 3.0) };
            if (t.zoom - 1.0).abs() < 0.03 {
                t.zoom = 1.0;
            }
            t.zoom
        });
        if let (Some(z), Some(w)) = (z, self.active_web()) {
            unsafe { w.setPageZoom(z) };
            self.say(&format!("Zoom {:.0}%", z * 100.0));
        }
    }

    fn reader(&self) {
        let Some(web) = self.active_web() else { return };
        let me = self.retain();
        let done = RcBlock::new(move |r: *mut AnyObject, _e: *mut NSError| {
            let r = unsafe { Retained::retain(r) }.and_then(|o| o.downcast::<NSString>().ok());
            if r.is_none_or(|s| s.to_string() == "none") {
                me.say("No article found on this page");
            }
        });
        unsafe {
            web.evaluateJavaScript_inFrame_inContentWorld_completionHandler(
                &ns(concat!("globalThis.peakKeep=false;", include_str!("../assets/reader.js"))),
                None,
                &WKContentWorld::defaultClientWorld(self.mtm()),
                Some(&done),
            )
        };
    }

    fn find(&self, backwards: bool) {
        let ui = self.ui();
        let text = ui.find_field.stringValue();
        let Some(web) = self.active_web().filter(|_| text.length() > 0) else { return };
        let me = self.retain();
        let done = RcBlock::new(move |r: NonNull<WKFindResult>| {
            let found = unsafe { r.as_ref().matchFound() };
            me.st(|s| s.find_note = if found { String::new() } else { "Not found".into() });
            me.refresh_soon();
        });
        unsafe {
            let c = WKFindConfiguration::new(self.mtm());
            c.setBackwards(backwards);
            c.setWraps(true);
            web.findString_withConfiguration_completionHandler(&text, Some(&c), &done);
        }
    }

    fn hide_find(&self) {
        self.st(|s| {
            s.finding = false;
            s.find_note.clear();
        });
        self.layout();
        self.focus_page();
    }

    fn focus_page(&self) {
        if let Some(w) = self.active_web() {
            self.ui().window.makeFirstResponder(Some(&w));
        }
    }

    fn focus_address(&self) {
        self.ui().window.makeFirstResponder(Some(&self.ui().address));
    }

    fn autocomplete(&self, n: &NSNotification) {
        let ui = self.ui();
        let from = n.object().map_or(std::ptr::null(), |o| Retained::as_ptr(&o).cast::<AddressField>());
        if !std::ptr::eq(from, Retained::as_ptr(&ui.address)) {
            return;
        }
        let typed = ui.address.stringValue().to_string();
        let found = self.st(|s| {
            let grew = typed.len() > s.typed_len; // don't fight the delete key
            s.typed_len = typed.len();
            let local = local_time();
            let guess = s.settings.guess;
            grew.then(|| s.habits.complete(&typed, local).filter(|_| guess).or_else(|| core::complete(&typed, &s.bookmarks, &s.history))).flatten()
        });
        let (Some(full), Some(editor)) = (found, ui.address.currentEditor()) else { return };
        if editor.selectedRange().location != typed.len() {
            return; // typing in the middle
        }
        editor.setString(&ns(&full));
        editor.setSelectedRange(NSRange::new(typed.len(), full.len() - typed.len()));
        if !full.contains('/') && self.active_tab(|t| t.private) == Some(false) {
            if let Some(web) = self.active_web() {
                let url = self.st(|s| s.habits.proper(&format!("https://{}", full.to_lowercase())));
                self.connect_early(&web, &url, false);
            }
        }
    }

    // ---- blocking, scripts, appearance

    fn compile(&self, name: &str, rules: &str, then: impl Fn(&Delegate, Option<Retained<WKContentRuleList>>) + 'static) {
        let me = self.retain();
        let Some(store) = (unsafe { WKContentRuleListStore::defaultStore(self.mtm()) }) else {
            then(self, None);
            return;
        };
        let done = RcBlock::new(move |list: *mut WKContentRuleList, error: *mut NSError| {
            if let Some(e) = unsafe { error.as_ref() } {
                eprintln!("Block list problem: {}", e.localizedDescription());
            }
            then(&me, unsafe { Retained::retain(list) });
        });
        unsafe {
            store.compileContentRuleListForIdentifier_encodedContentRuleList_completionHandler(
                Some(&ns(name)),
                Some(&ns(rules)),
                Some(&done),
            )
        };
    }

    fn compile_lite(&self) {
        self.compile("lite", core::LITE_RULES, |me, list| {
            me.st(|s| s.lite_list = list);
            me.apply_rules();
        });
    }

    /// Puts the built-in block list to work. WebKit keeps what it compiled, under a
    /// name made from the rules, so a normal start only has to look it up.
    fn use_ads(&self, reload: bool) {
        let extra = std::fs::read_to_string(self.file("blocklist.txt")).unwrap_or_default();
        let rules = self.st(|s| core::ad_rules(&extra, s.settings.heavy, &s.settings.ads_off));
        let name = format!("ads-{}", core::mark(&rules));
        let ready = move |me: &Delegate, list: Option<Retained<WKContentRuleList>>| {
            if list.is_some() {
                me.st(|s| s.ads_list = list.clone());
            } else {
                me.say("Ad blocking couldn't start");
            }
            me.apply_rules();
            me.restore();
            if reload {
                me.reload();
            }
        };
        let Some(store) = (unsafe { WKContentRuleListStore::defaultStore(self.mtm()) }) else { return ready(self, None) };
        let (me, id) = (self.retain(), ns(&name));
        let done = RcBlock::new(move |list: *mut WKContentRuleList, _e: *mut NSError| {
            if let Some(list) = unsafe { Retained::retain(list) } {
                return ready(&me, Some(list));
            }
            let keep = name.clone();
            me.compile(&name, &rules, move |me, list| {
                let made = list.is_some();
                ready(me, list);
                if made {
                    me.drop_old_lists("ads", keep.clone());
                }
            });
        });
        unsafe { store.lookUpContentRuleListForIdentifier_completionHandler(Some(&id), Some(&done)) };
    }

    /// Connects to a server that you will probably go to next. Nothing is asked of
    /// it. Banks are left out, and so are sites that you don't open often, unless
    /// you chose to connect to any link you point at.
    fn connect_early(&self, web: &WKWebView, url: &str, pointed: bool) {
        let Some(origin) = habits::origin(url) else { return };
        let host = core::site(&origin).unwrap_or_default();
        let ok = self.st(|s| match s.settings.early {
            0 => false,
            1 => s.habits.familiar(&host),
            _ => pointed || s.habits.familiar(&host),
        });
        // The page isn't told, or it could find out which sites you open often.
        // Not public API, so check before asking.
        if let Some(u) = NSURL::URLWithString(&ns(&origin)).filter(|_| ok && responds(web, sel!(_preconnectToServer:))) {
            let _: () = unsafe { msg_send![web, _preconnectToServer: &*u] };
        }
    }

    fn apply_rules(&self) {
        let c = &self.ui().controller;
        let (ads, big, lite) = self.st(|s| {
            (
                s.ads_list.clone().filter(|_| s.settings.ads_blocked),
                s.big_list.clone().filter(|_| s.settings.ads_blocked && s.settings.lists > 0),
                s.lite_list.clone().filter(|_| s.settings.lite),
            )
        });
        unsafe {
            c.removeAllContentRuleLists();
            for l in [ads, big, lite].into_iter().flatten() {
                c.addContentRuleList(&l);
            }
        }
    }

    /// Uses the downloaded block list, and downloads it when missing or a week old.
    fn use_big_list(&self, update: bool) {
        let size = self.st(|s| s.settings.lists);
        if size == 0 {
            self.apply_rules();
            return;
        }
        let path = self.file(&format!("list-{size}.json"));
        let made = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        let age = made.and_then(|t| t.elapsed().ok()).map_or(u64::MAX, |d| d.as_secs());
        if update || age > LIST_AGE {
            std::thread::spawn(move || download_list(size, &path));
            if update {
                self.say("Updating the block list");
            }
        }
        if let Some(t) = made {
            let stamp = t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
            self.load_big_list(size, format!("list-{size}-{stamp}"));
        }
    }

    /// WebKit keeps compiled lists, so this only compiles after a download.
    fn load_big_list(&self, size: u8, name: String) {
        let Some(store) = (unsafe { WKContentRuleListStore::defaultStore(self.mtm()) }) else { return };
        let me = self.retain();
        let id = ns(&name);
        let done = RcBlock::new(move |list: *mut WKContentRuleList, _e: *mut NSError| {
            if let Some(list) = unsafe { Retained::retain(list) } {
                me.st(|s| s.big_list = Some(list));
                me.apply_rules();
                return;
            }
            let Ok(rules) = std::fs::read_to_string(me.file(&format!("list-{size}.json"))) else { return };
            let keep = name.clone();
            me.compile(&name, &rules, move |me, list| {
                if list.is_some() {
                    me.st(|s| s.big_list = list.clone());
                    me.apply_rules();
                    me.drop_old_lists("list-", keep.clone());
                }
            });
        });
        unsafe { store.lookUpContentRuleListForIdentifier_completionHandler(Some(&id), Some(&done)) };
    }

    fn drop_old_lists(&self, kind: &'static str, keep: String) {
        let Some(store) = (unsafe { WKContentRuleListStore::defaultStore(self.mtm()) }) else { return };
        let store2 = store.clone();
        let done = RcBlock::new(move |names: *mut NSArray<NSString>| {
            let Some(names) = (unsafe { names.as_ref() }) else { return };
            let ignore = RcBlock::new(|_e: *mut NSError| {});
            for n in names.to_vec() {
                let text = n.to_string();
                if text.starts_with(kind) && text != keep {
                    unsafe {
                        store2.removeContentRuleListForIdentifier_completionHandler(Some(&n), Some(&ignore))
                    };
                }
            }
        });
        unsafe { store.getAvailableContentRuleListIdentifiers(Some(&done)) };
    }

    fn install_scripts(&self) {
        let c = &self.ui().controller;
        let sounding = self.st(|s| s.sounding);
        let (dark, zap, cookies, video, light, ladder) = self.st(|s| {
            s.scripts_stale = false;
            let s = &s.settings;
            (
                format!(
                    "globalThis.peakDarkCfg={{on:{},skip:{},kind:{}}};",
                    s.dark,
                    core::json(&s.dark_off),
                    core::json(&s.dark_kind)
                ),
                format!("globalThis.peakZapped={};", core::json(&s.zapped)),
                s.refuse_cookies,
                s.ads_blocked && !s.ads_off.contains("youtube.com"),
                s.light_video,
                s.ladder,
            )
        });
        let private = unsafe { WKContentWorld::defaultClientWorld(self.mtm()) };
        let page = unsafe { WKContentWorld::pageWorld(self.mtm()) };
        // (script, only in the main frame, in the page's own JavaScript world)
        let mut list = vec![
            (format!("globalThis.peakBusy={sounding};{}", include_str!("../assets/inject.js")), false, false),
            (dark + include_str!("../assets/dark.js"), true, false),
            (zap + include_str!("../assets/zap.js"), true, false),
        ];
        if cookies {
            list.push((include_str!("../assets/cookies.js").into(), false, false));
        }
        let (sponsors, memory) = self.st(|s| (s.settings.sponsors, s.settings.page_memory));
        list.push((include_str!("../assets/loading.js").into(), true, false));
        if self.st(|s| s.settings.early > 0) {
            list.push((include_str!("../assets/near.js").into(), true, false));
        }
        if self.st(|s| s.settings.swipes) {
            list.push((include_str!("../assets/swipe.js").into(), true, false));
        }
        list.push((include_str!("../assets/login.js").into(), false, false));
        list.push((include_str!("../assets/notes.js").into(), true, false));
        if sponsors {
            list.push((include_str!("../assets/sponsor.js").into(), true, false));
        }
        if memory {
            list.push((include_str!("../assets/remember.js").into(), true, false));
        }
        if ladder {
            list.push((include_str!("../assets/gmail.js").into(), true, false));
        }
        if light {
            list.push((include_str!("../assets/youtube-light.js").into(), true, false));
        }
        list.push((include_str!("../assets/youtube-seek.js").into(), false, false));
        if video {
            list.push((include_str!("../assets/youtube.js").into(), false, true));
        }
        let fun = self.st(|s| s.desk.fun(&s.settings, local_time()));
        list.extend(fun.into_iter().map(|f| (f, true, false)));
        // Giving them to every page again is work, so only if something is new.
        if self.st(|s| s.scripts == list) {
            return;
        }
        self.st(|s| s.scripts = list.clone());
        unsafe {
            c.removeAllUserScripts();
            for (js, main_only, in_page) in list {
                c.addUserScript(&WKUserScript::initWithSource_injectionTime_forMainFrameOnly_inContentWorld(
                    self.mtm().alloc(),
                    &ns(&core::slim(&js)),
                    WKUserScriptInjectionTime::AtDocumentStart,
                    main_only,
                    if in_page { &page } else { &private },
                ));
            }
        }
    }

    fn apply_appearance(&self) {
        let dark = self.st(|s| s.settings.dark);
        let look = dark.then(|| NSAppearance::appearanceNamed(unsafe { NSAppearanceNameDarkAqua })).flatten();
        NSApplication::sharedApplication(self.mtm()).setAppearance(look.as_deref());
    }

    fn clear_data(&self) {
        let text = "This removes history, cookies and saved site data. You will be signed out of websites. Bookmarks stay.";
        if self.dialog("Clear browsing data?", text, &["Clear", "Cancel"], None) != 0 {
            return;
        }
        self.st(|s| {
            s.history.clear();
            s.habits.clear();
            s.desk.clear();
            s.closed.clear();
            s.settings.accounts.clear();
            s.icons.clear();
            s.history_changed = true;
        });
        self.change(|_| ());
        self.save_all();
        let _ = std::fs::remove_file(self.file("read.jsonl"));
        let _ = std::fs::remove_dir_all(self.file("icons"));
        let me = self.retain();
        let done = RcBlock::new(move || me.say("Browsing data cleared"));
        unsafe {
            WKWebsiteDataStore::defaultDataStore(self.mtm()).removeDataOfTypes_modifiedSince_completionHandler(
                &WKWebsiteDataStore::allWebsiteDataTypes(self.mtm()),
                &NSDate::distantPast(),
                &done,
            )
        };
    }

    // ---- downloads

    fn adopt_download(&self, d: &WKDownload) {
        unsafe { d.setDelegate(Some(ProtocolObject::from_ref(self))) };
    }
    fn take_download(&self, d: &WKDownload) -> Option<u64> {
        let item = self.st(|s| {
            let i = s.downloads.iter().position(|(x, _)| std::ptr::eq(Retained::as_ptr(x), d))?;
            Some(s.downloads.remove(i))
        });
        item.map(|(_, id)| id)
    }

    /// What WebKit needs to go on with a download where it stopped.
    fn resume_file(&self, id: u64) -> PathBuf {
        self.file("resume").join(format!("{id}"))
    }
    fn keep_resume(&self, id: u64, data: Option<&NSData>) {
        let file = self.resume_file(id);
        let private = self.st(|s| s.desk.down(id).is_none_or(|d| d.private));
        match data.filter(|_| !private) {
            Some(d) => {
                let _ = std::fs::create_dir_all(self.file("resume"));
                let _ = std::fs::write(file, d.to_vec());
            }
            None => {
                let _ = std::fs::remove_file(file);
            }
        }
    }

    /// Stops a download in a way that it can go on later.
    fn pause_download(&self, id: u64, stage: Stage) {
        let found = self.st(|s| {
            let i = s.downloads.iter().position(|d| d.1 == id)?;
            s.desk.stage(id, stage);
            Some(s.downloads.remove(i).0)
        });
        let Some(d) = found else { return };
        let me = self.retain();
        let done = RcBlock::new(move |data: *mut NSData| {
            me.keep_resume(id, unsafe { data.as_ref() });
            let last = me.st(|s| {
                s.leaving = s.leaving.map(|n| n.saturating_sub(1));
                s.leaving == Some(0)
            });
            if last {
                me.leave();
            }
        });
        unsafe { d.cancel(Some(&done)) };
        self.refresh_soon();
    }

    fn resume_download(&self, id: u64) {
        let Some((url, private)) = self.st(|s| s.desk.down(id).filter(|d| !d.on()).map(|d| (d.url.clone(), d.private))) else { return };
        let web = self.st(|s| s.tabs.iter().filter(|t| t.private == private).find_map(|t| t.web.clone()));
        let Some(web) = web else { return self.say("Open a page first, then press Resume") };
        let me = self.retain();
        let go = RcBlock::new(move |d: NonNull<WKDownload>| {
            let d = unsafe { d.as_ref() };
            me.adopt_download(d);
            me.st(|s| {
                s.downloads.push((d.retain(), id));
                s.desk.stage(id, Stage::Running);
            });
            me.refresh_soon();
        });
        match std::fs::read(self.resume_file(id)) {
            Ok(bytes) => unsafe { web.resumeDownloadFromResumeData_completionHandler(&NSData::with_bytes(&bytes), &go) },
            // Nothing to go on with, so start again.
            Err(_) if core::is_web(&url) => {
                self.st(|s| s.desk.down(id).map(|d| (d.got, d.total) = (0, 0)));
                let Some(u) = NSURL::URLWithString(&ns(&url)) else { return };
                unsafe { web.startDownloadUsingRequest_completionHandler(&NSURLRequest::requestWithURL(&u), &go) };
            }
            Err(_) => self.say("Start this one again from its page"),
        }
        let _ = std::fs::remove_file(self.resume_file(id));
    }

    fn download_button(&self, what: &str, id: u64) {
        let Some((path, on)) = self.st(|s| s.desk.down(id).map(|d| (d.path.clone(), d.on()))) else { return };
        let text = path.to_string_lossy().into_owned();
        match what {
            "pause" => self.pause_download(id, Stage::Paused),
            "resume" => self.resume_download(id),
            "stop" => {
                if on {
                    self.pause_download(id, Stage::Paused);
                }
                let _ = std::fs::remove_file(&path);
                let _ = std::fs::remove_file(self.resume_file(id));
                self.st(|s| {
                    s.desk.downs.retain(|d| d.id != id);
                    s.desk.save_downs();
                });
            }
            "open" | "show" if !path.exists() => self.say("That file was moved or deleted"),
            "open" => {
                NSWorkspace::sharedWorkspace().openURL(&NSURL::fileURLWithPath(&ns(&text)));
            }
            "show" => {
                NSWorkspace::sharedWorkspace().selectFile_inFileViewerRootedAtPath(Some(&ns(&text)), &ns(""));
            }
            _ => {}
        }
    }

    fn leave(&self) {
        if self.st(|s| s.leaving.take()).is_some() {
            NSApplication::sharedApplication(self.mtm()).replyToApplicationShouldTerminate(true);
        }
    }

    // ---- clock, calendar, mountain and earlier tabs

    /// One tab is enough for each of these pages.
    fn open_own(&self, url: &str) {
        match self.st(|s| s.tabs.iter().find(|t| t.url.trim_end_matches('/') == url && !t.private).map(|t| t.id)) {
            Some(id) => self.select(id),
            None => self.open_tab(url, false, false),
        }
    }

    fn desk_tick(&self, n: u64, visible: bool) {
        let local = local_time();
        let front = visible && NSApplication::sharedApplication(self.mtm()).isActive();
        let (away, moved) = (idle() > 120.0, self.st(|s| {
            let mut moved = false;
            for (d, id) in &s.downloads {
                // WKDownload has reported its progress like this since macOS 11.3.
                let p: Option<Retained<NSObject>> = unsafe { msg_send![&**d, progress] };
                if let Some(p) = p {
                    let (got, total): (i64, i64) = unsafe { (msg_send![&*p, completedUnitCount], msg_send![&*p, totalUnitCount]) };
                    s.desk.progress(*id, got.max(0) as u64, total.max(0) as u64);
                    moved = true;
                }
            }
            moved
        }));
        if moved {
            self.refresh_soon();
        }
        let found = self.st(|s| {
            let now = s.tabs.iter().find(|t| t.id == s.active && !t.private).map(|t| (t.url.clone(), t.title.clone(), !t.audible.is_empty()));
            let here = now.as_ref().filter(|t| front && (!away || t.2 || !core::is_web(&t.0))).map(|t| (t.0.as_str(), t.1.as_str()));
            s.desk.tick(&s.settings, &desk::Now { local, utc: core::now(), page: here }, local_at);
            if s.ready && n % 10 == 4 {
                let keep: Vec<&Tab> = s.tabs.iter().filter(|t| !t.private).collect();
                let pages: Vec<Page> = keep.iter().map(|t| t.page()).collect();
                s.desk.remember(&s.settings, &pages, keep.iter().position(|t| t.id == s.active).unwrap_or(usize::MAX), local);
            }
            let found = s.desk.take(&mut s.settings);
            if s.desk.wants(&s.settings) {
                s.desk.refresh(&s.settings, local_at);
            }
            found
        });
        if found {
            self.change(|_| ());
            // The settings say what was found.
            let webs: Vec<_> = self.st(|s| s.tabs.iter().filter(|t| t.url.starts_with(core::SETTINGS)).filter_map(|t| t.web.clone()).collect());
            webs.iter().for_each(|w| unsafe {
                w.reload();
            });
        }
        if visible {
            if let Some((web, js)) = self.st(|s| {
                let id = s.active;
                let (url, web) = s.tabs.iter().find(|t| t.id == id && !t.private && !t.loading).and_then(|t| Some((t.url.clone(), t.web.clone()?)))?;
                Some((web, s.desk.freshen(id, &url, &s.settings, local)?))
            }) {
                self.eval(&web, &js, None);
            }
        }
        // Downloads that were cut off when Peak closed go on.
        if n == 4 {
            let waiting: Vec<u64> = self.st(|s| s.desk.downs.iter().filter(|d| d.stage == Stage::Waiting).map(|d| d.id).collect());
            for id in waiting {
                self.resume_download(id);
            }
        }
    }

    // ---- messages and dialogs

    /// Shows a short note under the window title.
    fn say(&self, text: &str) {
        self.st(|s| {
            s.message = text.into();
            s.message_ticks = 5;
        });
        self.refresh_soon();
    }

    /// Returns the index of the button that was pressed.
    fn dialog(&self, title: &str, text: &str, buttons: &[&str], extra: Option<&NSTextField>) -> isize {
        self.dialog_with(title, text, buttons, extra.map(|f| -> &NSView { f }))
    }
    fn dialog_with(&self, title: &str, text: &str, buttons: &[&str], extra: Option<&NSView>) -> isize {
        let a = NSAlert::new(self.mtm());
        a.setMessageText(&ns(title));
        // Very long texts would push the buttons off the screen.
        a.setInformativeText(&ns(&text.chars().take(1500).collect::<String>()));
        for b in buttons {
            a.addButtonWithTitle(&ns(b));
        }
        if let Some(v) = extra {
            a.setAccessoryView(Some(v));
            a.window().setInitialFirstResponder(Some(v));
        }
        a.runModal() - NSAlertFirstButtonReturn
    }

    // ---- once a second

    fn tick(&self) {
        let n = self.st(|s| {
            s.ticks += 1;
            if s.message_ticks > 0 {
                s.message_ticks -= 1;
                if s.message_ticks == 0 {
                    s.message.clear();
                    return (s.ticks, true);
                }
            }
            (s.ticks, false)
        });
        let visible = self.ui().window.occlusionState().contains(NSWindowOcclusionState::Visible);
        if n.1 {
            self.refresh_soon();
        }
        if visible {
            if self.active_web().is_some_and(|w| self.pull(&w)) {
                self.refresh_soon();
            }
            if n.0 % 4 == 0 {
                self.measure();
            }
        }
        if self.st(|s| s.scripts_stale) {
            self.install_scripts();
        }
        let titles = TITLES.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default();
        if !titles.is_empty() {
            self.st(|s| {
                for (id, title) in titles {
                    // Once it has loaded, the page's own title counts.
                    if let Some(t) = s.tabs.iter_mut().find(|t| t.id == id && t.web.is_none()) {
                        t.title = title;
                    }
                }
            });
            self.refresh_soon();
        }
        if ICON_READY.swap(false, Ordering::AcqRel) {
            self.st(|s| s.icons.retain(|_, i| i.is_some()));
            self.refresh_soon();
        }
        if LIST_READY.swap(false, Ordering::AcqRel) {
            self.use_big_list(false);
        }
        self.extra_tick(n.0);
        self.desk_tick(n.0, visible);
        if n.0 % 10 == 0 {
            self.manage_sleep();
        }
        if n.0 % 20 == 0 {
            self.save_all();
        }
    }

    fn measure(&self) {
        let webs: Vec<_> = self.st(|s| s.tabs.iter().filter_map(|t| t.web.clone()).collect());
        let mut pids = BTreeSet::from([std::process::id() as i32]);
        for w in &webs {
            // Not public API, so check before asking. Without it only the
            // browser itself is counted.
            unsafe {
                if responds(w, sel!(_webProcessIdentifier)) {
                    pids.insert(msg_send![&**w, _webProcessIdentifier]);
                }
                if responds(w, sel!(_gpuProcessIdentifier)) {
                    pids.insert(msg_send![&**w, _gpuProcessIdentifier]);
                }
            }
        }
        pids.remove(&0);
        let total: u64 = pids.into_iter().map(footprint).sum();
        if core::megabytes(self.st(|s| std::mem::replace(&mut s.memory, total))) != core::megabytes(total) {
            self.refresh_soon();
        }
    }

    // ---- drawing

    /// Redraws once after the current event, however many changes there were.
    fn refresh_soon(&self) {
        if !self.st(|s| std::mem::replace(&mut s.refresh_queued, true)) {
            unsafe { self.performSelector_withObject_afterDelay(sel!(refreshUI:), None, 0.0) };
        }
    }

    fn is_dark(&self) -> bool {
        let app = NSApplication::sharedApplication(self.mtm());
        let asked = self.st(|s| s.settings.dark) || app.effectiveAppearance().name().to_string().contains("Dark");
        self.use_theme().is_dark(asked)
    }

    fn make_look(&self) -> Look {
        let ui = self.ui();
        let web = self.active_web();
        let dark = self.is_dark();
        let width = ui.top.bounds().size.width;
        let full_screen = ui.window.styleMask().contains(NSWindowStyleMask::FullScreen);
        let focused = ui.window.isKeyWindow();
        let editing = ui.address.currentEditor().is_some();
        let (back, forward, progress) = web.as_ref().map_or((false, false, 0.0), |w| unsafe {
            (w.canGoBack(), w.canGoForward(), w.estimatedProgress())
        });
        self.st(|s| {
            let waiting: Vec<u64> = s.tabs.iter().filter(|t| t.queued).map(|t| t.id).collect();
            let tab = |t: &Tab| {
                let title = if !t.title.is_empty() {
                    t.title.clone()
                } else if t.url == core::START {
                    "New Tab".into()
                } else {
                    core::site(&t.url).unwrap_or_else(|| "Loading".into())
                };
                // On a ladder of accounts, the address says more than "Inbox".
                let account = core::google_app(&t.url).filter(|_| t.parent.is_some()).and_then(|(_, n)| {
                    let list = &s.settings.accounts;
                    list.iter().find(|a| a.0 == n && list.len() > 1).map(|a| a.1.clone())
                });
                let title = account.unwrap_or(title);
                // The small player is still YouTube.
                let site = core::site(&core::lasting(&t.url));
                TabLook {
                    id: t.id,
                    title,
                    site,
                    active: t.id == s.active,
                    asleep: t.web.is_none(),
                    pinned: t.pinned,
                    private: t.private,
                    sound: !t.audible.is_empty(),
                    muted: t.muted,
                    queued: waiting.iter().position(|id| *id == t.id).map(|i| i + 1),
                    kids: vec![],
                }
            };
            let tabs = s
                .tabs
                .iter()
                .filter(|t| t.parent.is_none() && s.extra.peek != Some(t.id))
                .map(|t| TabLook { kids: s.tabs.iter().filter(|k| k.parent == Some(t.id)).map(tab).collect(), ..tab(t) })
                .collect();
            let now = s.tabs.iter().find(|t| t.id == s.active);
            let url = now.map_or("", |t| t.url.as_str());
            let lasting = core::lasting(url);
            let site = core::site(&lasting);
            let set = &s.settings;
            let listed = |l: &BTreeSet<String>| site.as_ref().is_some_and(|h| l.contains(h));
            let speed = now.map_or(1.0, |t| t.speed);
            Look {
                width,
                dark,
                full_screen,
                focused,
                private: now.is_some_and(|t| t.private),
                open_stack: s.open_stack,
                tabs,
                hover: s.hover,
                pressed: s.pressed,
                can_back: back,
                can_forward: forward,
                loading: now.is_some_and(|t| t.loading),
                progress,
                is_site: site.is_some(),
                insecure: url.starts_with("http://"),
                shield: set.ads_blocked && !listed(&set.ads_off),
                js_off: listed(&set.js_off),
                starred: s.bookmarks.iter().any(|b| b.url == lasting),
                dark_sites: set.dark,
                speed: (speed != 1.0 || now.is_some_and(|t| t.media_frame.is_some())).then(|| format!("{speed}×")),
                memory: core::megabytes(s.memory),
                downloads: s.desk.arrow(),
                editing,
                finding: s.finding,
                find_note: s.find_note.clone(),
                key: now.is_some_and(|t| t.login.as_ref().is_some_and(|(_, h)| s.extra.has_login(h))),
                answer: s.extra.answer.clone(),
                player: if core::is_player(url) {
                    Some(true)
                } else if core::is_video(url) {
                    Some(false)
                } else {
                    youtube(url).then_some(set.light_video)
                },
                ..Look::default()
            }
        })
    }

    fn refresh(&self) {
        self.st(|s| s.refresh_queued = false);
        let ui = self.ui();
        self.theme_changed();
        let mut look = self.make_look();
        self.animate(&mut look);
        let scene = look::scene(&look);
        self.load_icons(&look);
        let icons = self.st(|s| s.icons.clone());
        let c = look::colors(look.dark, look.private);
        let recolor = self.st(|s| std::mem::replace(&mut s.ink, c.text)) != c.text;
        let ink = color(look::Rgba(c.text, 1.0));
        for field in [&**ui.address, &*ui.find_field].into_iter().filter(|_| recolor) {
            field.setTextColor(Some(&ink));
        }
        ui.address.setFrame(area(&scene.address));
        ui.find_field.setFrame(area(&scene.find));
        ui.find_field.setHidden(!look.finding);
        if !look.editing {
            let url = self.active_tab(|t| core::pretty(&t.url)).unwrap_or_default();
            ui.address.setStringValue(&ns(&url));
        }
        let title = self.active_tab(|t| t.title.clone()).filter(|t| !t.is_empty()).unwrap_or("Peak".into());
        if ui.window.title().to_string() != title {
            ui.window.setTitle(&ns(&title));
        }
        ui.window.setBackgroundColor(Some(&color(look::Rgba(c.strip, 1.0))));
        self.place_window_buttons(look.full_screen);

        let size = ui.window.contentView().map_or(NSSize::new(0.0, 0.0), |v| v.bounds().size);
        let stairs = look.open_stack.and_then(|id| look::stack(&look, id));
        ui.stack.setHidden(stairs.is_none());
        if let Some((at, s)) = stairs {
            ui.stack.setFrame(rect(at.x, size.height - at.y - at.h, at.w, at.h));
            ui.stack.show(s, &icons);
        }
        let message = self.st(|s| s.message.clone());
        ui.toast.setHidden(message.is_empty());
        if !message.is_empty() {
            let (w, h, s) = look::toast(&message, look.dark);
            let in_now = self.arrive(&ui.toast, Move::Toast);
            ui.toast.setFrame(rect(((size.width - w) / 2.0).round(), 24.0 + (in_now - 1.0) * 18.0, w, h));
            ui.toast.show(s, &icons);
        }
        ui.top.show(scene, &icons);
        self.draw_extras(&look, size);
        self.keep_moving();
        if look.loading && !self.st(|s| std::mem::replace(&mut s.progress_queued, true)) {
            unsafe { self.performSelector_withObject_afterDelay(sel!(progressTick:), None, 0.2) };
        }
    }

    /// Centres close, minimise and zoom in the tab bar, which is taller than a
    /// normal title bar.
    fn place_window_buttons(&self, full_screen: bool) {
        let w = &self.ui().window;
        let buttons: Vec<_> = [NSWindowButton::CloseButton, NSWindowButton::MiniaturizeButton, NSWindowButton::ZoomButton]
            .into_iter()
            .filter_map(|b| w.standardWindowButton(b))
            .collect();
        let bar = buttons.first().and_then(|b| unsafe { b.superview() }).and_then(|v| unsafe { v.superview() });
        let hide = self.st(|s| s.extra.focus && !s.extra.focus_out && !s.finding);
        for b in &buttons {
            b.setHidden(hide && !full_screen);
        }
        let Some(bar) = bar.filter(|_| !full_screen) else { return };
        let tall = look::TABS_H;
        let want = rect(0.0, w.frame().size.height - tall, w.frame().size.width, tall);
        if bar.frame() != want {
            bar.setFrame(want);
        }
        for (i, b) in buttons.iter().enumerate() {
            let at = NSPoint::new(14.0 + i as f64 * 20.0, ((tall - b.frame().size.height) / 2.0).round());
            if b.frame().origin != at {
                b.setFrameOrigin(at);
            }
        }
    }

    fn layout(&self) {
        let Some(ui) = self.ivars().ui.get() else { return };
        let Some(content) = ui.window.contentView() else { return };
        let NSSize { width: w, height: h } = content.bounds().size;
        let top = look::height(self.st(|s| s.finding));
        // In focus mode only a thin edge stays, and the bar slides over the page.
        let (focus, out) = self.st(|s| (s.extra.focus, s.extra.focus_out || s.finding));
        let seen = if focus && !out { 4.0 } else { top };
        ui.top.setFrame(rect(0.0, h - seen, w, seen));
        ui.page.setFrame(rect(0.0, 0.0, w, if focus { h } else { h - top }));
        self.place_panes();
        // Straight away, so nothing lags behind while the window is resized.
        self.refresh();
    }

    // ---- site icons

    fn icon_path(&self, site: &str) -> Option<PathBuf> {
        let ok = site.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') && !site.starts_with('.');
        (ok && !site.is_empty()).then(|| self.file("icons").join(site))
    }

    /// Reads the icons this look needs, once each.
    fn load_icons(&self, look: &Look) {
        let sites: BTreeSet<&String> =
            look.tabs.iter().flat_map(|t| std::iter::once(t).chain(&t.kids)).filter_map(|t| t.site.as_ref()).collect();
        for site in sites {
            if self.st(|s| s.icons.contains_key(site)) {
                continue;
            }
            let bytes = self.icon_path(site).and_then(|p| std::fs::read(p).ok());
            let image = bytes
                .filter(|b| core::picture_type(b).is_some())
                .and_then(|b| NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&b)));
            self.st(|s| {
                if s.icons.len() > 300 {
                    s.icons.clear();
                }
                s.icons.insert(site.clone(), image);
            });
        }
    }

    fn fetch_icon(&self, web: &WKWebView, href: &str) {
        let info = self.tab_by_web(web, |t| (core::site(&core::lasting(&t.url)), t.private));
        let Some((Some(site), false)) = info else { return };
        let Some(path) = self.icon_path(&site) else { return };
        let first = self.st(|s| s.icons_asked.insert(site));
        if !first || path.exists() || !href.starts_with("https://") {
            return;
        }
        let href = href.to_string();
        std::thread::spawn(move || {
            let out = std::process::Command::new("/usr/bin/curl")
                .args(["-fsSL", "--proto", "=https", "--proto-redir", "=https", "--max-time", "15"])
                .args(["--max-filesize", "400000", "--url", &href])
                .output();
            let Ok(out) = out else { return };
            if out.status.success() && core::picture_type(&out.stdout).is_some() {
                let _ = std::fs::create_dir_all(path.parent().unwrap_or(&path));
                if std::fs::write(&path, &out.stdout).is_ok() {
                    ICON_READY.store(true, Ordering::Release);
                }
            }
        });
    }

    fn serve_icon(&self, task: &ProtocolObject<dyn WKURLSchemeTask>, url: &NSURL, site: &str) {
        // Websites must not be able to ask which icons, and so which visits, exist.
        let asked_by = unsafe { task.request() }.mainDocumentURL().and_then(|u| u.scheme());
        let ours = asked_by.is_some_and(|s| s.to_string() == "peak");
        let bytes = self.icon_path(site).filter(|_| ours).and_then(|p| std::fs::read(p).ok()).unwrap_or_default();
        unsafe {
            let Some(kind) = core::picture_type(&bytes) else {
                task.didFailWithError(&NSError::new(-1, &ns("PeakNoIcon")));
                return;
            };
            task.didReceiveResponse(&NSURLResponse::initWithURL_MIMEType_expectedContentLength_textEncodingName(
                NSURLResponse::alloc(),
                url,
                Some(&ns(kind)),
                bytes.len() as isize,
                None,
            ));
            task.didReceiveData(&NSData::with_bytes(&bytes));
            task.didFinish();
        }
    }

    // ---- the mouse

    fn hover(&self, from: Kind, spot: Option<Spot>) {
        let (changed, leave) = self.st(|s| {
            if s.dragging.is_some() {
                return (false, false);
            }
            let mut changed = std::mem::replace(&mut s.hover, spot) != spot;
            let keep = match (from, spot) {
                (Kind::Stack, Some(_)) => true,
                (_, Some(Spot::Tab(id) | Spot::CloseTab(id))) => {
                    let stack = s.tabs.iter().any(|t| t.parent == Some(id));
                    if stack && s.open_stack != Some(id) {
                        s.open_stack = Some(id);
                        changed = true;
                    }
                    stack
                }
                _ => false,
            };
            s.stack_keep = keep;
            (changed, !keep && s.open_stack.is_some())
        });
        self.hover_focus(from, spot);
        if leave {
            // A moment of grace, to cross from the tab to its stairs.
            unsafe { self.performSelector_withObject_afterDelay(sel!(hideStack:), None, 0.3) };
        }
        if changed {
            let tip = spot.map(|s| look::tip(s, &self.make_look())).filter(|t| !t.is_empty());
            let ui = self.ui();
            let view = match from {
                Kind::Stack => &ui.stack,
                Kind::Veil => &ui.veil,
                Kind::Command => &ui.command,
                Kind::Ask => &ui.ask,
                Kind::Divider => &ui.divider,
                Kind::Preview => &ui.preview,
                Kind::Cover | Kind::Motif => &ui.cover,
                _ => &ui.top,
            };
            view.setToolTip(tip.map(|t| ns(&t)).as_deref());
            self.refresh_soon();
        }
    }

    fn mouse_down(&self, view: &Canvas, spot: Spot, e: &NSEvent) {
        let window = &self.ui().window;
        match (view.ivars().kind, spot) {
            (Kind::Top, Spot::Empty) if e.clickCount() == 2 => window.performZoom(None),
            (Kind::Top, Spot::Empty) => window.performWindowDragWithEvent(e),
            (Kind::Top, Spot::Address) => self.focus_address(),
            (Kind::Top, Spot::Tab(id)) => {
                self.tab_pressed(id, e.clickCount() > 1);
                self.st(|s| s.dragging = Some(id));
            }
            _ => {
                self.st(|s| s.pressed = Some(spot));
                self.refresh_soon();
            }
        }
    }

    fn mouse_dragged(&self, from: Kind, x: f64, e: &NSEvent) {
        if from == Kind::Divider {
            self.drag_divider(e);
            return;
        }
        if let Some(id) = self.st(|s| s.dragging) {
            let to = look::tab_index_at(&self.make_look(), x);
            self.st(|s| {
                let fronts = s.tabs.iter().filter(|t| t.parent.is_none()).map(|t| t.pinned).collect::<Vec<_>>();
                let pinned = s.tabs.iter().any(|t| t.id == id && t.pinned);
                if fronts.get(to) == Some(&pinned) {
                    s.move_front(id, to);
                }
            });
            self.refresh_soon();
        }
    }

    fn mouse_up(&self, view: &Canvas, spot: Spot, e: &NSEvent) {
        let pressed = self.st(|s| {
            s.dragging = None;
            s.pressed.take()
        });
        self.refresh_soon();
        if pressed != Some(spot) {
            return;
        }
        match spot {
            Spot::Tab(id) => {
                self.st(|s| s.open_stack = None);
                self.select(id);
            }
            Spot::CloseTab(id) if e.modifierFlags().contains(NSEventModifierFlags::Command) => self.close_stack(id),
            Spot::CloseTab(id) => self.close_one(id),
            Spot::NewTab => self.open_tab(core::START, false, false),
            Spot::Back => menu!(self, pageBack:),
            Spot::Forward => menu!(self, pageForward:),
            Spot::Reload => menu!(self, reloadOrStop:),
            Spot::Site => NSMenu::popUpContextMenu_withEvent_forView(&self.site_menu(), e, view),
            Spot::Star => menu!(self, toggleBookmark:),
            Spot::Reader => self.reader(),
            Spot::Speed => menu!(self, cycleSpeed:),
            Spot::Player => self.switch_player(),
            Spot::Downloads => menu!(self, showDownloads:),
            Spot::Moon => menu!(self, toggleDark:),
            Spot::Memory => {
                menu!(self, sleepOthers:);
                self.say("Other tabs are asleep");
            }
            Spot::Settings => menu!(self, showSettings:),
            Spot::FindPrev => self.find(true),
            Spot::FindNext => self.find(false),
            Spot::FindClose => self.hide_find(),
            Spot::Key => self.fill_login(view, e),
            Spot::Answer(n) => self.answer(n),
            Spot::Item(n) => self.command_run(n),
            Spot::Play => self.play_preview(),
            Spot::Reveal => self.uncover(),
            Spot::PeekOpen => self.keep_peek(),
            Spot::PeekClose => self.close_peek(),
            Spot::Address | Spot::Empty | Spot::Divider => {}
        }
    }

    fn right_click(&self, view: &Canvas, spot: Spot, e: &NSEvent) {
        let (Spot::Tab(id) | Spot::CloseTab(id)) = spot else { return };
        self.select(id);
        let mtm = self.mtm();
        let m = NSMenu::new(mtm);
        let none = NSEventModifierFlags::empty();
        let line = || m.addItem(&NSMenuItem::separatorItem(mtm));
        add_item(mtm, &m, "Pin Tab", sel!(togglePin:), "", none, 0);
        add_item(mtm, &m, "Mute Tab", sel!(toggleMute:), "", none, 0);
        add_item(mtm, &m, "Keep This Tab Awake", sel!(toggleKeepAwake:), "", none, 0);
        line();
        add_item(mtm, &m, "Close Tab", sel!(closeTab:), "", none, 0);
        add_item(mtm, &m, "Close Other Tabs", sel!(closeOthers:), "", none, 0);
        line();
        add_item(mtm, &m, "Reopen Closed Tab", sel!(reopenTab:), "", none, 0);
        NSMenu::popUpContextMenu_withEvent_forView(&m, e, view);
    }

    fn site_menu(&self) -> Retained<NSMenu> {
        let mtm = self.mtm();
        let m = NSMenu::new(mtm);
        let none = NSEventModifierFlags::empty();
        add_item(mtm, &m, "Allow Ads on This Site", sel!(toggleSiteAds:), "", none, 0);
        add_item(mtm, &m, "Turn Off JavaScript on This Site", sel!(toggleSiteJS:), "", none, 0);
        add_item(mtm, &m, "Keep This Site Light", sel!(toggleSiteDark:), "", none, 0);
        m.addItem(&NSMenuItem::separatorItem(mtm));
        add_item(mtm, &m, "Zap Part of This Page…", sel!(zapElement:), "", none, 0);
        add_item(mtm, &m, "Show Hidden Parts on This Site", sel!(unzapSite:), "", none, 0);
        m.addItem(&NSMenuItem::separatorItem(mtm));
        add_item(mtm, &m, "Copy Clean Link", sel!(copyLink:), "", none, 0);
        m
    }

    /// The cat or the keyboard mode was switched, or the theme is another one.
    fn fun_changed(&self) {
        self.install_scripts();
        if self.st(|s| s.settings.cat < 2) {
            let webs: Vec<_> = self.st(|s| s.tabs.iter().filter(|t| core::is_web(&t.url)).filter_map(|t| t.web.clone()).collect());
            webs.iter().for_each(|w| self.eval(w, "globalThis.peakCatAway&&peakCatAway()", None));
        }
    }

    /// A control on the settings page was clicked.
    fn setting(&self, web: &WKWebView, name: &str) {
        match self.st(|s| s.desk.press(name, &mut s.settings)) {
            desk::Then::Other => {}
            desk::Then::Say(text) => return self.say(text),
            then => {
                self.change(|_| ());
                match then {
                    desk::Then::Open(pages) => {
                        // Those that are open already stay as they are.
                        let open: Vec<String> = self.st(|s| s.tabs.iter().map(|t| core::lasting(&t.url)).collect());
                        let pages: Vec<Page> = pages.into_iter().filter(|p| !open.contains(&p.url)).collect();
                        self.add_pages(&pages);
                        self.say(&match pages.len() {
                            0 => "All of those are open already".to_string(),
                            1 => "1 tab is back".to_string(),
                            n => format!("{n} tabs are back"),
                        });
                        self.refresh_soon();
                        return;
                    }
                    desk::Then::Down(what, id) => self.download_button(&what, id),
                    _ => {}
                }
                self.fun_changed();
                unsafe { web.reload() };
                return;
            }
        }
        let (key, value) = name.split_once('-').unwrap_or((name, ""));
        let n: u64 = value.parse().unwrap_or(0);
        match key {
            "dark" => menu!(self, toggleDark:),
            "lite" => menu!(self, toggleLite:),
            "theme" | "night" | "motion" => {
                self.change(|s| match key {
                    "theme" => s.theme = n.min(99) as u8,
                    "night" => s.theme_night = (n < 99).then_some(n as u8),
                    _ => s.motion = !s.motion,
                });
                // Every built-in page is drawn again, this one too.
                self.st(|s| s.extra.redraw_pages = true);
                return;
            }
            "jokes" => self.edit_jokes(),
            "name" => {
                self.ask_name();
                return;
            }
            "video" => menu!(self, toggleLightVideo:),
            "stack" => menu!(self, toggleStack:),
            "one" => menu!(self, toggleOneSound:),
            "queue" => self.change(|s| s.queue = !s.queue),
            "sponsors" => {
                self.change(|s| s.sponsors = !s.sponsors);
                self.install_scripts();
            }
            "memory" => {
                self.change(|s| s.page_memory = !s.page_memory);
                self.install_scripts();
            }
            "splash" => self.change(|s| s.splash = !s.splash),
            "swipes" => {
                self.change(|s| s.swipes = !s.swipes);
                self.install_scripts();
            }
            "guess" => self.change(|s| s.guess = !s.guess),
            "early" => {
                self.change(|s| s.early = n.min(2) as u8);
                self.install_scripts();
            }
            "eager" => self.change(|s| s.eager = !s.eager),
            "heavy" => {
                self.change(|s| s.heavy = !s.heavy);
                self.use_ads(false);
            }
            "unlearn" | "forget" => {
                self.st(|s| {
                    if key == "forget" {
                        s.habits.hide(value);
                    } else {
                        s.habits.clear();
                    }
                    s.history_changed = true;
                });
                self.save_all();
                self.say(if key == "forget" { "Won't guess that one again" } else { "Forgot everything about your habits" });
            }
            "logins" => self.change(|s| s.save_logins = !s.save_logins),
            "saver" => {
                self.change(|s| s.saver = n.min(100) as u32);
                self.battery_changed();
            }
            "ladder" => {
                self.change(|s| s.ladder = !s.ladder);
                self.install_scripts();
            }
            "cookies" => menu!(self, toggleCookies:),
            "links" => menu!(self, toggleCleanLinks:),
            "ads" => {
                self.change(|s| s.ads_blocked = !s.ads_blocked);
                self.install_scripts();
                self.apply_rules();
            }
            "sleep" => self.change(|s| s.sleep_secs = n),
            "live" => {
                self.change(|s| s.live_limit = (n as usize).clamp(2, 50));
                self.manage_sleep();
            }
            "lists" => {
                self.change(|s| s.lists = n.min(2) as u8);
                self.use_big_list(false);
            }
            "search" => self.change(|s| s.google = n == 1),
            "clear" => self.clear_data(),
            "import" => self.import_bookmarks(),
            _ => self.extra_setting(key, n),
        }
        // Lite mode rebuilds the page itself.
        if key != "lite" {
            unsafe { web.reload() };
        }
    }

    // ---- building the window and menus

    fn make_ui(&self, mtm: MainThreadMarker) -> Ui {
        let t: &AnyObject = self;
        let window = unsafe {
            let w = NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                rect(0.0, 0.0, 1180.0, 760.0),
                NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Closable
                    | NSWindowStyleMask::Miniaturizable
                    | NSWindowStyleMask::Resizable
                    | NSWindowStyleMask::FullSizeContentView,
                NSBackingStoreType::Buffered,
                false,
            );
            w.setReleasedWhenClosed(false);
            w
        };
        window.setTitle(&ns("Peak"));
        window.setTitleVisibility(NSWindowTitleVisibility::Hidden);
        window.setTitlebarAppearsTransparent(true);
        window.setContentMinSize(NSSize::new(640.0, 420.0));
        window.setTabbingMode(NSWindowTabbingMode::Disallowed);
        window.center();
        window.setFrameAutosaveName(&ns("PeakMain"));
        window.setDelegate(Some(ProtocolObject::from_ref(self)));

        let page = NSView::initWithFrame(NSView::alloc(mtm), rect(0.0, 0.0, 100.0, 30.0));
        let top = Canvas::new(Kind::Top, self, mtm);
        let stack = Canvas::new(Kind::Stack, self, mtm);
        let toast = Canvas::new(Kind::Toast, self, mtm);
        let veil = Canvas::new(Kind::Veil, self, mtm);
        let command = Canvas::new(Kind::Command, self, mtm);
        let ask = Canvas::new(Kind::Ask, self, mtm);
        let divider = Canvas::new(Kind::Divider, self, mtm);
        let preview = Canvas::new(Kind::Preview, self, mtm);
        let cover = Canvas::new(Kind::Cover, self, mtm);
        let motif = Canvas::new(Kind::Motif, self, mtm);
        cover.addSubview(&motif);
        for v in [&cover, &preview, &stack, &toast, &veil, &command, &ask, &divider] {
            v.setHidden(true);
        }
        if let Some(content) = window.contentView() {
            // Layers let the stairs and messages sit above the web page.
            content.setWantsLayer(true);
            content.addSubview(&page);
            for v in [&cover, &preview, &divider, &veil, &top, &stack, &ask, &command, &toast] {
                content.addSubview(v);
            }
        }

        let address: Retained<AddressField> =
            unsafe { msg_send![AddressField::alloc(mtm), initWithFrame: rect(0.0, 0.0, 300.0, 18.0)] };
        address.setPlaceholderString(Some(&ns("Search or type an address")));
        address.setTag(1);
        plain_field(&address, t, sel!(addressEntered:));
        unsafe { address.setDelegate(Some(ProtocolObject::from_ref(self))) };
        let find_field = NSTextField::textFieldWithString(&ns(""), mtm);
        find_field.setPlaceholderString(Some(&ns("Find on page")));
        find_field.setTag(2);
        find_field.setHidden(true);
        plain_field(&find_field, t, sel!(findNext:));
        unsafe { find_field.setDelegate(Some(ProtocolObject::from_ref(self))) };
        let command_field = NSTextField::textFieldWithString(&ns(""), mtm);
        command_field.setPlaceholderString(Some(&ns("Tabs, bookmarks, history, commands or a sum")));
        command_field.setTag(3);
        plain_field(&command_field, t, sel!(commandEntered:));
        command_field.setFont(Some(&NSFont::systemFontOfSize(17.0)));
        unsafe { command_field.setDelegate(Some(ProtocolObject::from_ref(self))) };
        command.addSubview(&command_field);
        top.addSubview(&address);
        top.addSubview(&find_field);

        let controller = unsafe { WKUserContentController::new(mtm) };
        unsafe {
            controller.addScriptMessageHandler_contentWorld_name(
                ProtocolObject::from_ref(self),
                &WKContentWorld::defaultClientWorld(mtm),
                &ns("peak"),
            )
        };
        // The engine is Safari's, so say so. Many sites serve broken pages otherwise.
        // Apps get the WebKit inside macOS, which can be older than the Safari app,
        // so the version comes from WebKit itself.
        let webkit = NSBundle::bundleWithPath(&ns("/System/Library/Frameworks/WebKit.framework"))
            .and_then(|b| b.objectForInfoDictionaryKey(&ns("CFBundleVersion")))
            .and_then(|v| v.downcast::<NSString>().ok())
            .map_or(String::new(), |v| v.to_string());
        let version = core::safari_version(&webkit);
        let user_agent = ns(&format!("Version/{version} Safari/605.1.15"));

        Ui {
            window, top, stack, toast, veil, command, ask, divider, preview, cover, motif, page, address, find_field, command_field, controller,
            user_agent,
        }
    }

    fn validate_item(&self, item: &NSMenuItem) -> bool {
        let Some(action) = item.action() else { return true };
        let (url, awake, speed, keep) =
            self.active_tab(|t| (t.url.clone(), t.web.is_some(), t.speed, t.keep_awake)).unwrap_or_default();
        let site = core::site(&url);
        let s = self.st(|s| s.settings.clone());
        let tag = item.tag();
        let has = |set: &BTreeSet<String>| site.as_ref().is_some_and(|h| set.contains(h));
        let check = |on: bool| {
            item.setState(if on { NSControlStateValueOn } else { NSControlStateValueOff });
        };
        let is = |x: Sel| action == x;
        if is(sel!(toggleDark:)) {
            check(s.dark);
        } else if is(sel!(toggleLite:)) {
            check(s.lite);
        } else if is(sel!(toggleAds:)) {
            check(s.ads_blocked);
        } else if is(sel!(toggleSiteAds:)) {
            check(has(&s.ads_off));
            return site.is_some() && s.ads_blocked;
        } else if is(sel!(toggleSiteJS:)) {
            check(has(&s.js_off));
            return site.is_some();
        } else if is(sel!(setSleepAfter:)) {
            check(tag as u64 == s.sleep_secs);
        } else if is(sel!(setLiveLimit:)) {
            check(tag as usize == s.live_limit);
        } else if is(sel!(setSearch:)) {
            check((tag == 1) == s.google);
        } else if is(sel!(setSpeed:)) {
            check(tag == (speed * 100.0).round() as isize);
        } else if is(sel!(toggleKeepAwake:)) {
            check(keep);
        } else if is(sel!(toggleSiteDark:)) {
            check(has(&s.dark_off));
            return site.is_some() && s.dark;
        } else if is(sel!(toggleCleanLinks:)) {
            check(s.clean_links);
        } else if is(sel!(toggleCookies:)) {
            check(s.refuse_cookies);
        } else if is(sel!(toggleStack:)) {
            check(s.stack);
        } else if is(sel!(toggleOneSound:)) {
            check(s.one_sound);
        } else if is(sel!(toggleFocus:)) {
            check(self.st(|s| s.extra.focus));
        } else if is(sel!(toggleSplit:)) {
            check(self.st(|s| s.extra.split.is_some()));
        } else if is(sel!(toggleMini:)) {
            check(self.st(|s| s.extra.mini.is_some()));
        } else if is(sel!(highlight:)) || is(sel!(saveArticle:)) || is(sel!(citeBibtex:)) || is(sel!(citeApa:)) {
            return site.is_some() && awake;
        } else if is(sel!(toggleLightVideo:)) {
            check(s.light_video);
        } else if is(sel!(fullVideo:)) {
            return youtube(&url) || core::is_player(&url);
        } else if is(sel!(setTheme:)) {
            check(tag as u8 == s.theme);
        } else if is(sel!(setLists:)) {
            check(tag as u8 == s.lists);
        } else if is(sel!(unzapSite:)) {
            return site.as_ref().is_some_and(|h| s.zapped.contains_key(h));
        } else if is(sel!(zapElement:)) || is(sel!(copyLink:)) {
            return site.is_some() && awake;
        } else if is(sel!(togglePin:)) {
            check(self.st(|s| {
                let id = s.front();
                s.tabs.iter().any(|t| t.id == id && t.pinned)
            }));
        } else if is(sel!(toggleMute:)) {
            check(self.active_tab(|t| t.muted).unwrap_or(false));
        } else if is(sel!(reopenTab:)) {
            return self.st(|s| !s.closed.is_empty());
        } else if is(sel!(toggleBookmark:)) || is(sel!(toggleReader:)) {
            return site.is_some() && awake;
        }
        true
    }

    fn build_menu(&self, mtm: MainThreadMarker) {
        const C: NSEventModifierFlags = NSEventModifierFlags::Command;
        let cs = C | NSEventModifierFlags::Shift;
        let co = C | NSEventModifierFlags::Option;
        let cc = C | NSEventModifierFlags::Control;
        let ctl = NSEventModifierFlags::Control;
        let bar = NSMenu::new(mtm);
        let menu = |title: &str| {
            let item = NSMenuItem::new(mtm);
            let m = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(title));
            item.setSubmenu(Some(&m));
            bar.addItem(&item);
            m
        };
        let add = |m: &NSMenu, title: &str, action: Sel, key: &str, mods: NSEventModifierFlags, tag: isize| {
            add_item(mtm, m, title, action, key, mods, tag);
        };
        let line = |m: &NSMenu| m.addItem(&NSMenuItem::separatorItem(mtm));
        let sub = |m: &NSMenu, title: &str| add_submenu(mtm, m, title);

        let m = menu("Peak");
        add(&m, "About Peak", sel!(orderFrontStandardAboutPanel:), "", C, 0);
        line(&m);
        add(&m, "Settings…", sel!(showSettings:), ",", C, 0);
        let s = sub(&m, "Search With");
        add(&s, "Google", sel!(setSearch:), "", C, 1);
        add(&s, "DuckDuckGo", sel!(setSearch:), "", C, 2);
        add(&m, "Passwords", sel!(showPasswords:), "", C, 0);
        add(&m, "Back Up Now", sel!(backUpNow:), "", C, 0);
        add(&m, "Restore From Backup…", sel!(restoreBackup:), "", C, 0);
        add(&m, "Clear Browsing Data…", sel!(clearData:), "", C, 0);
        line(&m);
        add(&m, "Hide Peak", sel!(hide:), "h", C, 0);
        add(&m, "Hide Others", sel!(hideOtherApplications:), "h", co, 0);
        line(&m);
        add(&m, "Quit Peak", sel!(terminate:), "q", C, 0);

        let m = menu("File");
        add(&m, "New Tab", sel!(newTab:), "t", C, 0);
        add(&m, "New Private Tab", sel!(newPrivateTab:), "n", cs, 0);
        add(&m, "Reopen Closed Tab", sel!(reopenTab:), "t", cs, 0);
        add(&m, "Open Address…", sel!(openLocation:), "l", C, 0);
        line(&m);
        add(&m, "Close Tab", sel!(closeTab:), "w", C, 0);
        add(&m, "Close Other Tabs", sel!(closeOthers:), "w", co, 0);
        add(&m, "Close Window", sel!(performClose:), "w", cs, 0);
        line(&m);
        add(&m, "Show Downloads", sel!(showDownloads:), "l", co, 0);
        add(&m, "Print…", sel!(printPage:), "p", C, 0);

        let m = menu("Edit");
        add(&m, "Undo", sel!(undo:), "z", C, 0);
        add(&m, "Redo", sel!(redo:), "z", cs, 0);
        line(&m);
        add(&m, "Cut", sel!(cut:), "x", C, 0);
        add(&m, "Copy", sel!(copy:), "c", C, 0);
        add(&m, "Paste", sel!(paste:), "v", C, 0);
        add(&m, "Paste as Plain Text", sel!(pasteAsPlainText:), "v", cs, 0);
        add(&m, "Select All", sel!(selectAll:), "a", C, 0);
        add(&m, "Copy Clean Link to This Page", sel!(copyLink:), "c", cs, 0);
        line(&m);
        add(&m, "Command Bar…", sel!(showCommand:), "k", C, 0);
        add(&m, "Find on Page…", sel!(showFind:), "f", C, 0);
        add(&m, "Find Next", sel!(findNext:), "g", C, 0);
        add(&m, "Find Previous", sel!(findPrev:), "g", cs, 0);

        let m = menu("View");
        add(&m, "Reload", sel!(reloadPage:), "r", C, 0);
        add(&m, "Reader Mode", sel!(toggleReader:), "r", cs, 0);
        add(&m, "Focus Mode", sel!(toggleFocus:), "f", cs, 0);
        add(&m, "Split View", sel!(toggleSplit:), "\\", co, 0);
        line(&m);
        let s = add_submenu(mtm, &m, "Theme");
        for t in theme::ALL {
            add(&s, t.name(), sel!(setTheme:), "", C, t as isize);
        }
        add(&m, "Dark Mode for All Websites", sel!(toggleDark:), "d", cs, 0);
        add(&m, "Lite Mode (No Images, Fonts or Autoplay)", sel!(toggleLite:), "l", cs, 0);
        line(&m);
        add(&m, "Zoom In", sel!(zoomIn:), "=", C, 0);
        add(&m, "Zoom Out", sel!(zoomOut:), "-", C, 0);
        add(&m, "Actual Size", sel!(zoomReset:), "0", C, 0);
        line(&m);
        add(&m, "Full Screen", sel!(toggleFullScreen:), "f", cc, 0);

        let m = menu("Site");
        add(&m, "Allow Ads on This Site", sel!(toggleSiteAds:), "", C, 0);
        add(&m, "Turn Off JavaScript on This Site", sel!(toggleSiteJS:), "j", cs, 0);
        line(&m);
        add(&m, "Keep This Site Light", sel!(toggleSiteDark:), "", C, 0);
        line(&m);
        add(&m, "Zap Part of This Page…", sel!(zapElement:), "x", cs, 0);
        add(&m, "Show Hidden Parts on This Site", sel!(unzapSite:), "", C, 0);
        line(&m);
        add(&m, "Block Ads and Trackers Everywhere", sel!(toggleAds:), "", C, 0);
        add(&m, "Say No to Cookie Pop-Ups", sel!(toggleCookies:), "", C, 0);
        add(&m, "Remove Tracking From Links", sel!(toggleCleanLinks:), "", C, 0);

        let m = menu("Video");
        add(&m, "Light YouTube Player", sel!(toggleLightVideo:), "", C, 0);
        add(&m, "Mini Player", sel!(toggleMini:), "p", cs, 0);
        add(&m, "Play Next in Queue", sel!(playNext:), "n", co, 0);
        add(&m, "One Sound at a Time", sel!(toggleOneSound:), "", C, 0);
        add(&m, "Switch Between Player and Full YouTube", sel!(fullVideo:), "y", cs, 0);
        line(&m);
        add(&m, "Faster", sel!(faster:), ".", co, 0);
        add(&m, "Slower", sel!(slower:), ",", co, 0);
        line(&m);
        for v in SPEEDS {
            add(&m, &format!("{v}×"), sel!(setSpeed:), "", C, (v * 100.0) as isize);
        }

        let m = menu("History");
        add(&m, "Back", sel!(pageBack:), "[", C, 0);
        add(&m, "Forward", sel!(pageForward:), "]", C, 0);
        add(&m, "Show History", sel!(showHistory:), "y", C, 0);
        add(&m, "Time Travel", sel!(showPast:), "t", co, 0);
        line(&m);

        let m = menu("Bookmarks");
        add(&m, "Add or Remove Bookmark", sel!(toggleBookmark:), "d", C, 0);
        add(&m, "Show Bookmarks", sel!(showBookmarks:), "b", co, 0);
        line(&m);
        add(&m, "Import From Chrome, Brave or Edge", sel!(importBookmarks:), "", C, 0);

        let m = menu("Study");
        add(&m, "Highlight Selected Text", sel!(highlight:), "h", cs, 0);
        add(&m, "Show Notes", sel!(showNotes:), "", C, 0);
        line(&m);
        add(&m, "Save Article for Offline", sel!(saveArticle:), "s", cs, 0);
        add(&m, "Show Reading List", sel!(showReading:), "", C, 0);
        line(&m);
        add(&m, "Your Mountain", sel!(showMountain:), "", C, 0);
        line(&m);
        add(&m, "Copy Citation as BibTeX", sel!(citeBibtex:), "b", cs, 0);
        add(&m, "Copy Citation as APA", sel!(citeApa:), "a", cs, 0);

        let m = menu("Workspaces");
        let _ = self.ivars().workspace_menu.set(m);
        self.fill_workspace_menu();

        let m = menu("Tabs");
        add(&m, "Next Tab", sel!(nextTab:), "\t", ctl, 0);
        add(&m, "Previous Tab", sel!(prevTab:), "\u{19}", ctl | NSEventModifierFlags::Shift, 0);
        add(&m, "Move Tab Left", sel!(moveTabLeft:), "\u{F702}", co, 0);
        add(&m, "Move Tab Right", sel!(moveTabRight:), "\u{F703}", co, 0);
        line(&m);
        add(&m, "Stack Links Under Their Tab", sel!(toggleStack:), "", C, 0);
        add(&m, "Pin Tab", sel!(togglePin:), "p", co, 0);
        add(&m, "Mute Tab", sel!(toggleMute:), "m", cs, 0);
        line(&m);
        for n in 1..=9 {
            let title = if n == 9 { "Last Tab".into() } else { format!("Tab {n}") };
            add(&m, &title, sel!(gotoTab:), &n.to_string(), C, n);
        }
        line(&m);
        add(&m, "Put Other Tabs to Sleep Now", sel!(sleepOthers:), "s", co, 0);
        add(&m, "Keep This Tab Awake", sel!(toggleKeepAwake:), "", C, 0);
        let s = sub(&m, "Sleep Tabs After");
        for (t, v) in [("1 Minute", 60), ("5 Minutes", 300), ("15 Minutes", 900), ("Never", 0)] {
            add(&s, t, sel!(setSleepAfter:), "", C, v);
        }
        let s = sub(&m, "Most Tabs Awake at Once");
        for v in [2, 4, 6, 10] {
            add(&s, &v.to_string(), sel!(setLiveLimit:), "", C, v);
        }

        let m = menu("Tools");
        add(&m, "Take the Tour", sel!(showTour:), "", C, 0);
        add(&m, "Change Your Name…", sel!(askName:), "", C, 0);
        add(&m, "Climb, an Offline Game", sel!(playClimb:), "", C, 0);
        add(&m, "Shoot This Page Apart", sel!(blastPage:), "k", cs, 0);
        add(&m, "Browser Speed Test", sel!(speedTest:), "", C, 0);
        line(&m);
        let s = sub(&m, "Ad Block List");
        add(&s, "Small: Built In Only", sel!(setLists:), "", C, 0);
        add(&s, "Normal", sel!(setLists:), "", C, 1);
        add(&s, "Big: Blocks the Most", sel!(setLists:), "", C, 2);
        add(&m, "Update Block List Now", sel!(updateLists:), "", C, 0);
        add(&m, "Edit My Blocked Sites", sel!(editBlockList:), "", C, 0);
        add(&m, "Reload My Blocked Sites", sel!(reloadBlockList:), "", C, 0);

        NSApplication::sharedApplication(mtm).setMainMenu(Some(&bar));
    }
}

fn add_item(
    mtm: MainThreadMarker,
    m: &NSMenu,
    title: &str,
    action: Sel,
    key: &str,
    mods: NSEventModifierFlags,
    tag: isize,
) {
    let i = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &ns(title), Some(action), &ns(key))
    };
    i.setKeyEquivalentModifierMask(mods);
    i.setTag(tag);
    m.addItem(&i);
}

fn add_submenu(mtm: MainThreadMarker, m: &NSMenu, title: &str) -> Retained<NSMenu> {
    let item = NSMenuItem::new(mtm);
    item.setTitle(&ns(title));
    let s = NSMenu::initWithTitle(NSMenu::alloc(mtm), &ns(title));
    item.setSubmenu(Some(&s));
    m.addItem(&item);
    s
}

/// Runs on its own thread. Uses the curl that comes with macOS.
fn download_list(size: u8, path: &std::path::Path) {
    let texts: Vec<String> = core::list_sources(size)
        .iter()
        .filter_map(|url| {
            let out = std::process::Command::new("/usr/bin/curl")
                .args(["-fsSL", "--proto", "=https", "--max-time", "120", "--max-filesize", "20000000", url])
                .output()
                .ok()?;
            out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
        })
        .collect();
    let rules = core::big_rules(&texts);
    let tmp = path.with_extension("tmp");
    if !rules.is_empty() && std::fs::write(&tmp, rules).is_ok() && std::fs::rename(&tmp, path).is_ok() {
        LIST_READY.store(true, Ordering::Release);
    }
}

/// Stops a page and lets go of it, which ends its process and frees the memory.
fn discard(web: &WKWebView) {
    unsafe {
        web.setNavigationDelegate(None);
        web.setUIDelegate(None);
        web.stopLoading();
        web.removeFromSuperview();
    }
}

/// A text field with no frame of its own, because the canvas draws one.
fn plain_field(f: &NSTextField, target: &AnyObject, action: Sel) {
    unsafe {
        f.setTarget(Some(target));
        f.setAction(Some(action));
    }
    f.setBordered(false);
    f.setBezeled(false);
    f.setDrawsBackground(false);
    f.setFocusRingType(NSFocusRingType::None);
    f.setFont(Some(&NSFont::systemFontOfSize(13.0)));
    if let Some(cell) = f.cell() {
        cell.setSendsActionOnEndEditing(false); // only when Return is pressed
        cell.setScrollable(true);
        cell.setWraps(false);
    }
}

/// The hour on the Mac's clock.
/// Seconds since 1970, as if this time zone were the only one.
fn local_time() -> u64 {
    local_at(core::now() as i64).max(0) as u64
}
fn local_at(at: i64) -> i64 {
    let mut t: libc::tm = unsafe { std::mem::zeroed() };
    let off = if unsafe { libc::localtime_r(&(at as libc::time_t), &mut t) }.is_null() { 0 } else { t.tm_gmtoff };
    at + off
}

/// Seconds since anyone touched the keyboard, mouse or trackpad.
fn idle() -> f64 {
    // AppKit has loaded this already, so it only has to be found.
    let f = unsafe { libc::dlsym(libc::RTLD_DEFAULT, c"CGEventSourceSecondsSinceLastEventType".as_ptr()) };
    if f.is_null() {
        return 0.0;
    }
    let f: extern "C" fn(i32, u32) -> f64 = unsafe { std::mem::transmute(f) };
    f(0, u32::MAX)
}

/// How much of the memory is free, in percent, as macOS counts it.
fn free_memory() -> u32 {
    let (mut free, mut size) = (0i32, std::mem::size_of::<i32>());
    let r = unsafe { libc::sysctlbyname(c"kern.memorystatus_level".as_ptr(), (&raw mut free).cast(), &mut size, std::ptr::null_mut(), 0) };
    if r == 0 && (1..=100).contains(&free) { free as u32 } else { 100 }
}

fn hour() -> u32 {
    let now = core::now() as libc::time_t;
    let mut t: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&now, &mut t) }.is_null() { 12 } else { t.tm_hour as u32 }
}

pub fn run() {
    let mtm = MainThreadMarker::new().expect("starts on the main thread");
    let dir = home().join("Library/Application Support/Peak");
    // The first version was called Pankh. Bring its bookmarks and history along.
    let old = home().join("Library/Application Support/Pankh");
    if !dir.exists() && old.exists() {
        let _ = std::fs::rename(&old, &dir);
    }
    let _ = std::fs::create_dir_all(&dir);
    // If Peak ever stops with an error, the reason is kept in crash.txt.
    let log = dir.join("crash.txt");
    std::panic::set_hook(Box::new(move |info| {
        eprintln!("{info}");
        let _ = std::fs::write(&log, format!("Peak {}\n{info}\n", env!("CARGO_PKG_VERSION")));
    }));
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    let delegate = Delegate::new(mtm, dir);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.run();
}
