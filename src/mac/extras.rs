//! Peek, split view, mini player, focus mode, command bar, notes, reading
//! list, citations, sponsors, battery saver, passwords and the backup file.

use super::*;
use crate::look::{Item, ItemKind};
use crate::splash;
use crate::study::{self, Article, Note};
use crate::vault::{self, Backup, BackupKey, Change, Key, Snapshot, Vault};
use objc2::runtime::AnyClass;
use std::ffi::c_void;
use std::path::Path;
use std::rc::Rc;
use std::sync::atomic::AtomicU8;

static BATTERY: Mutex<Option<(u32, bool)>> = Mutex::new(None);
/// Sponsor times that arrived: tab, video, parts.
type Parts = (u64, String, Vec<(f64, f64)>);
static SPONSORS: Mutex<Vec<Parts>> = Mutex::new(Vec::new());
/// How the last backup went: a message, and whether it worked.
static BACKED_UP: Mutex<Option<Result<(), String>>> = Mutex::new(None);
/// 0: nothing asked, 1: waiting for you, 2: yes, 3: no.
/// Video pictures that arrived. No bytes if there was none.
static THUMBS: Mutex<Vec<(String, Vec<u8>)>> = Mutex::new(Vec::new());
static UNLOCK: AtomicU8 = AtomicU8::new(0);

enum Go {
    Tab(u64),
    Open(String),
    Run(Sel),
    Workspace(usize),
    Copy(String),
    Theme(u8),
}

pub struct Command {
    items: Vec<(Item, Go)>,
    pub chosen: usize,
}

enum Ask {
    Login { host: String, user: String, password: String, update: bool },
    Backup,
}

#[derive(Default)]
pub struct Extra {
    pub peek: Option<u64>,
    pub split: Option<(u64, u64)>,
    ratio: f64,
    pub mini: Option<u64>,
    panel: Option<Retained<NSPanel>>,
    pub focus: bool,
    pub focus_out: bool,
    pub command: Option<Command>,
    ask: Option<Ask>,
    ask_ticks: u32,
    pub notes: Vec<Note>,
    pub answer: Option<String>,
    /// The battery saver is on.
    pub saving: bool,
    vault: Option<Vault>,
    vault_key: Option<Key>,
    /// The Keychain said no, so don't ask again until the next start.
    vault_refused: bool,
    unlocked: Option<Instant>,
    copy_after: Option<u64>,
    copied: isize,
    pub restored: bool,
    monitor: Option<Retained<AnyObject>>,
    /// The theme on screen, and the one it replaced.
    shown: Option<Theme>,
    before: Theme,
    pub redraw_pages: bool,
    motion: Rc<theme::Motion>,
    last: Last,
    /// Where the highlight started from, next to where it belongs.
    slide: f64,
    /// A frame is already on its way.
    pub moving: bool,
    /// The current tab is shown as a picture, and is not loaded or playing.
    pub preview: Option<u64>,
    thumbs: Vec<(String, Option<Retained<NSImage>>)>,
    swipe: Option<Swipe>,
    /// Swallow the rest of a swipe that was used, while it coasts.
    swiped: bool,
    /// What to do once the fingers are up: forward, and close this tab.
    swipe_go: Option<(bool, bool)>,
    /// Which side the next page comes from.
    page_from: f64,
    /// The tab and address of the loading screen that was shown last.
    covered: Option<(u64, String)>,
    pub cover_queued: bool,
    /// When memory was last freed because the Mac was short of it.
    relieved: u64,
    /// Progress as it is drawn, which never jumps.
    cover_part: f64,
}

/// Two fingers moving over a page of a YouTube stack.
#[derive(Clone, Copy, Default)]
struct Swipe {
    dx: f64,
    dy: f64,
    back: bool,
    forward: bool,
    close: bool,
    /// It goes sideways and is ours, so the page doesn't get it.
    taken: bool,
    /// It goes up or down, or is the page's own.
    left_alone: bool,
}

/// What was on screen in the last frame, to see what is new.
#[derive(Default, Clone, PartialEq)]
struct Last {
    width: f64,
    front: Option<(u64, f64)>,
    tabs: Vec<u64>,
    hover: Option<Spot>,
    stairs: Option<u64>,
    peek: bool,
    command: bool,
    ask: bool,
    toast: bool,
}

pub fn battery_now() -> Option<(u32, bool)> {
    BATTERY.lock().ok().and_then(|b| *b)
}

impl Extra {
    /// On screen, even if it is not the current tab.
    pub fn shows(&self, id: u64) -> bool {
        self.peek == Some(id) || self.mini == Some(id) || self.split.is_some_and(|(a, b)| a == id || b == id)
    }
    pub fn gone(&mut self, id: u64) {
        if self.split.is_some_and(|(a, b)| a == id || b == id) {
            self.split = None;
        }
        if self.peek == Some(id) {
            self.peek = None;
        }
        if self.preview == Some(id) {
            self.preview = None;
        }
    }
    /// Choosing a tab puts it in the half you are using.
    pub fn pane_select(&mut self, old: u64, new: u64) {
        if let Some((a, b)) = self.split {
            if new != a && new != b {
                self.split = Some(if old == b { (a, new) } else { (new, b) });
            }
        }
    }
    pub fn has_login(&self, host: &str) -> bool {
        self.vault.as_ref().is_some_and(|v| !v.of(host).is_empty())
    }
}

// ------------------------------------------------- Keychain

#[link(name = "Security", kind = "framework")]
extern "C" {
    fn SecKeychainAddGenericPassword(
        chain: *const c_void, service_len: u32, service: *const u8, name_len: u32, name: *const u8, data_len: u32,
        data: *const u8, item: *mut *mut c_void,
    ) -> i32;
    fn SecKeychainFindGenericPassword(
        chain: *const c_void, service_len: u32, service: *const u8, name_len: u32, name: *const u8, data_len: *mut u32,
        data: *mut *mut c_void, item: *mut *mut c_void,
    ) -> i32;
    fn SecKeychainItemFreeContent(list: *mut c_void, data: *mut c_void) -> i32;
    fn SecKeychainItemModifyAttributesAndData(item: *mut c_void, list: *const c_void, len: u32, data: *const u8) -> i32;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(cf: *const c_void);
}
#[link(name = "LocalAuthentication", kind = "framework")]
extern "C" {}

const SERVICE: &str = "Peak Browser";
const NOT_FOUND: i32 = -25300;

/// Ok(None) when there is no such key yet. Err when macOS or you refused.
fn keychain_get(name: &str) -> Result<Option<Vec<u8>>, i32> {
    let (mut len, mut data) = (0u32, std::ptr::null_mut());
    let r = unsafe {
        SecKeychainFindGenericPassword(
            std::ptr::null(), SERVICE.len() as u32, SERVICE.as_ptr(), name.len() as u32, name.as_ptr(), &mut len,
            &mut data, std::ptr::null_mut(),
        )
    };
    match r {
        0 if !data.is_null() => {
            let out = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), len as usize) }.to_vec();
            unsafe { SecKeychainItemFreeContent(std::ptr::null_mut(), data) };
            Ok(Some(out))
        }
        NOT_FOUND => Ok(None),
        e => Err(e),
    }
}

fn keychain_set(name: &str, value: &[u8]) -> bool {
    unsafe {
        let mut item = std::ptr::null_mut();
        let found = SecKeychainFindGenericPassword(
            std::ptr::null(), SERVICE.len() as u32, SERVICE.as_ptr(), name.len() as u32, name.as_ptr(),
            std::ptr::null_mut(), std::ptr::null_mut(), &mut item,
        );
        if found == 0 && !item.is_null() {
            let r = SecKeychainItemModifyAttributesAndData(item, std::ptr::null(), value.len() as u32, value.as_ptr());
            CFRelease(item);
            return r == 0;
        }
        SecKeychainAddGenericPassword(
            std::ptr::null(), SERVICE.len() as u32, SERVICE.as_ptr(), name.len() as u32, name.as_ptr(),
            value.len() as u32, value.as_ptr(), std::ptr::null_mut(),
        ) == 0
    }
}

/// Writes next to the old file first, so a crash can't leave half of one.
/// Only your Mac user may read it.
fn write_safely(path: &Path, data: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let tmp = path.with_extension("tmp");
    let _ = std::fs::remove_file(&tmp);
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&tmp)?;
    f.write_all(data)?;
    f.sync_all()?;
    std::fs::rename(&tmp, path)
}

fn curl(url: &str) -> Option<String> {
    let out = std::process::Command::new("/usr/bin/curl")
        .args(["-fsS", "--proto", "=https", "--max-time", "20", "--max-filesize", "4000000", "--url", url])
        .output()
        .ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Adds today's copy to the backup file. Runs on its own thread.
fn write_backup(path: &Path, key: &BackupKey, now: Snapshot) -> Result<(), String> {
    let mut b = match std::fs::read(path) {
        // Never write over a file that this key can't open: it may be someone's only copy.
        Ok(old) => Backup::read(&old, key).ok_or("The backup file there has another password or is damaged")?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if !path.parent().is_some_and(Path::is_dir) {
                return Err("The place for the backup isn't connected".into());
            }
            Backup::default()
        }
        Err(e) => return Err(e.to_string()),
    };
    b.add(now);
    let data = b.write(key).ok_or("The backup could not be encrypted")?;
    write_safely(path, &data).map_err(|e| e.to_string())
}

/// What the command bar can run: name, other words for it, shortcut, action.
fn commands() -> Vec<(&'static str, &'static str, &'static str, Sel)> {
    vec![
        ("New Tab", "", "⌘T", sel!(newTab:)),
        ("New Private Tab", "incognito", "⇧⌘N", sel!(newPrivateTab:)),
        ("Reopen Closed Tab", "undo", "⇧⌘T", sel!(reopenTab:)),
        ("Close Other Tabs", "", "⌥⌘W", sel!(closeOthers:)),
        ("Put Other Tabs to Sleep", "memory ram", "⌥⌘S", sel!(sleepOthers:)),
        ("Pin Tab", "unpin", "⌥⌘P", sel!(togglePin:)),
        ("Mute Tab", "sound", "⇧⌘M", sel!(toggleMute:)),
        ("Split View", "side by side two", "⌥⌘\\", sel!(toggleSplit:)),
        ("Focus Mode", "hide toolbar", "⇧⌘F", sel!(toggleFocus:)),
        ("Switch Between Player and Full YouTube", "video only light mode", "⇧⌘Y", sel!(fullVideo:)),
        ("Mini Player", "picture video float", "⇧⌘P", sel!(toggleMini:)),
        ("Play Next in Queue", "skip video", "⌥⌘N", sel!(playNext:)),
        ("Reader Mode", "article", "⇧⌘R", sel!(toggleReader:)),
        ("Dark Websites", "theme light night", "⇧⌘D", sel!(toggleDark:)),
        ("Lite Mode", "images data", "⇧⌘L", sel!(toggleLite:)),
        ("Highlight Selected Text", "mark note", "⇧⌘H", sel!(highlight:)),
        ("Show Notes", "highlights", "", sel!(showNotes:)),
        ("Save Article for Offline", "read later list", "⇧⌘S", sel!(saveArticle:)),
        ("Show Reading List", "offline articles", "", sel!(showReading:)),
        ("Copy Citation as BibTeX", "cite reference latex", "⇧⌘B", sel!(citeBibtex:)),
        ("Copy Citation as APA", "cite reference", "⇧⌘A", sel!(citeApa:)),
        ("Zap Part of This Page", "hide remove element", "⇧⌘X", sel!(zapElement:)),
        ("Copy Clean Link", "url address", "⇧⌘C", sel!(copyLink:)),
        ("Find on Page", "search", "⌘F", sel!(showFind:)),
        ("Print", "pdf", "⌘P", sel!(printPage:)),
        ("Save Tabs as Workspace", "group", "", sel!(saveWorkspace:)),
        ("Settings", "preferences options", "⌘,", sel!(showSettings:)),
        ("History", "", "⌘Y", sel!(showHistory:)),
        ("Bookmarks", "", "⌥⌘B", sel!(showBookmarks:)),
        ("Passwords", "logins", "", sel!(showPasswords:)),
        ("Downloads", "files", "⌥⌘L", sel!(showDownloads:)),
        ("Time Travel", "earlier tabs yesterday past", "⌥⌘T", sel!(showPast:)),
        ("Your Mountain", "study time height progress", "", sel!(showMountain:)),
        ("Back Up Now", "save", "", sel!(backUpNow:)),
        ("Take the Tour", "help gestures swipes learn", "", sel!(showTour:)),
        ("Change Your Name", "greeting hello", "", sel!(askName:)),
        ("Shoot This Page Apart", "destroy wreck ship space game blast", "⇧⌘K", sel!(blastPage:)),
        ("Climb, an Offline Game", "play goat", "", sel!(playClimb:)),
        ("Browser Speed Test", "benchmark", "", sel!(speedTest:)),
        ("Clear Browsing Data", "cookies history delete", "", sel!(clearData:)),
    ]
}

impl Delegate {
    pub(super) fn load_extras(&self) {
        let notes = core::load::<Vec<Note>>(&self.file("notes.json"));
        self.st(|s| {
            s.extra.notes = notes;
            s.extra.ratio = 0.5;
        });
        let path = self.file("read.jsonl");
        std::thread::spawn(move || {
            if let Ok(text) = std::fs::read_to_string(&path) {
                let _ = write_safely(&path, study::compact_read(&text, 3000).as_bytes());
            }
        });
        // Esc closes what is on top, and a click in the other half of a split selects it.
        let me = self.retain();
        let watch = RcBlock::new(move |e: NonNull<NSEvent>| -> *mut NSEvent {
            let event = unsafe { e.as_ref() };
            if event.r#type() == NSEventType::ScrollWheel {
                if me.scrolled(event) {
                    return std::ptr::null_mut();
                }
            } else if event.r#type() == NSEventType::KeyDown {
                if event.keyCode() == 53 && me.escape() || event.keyCode() == 49 && me.space(event) {
                    return std::ptr::null_mut();
                }
            } else {
                me.click_outside(event);
                me.click_in_split(event);
            }
            e.as_ptr()
        });
        let mask = NSEventMask::KeyDown | NSEventMask::LeftMouseDown | NSEventMask::ScrollWheel;
        let monitor = unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &watch) };
        self.st(|s| s.extra.monitor = monitor);
    }

    /// A click next to the command bar closes it.
    fn click_outside(&self, e: &NSEvent) {
        let bar = &self.ui().command;
        if !bar.isHidden() {
            let p = bar.convertPoint_fromView(e.locationInWindow(), None);
            let size = bar.bounds().size;
            if p.x < 0.0 || p.y < 0.0 || p.x > size.width || p.y > size.height {
                self.close_command();
            }
        }
    }

    fn escape(&self) -> bool {
        if self.st(|s| s.extra.command.is_some()) {
            self.close_command();
            return true;
        }
        if self.st(|s| s.extra.peek.is_some()) {
            self.close_peek();
            return true;
        }
        if !self.ui().cover.isHidden() && self.cover_now().is_some() {
            self.uncover();
            return true;
        }
        false
    }

    /// When macOS runs out of memory it starts using the disk, and everything gets
    /// slow. Before that, idle tabs sleep and WebKit lets go of what it kept.
    fn watch_memory(&self, n: u64) {
        let mut level = 0i32;
        let mut size = std::mem::size_of::<i32>();
        // 1: fine, 2: getting short, 4: critical.
        let r = unsafe {
            libc::sysctlbyname(c"kern.memorystatus_vm_pressure_level".as_ptr(), (&raw mut level).cast(), &mut size, std::ptr::null_mut(), 0)
        };
        if r != 0 || level < 2 || n < self.st(|s| s.extra.relieved) + 60 {
            return;
        }
        self.st(|s| s.extra.relieved = n);
        let slept = self.sleep_idle(true);
        unsafe {
            let kinds = NSSet::setWithObject(&*ns("WKWebsiteDataTypeMemoryCache"));
            let done = RcBlock::new(|| ());
            WKWebsiteDataStore::defaultDataStore(self.mtm()).removeDataOfTypes_modifiedSince_completionHandler(&kinds, &NSDate::distantPast(), &done);
        }
        if slept > 0 {
            self.say(&format!("Your Mac is low on memory. {slept} {} to sleep", if slept == 1 { "tab went" } else { "tabs went" }));
        }
    }

    /// On the first start, and whenever you want to change it.
    pub(super) fn ask_name(&self) {
        let now = self.st(|s| s.settings.name.clone());
        let first = now.is_none();
        // The name of this Mac's account is a good guess, but only a guess.
        let guess = now.unwrap_or_else(|| NSFullUserName().to_string().split_whitespace().next().unwrap_or("").to_string());
        let field = NSTextField::textFieldWithString(&ns(&guess), self.mtm());
        field.setFrame(rect(0.0, 0.0, 280.0, 24.0));
        field.setPlaceholderString(Some(&ns("Your name")));
        let (title, buttons) = if first { ("Welcome to Peak. What should it call you?", ["Save", "Skip"]) } else { ("What should Peak call you?", ["Save", "Cancel"]) };
        let text = "Peak greets you with it on a new tab. It isn't sent anywhere. Leave it empty for no name.";
        let saved = self.dialog(title, text, &buttons, Some(&field)) == 0;
        if saved || first {
            let name = if saved { core::clean_name(&field.stringValue().to_string()) } else { String::new() };
            self.change(|s| s.name = Some(name));
            self.st(|s| s.extra.redraw_pages = true);
        }
    }

    pub(super) fn extra_tick(&self, n: u64) {
        if n == 2 && self.st(|s| s.settings.name.is_none()) {
            // Not from inside the timer, which would stop it while the question is up.
            unsafe { self.performSelector_withObject_afterDelay(sel!(askName:), None, 0.0) };
        }
        if n >= 2 && self.st(|s| s.settings.name.is_some() && !s.settings.toured) {
            self.change(|s| s.toured = true); // once, whatever happens next
            unsafe { self.performSelector_withObject_afterDelay(sel!(showTour:), None, 0.0) };
        }
        if n % 5 == 2 {
            self.watch_memory(n);
        }
        if n % 60 == 5 {
            std::thread::spawn(|| {
                let out = std::process::Command::new("/usr/bin/pmset").args(["-g", "batt"]).output();
                let now = out.ok().and_then(|o| study::battery(&String::from_utf8_lossy(&o.stdout)));
                if let Ok(mut b) = BATTERY.lock() {
                    *b = now;
                }
            });
        }
        if n % 60 == 8 {
            self.battery_changed();
        }
        let parts = SPONSORS.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default();
        for (id, video, parts) in parts {
            let web = self.st(|s| s.tabs.iter().find(|t| t.id == id).and_then(|t| t.web.clone()));
            if let Some(web) = web.filter(|_| !parts.is_empty()) {
                let js = format!("globalThis.peakSponsors&&peakSponsors({},{})", core::json(&video), core::json(&parts));
                self.eval(&web, &js, None);
            }
        }
        let done = BACKED_UP.lock().ok().and_then(|mut d| d.take());
        match done {
            Some(Ok(())) => {
                self.change(|s| s.backup_time = core::now());
                self.say("Backup saved");
            }
            Some(Err(e)) => self.say(&format!("Backup didn't work: {e}")),
            None => {}
        }
        // Once a day, a couple of minutes after the start so it never slows one down.
        if n % 600 == 120 {
            let (path, last, asked) =
                self.st(|s| (s.settings.backup_path.clone(), s.settings.backup_time, s.settings.backup_asked));
            if !path.is_empty() && core::now().saturating_sub(last) > 20 * 3600 {
                self.back_up(false);
            } else if path.is_empty() && core::now().saturating_sub(asked) > 7 * 86_400 {
                self.st(|s| {
                    if s.extra.ask.is_none() {
                        s.extra.ask = Some(Ask::Backup);
                        s.extra.ask_ticks = 0;
                    }
                });
                self.change(|s| s.backup_asked = core::now());
            }
        }
        // A question that was ignored goes away, and with it the password it held.
        let gone = self.st(|s| {
            s.extra.ask_ticks += 1;
            let old = s.extra.ask.is_some() && s.extra.ask_ticks > 45;
            if old {
                s.extra.ask = None;
            }
            old
        });
        if gone {
            self.refresh_soon();
        }
    }

    pub(super) fn battery_changed(&self) {
        let Some((percent, on_battery)) = BATTERY.lock().ok().and_then(|b| *b) else { return };
        let (changed, on) = self.st(|s| {
            let on = on_battery && percent <= s.settings.saver && s.settings.saver > 0;
            (std::mem::replace(&mut s.extra.saving, on) != on, on)
        });
        if changed {
            self.say(if on { "Battery saver on: tabs sleep after 1 minute" } else { "Battery saver off" });
            self.manage_sleep();
        }
    }

    // ---- peek

    pub(super) fn open_peek(&self, web: &WKWebView, url: &str) {
        self.close_peek();
        let private = self.tab_by_web(web, |t| t.private).unwrap_or(false);
        let id = self.push_tab(url, private, None);
        self.st(|s| s.extra.peek = Some(id));
        self.wake(id);
        let web = self.st(|s| s.tabs.iter().find(|t| t.id == id).and_then(|t| t.web.clone()));
        if let Some(web) = web {
            self.ui().veil.addSubview(&web);
            self.refresh();
            self.ui().window.makeFirstResponder(Some(&web));
        }
    }

    pub(super) fn close_peek(&self) {
        if let Some(id) = self.st(|s| s.extra.peek.take()) {
            self.close(id);
            self.focus_page();
        }
        self.refresh_soon();
    }

    pub(super) fn keep_peek(&self) {
        let Some(id) = self.st(|s| s.extra.peek.take()) else { return };
        let (active, web) = self.st(|s| (s.active, s.tabs.iter().find(|t| t.id == id).and_then(|t| t.web.clone())));
        if let Some(web) = web {
            web.removeFromSuperview();
        }
        self.nest(id, active);
        self.select(id);
    }

    // ---- split view

    /// Puts the current page, or both halves, into the window.
    pub(super) fn place_panes(&self) {
        let (ids, ratio) = self.st(|s| {
            let ids = match s.extra.split {
                Some((a, b)) if s.active == a || s.active == b => vec![a, b],
                _ => vec![s.active],
            };
            // A preview has no page.
            let ids: Vec<u64> = ids.into_iter().filter(|id| s.extra.preview != Some(*id)).collect();
            (ids, s.extra.ratio)
        });
        for id in &ids {
            self.wake(*id);
        }
        let webs: Vec<Retained<WKWebView>> =
            self.st(|s| ids.iter().filter_map(|id| s.tabs.iter().find(|t| t.id == *id)?.web.clone()).collect());
        let page = &self.ui().page;
        for v in page.subviews().to_vec() {
            if !webs.iter().any(|w| std::ptr::eq(Retained::as_ptr(&v).cast::<WKWebView>(), Retained::as_ptr(w))) {
                v.removeFromSuperview();
            }
        }
        let all = page.bounds();
        let left = if webs.len() == 2 { (all.size.width * ratio).round() } else { all.size.width };
        for (i, web) in webs.iter().enumerate() {
            let at = if i == 0 {
                rect(0.0, 0.0, if webs.len() == 2 { left - 4.0 } else { left }, all.size.height)
            } else {
                rect(left + 3.0, 0.0, all.size.width - left - 3.0, all.size.height)
            };
            if web.frame() != at {
                web.setFrame(at);
            }
            let inside = unsafe { web.superview() }
                .is_some_and(|s| std::ptr::eq(Retained::as_ptr(&s), Retained::as_ptr(page)));
            if !inside {
                page.addSubview(web);
            }
        }
    }

    pub(super) fn toggle_split(&self) {
        // Both halves need their page.
        let (active, preview) = self.st(|s| (s.active, s.extra.preview.is_some()));
        if preview {
            self.select(active);
        }
        if self.st(|s| s.extra.split.take()).is_some() {
            self.layout();
            return;
        }
        // With the tab you used before this one.
        let pair = self.st(|s| {
            let other = s
                .tabs
                .iter()
                .filter(|t| t.id != s.active && s.extra.peek != Some(t.id) && s.extra.mini != Some(t.id) && !t.queued)
                .min_by_key(|t| t.used.elapsed())?;
            Some((s.active, other.id))
        });
        if pair.is_none() {
            self.say("Open a second tab first");
            return;
        }
        self.st(|s| s.extra.split = pair);
        self.layout();
        self.say("Click a side to use it. Choosing a tab puts it there");
    }

    fn click_in_split(&self, e: &NSEvent) {
        let Some((a, b)) = self.st(|s| s.extra.split) else { return };
        let ui = self.ui();
        let here = e.window(self.mtm()).is_some_and(|w| std::ptr::eq(Retained::as_ptr(&w), Retained::as_ptr(&ui.window)));
        if !here || !ui.veil.isHidden() || !ui.command.isHidden() {
            return;
        }
        let p = ui.page.convertPoint_fromView(e.locationInWindow(), None);
        let all = ui.page.bounds().size;
        let active = self.st(|s| s.active);
        if p.x < 0.0 || p.y < 0.0 || p.y > all.height || active != a && active != b {
            return;
        }
        let side = if p.x < all.width * self.st(|s| s.extra.ratio) { a } else { b };
        if side != active {
            self.st(|s| {
                s.active = side;
                s.find_note.clear();
            });
            self.refresh_soon();
        }
    }

    pub(super) fn drag_divider(&self, e: &NSEvent) {
        let page = &self.ui().page;
        let x = page.convertPoint_fromView(e.locationInWindow(), None).x;
        let w = page.bounds().size.width.max(1.0);
        self.st(|s| s.extra.ratio = (x / w).clamp(0.2, 0.8));
        self.place_panes();
        self.refresh_soon();
    }

    // ---- swiping through a YouTube stack

    /// (id, is playing) for the stack of the current tab, if it is YouTube's.
    fn youtube_stack(&self, of: u64) -> Option<Vec<(u64, bool)>> {
        self.st(|s| {
            let first = s.tabs.iter().find(|t| t.id == of)?.stack();
            let first = s.tabs.iter().find(|t| t.id == first).filter(|t| youtube(&t.url))?;
            let kids = s.tabs.iter().filter(|t| t.parent == Some(first.id));
            Some(std::iter::once(first).chain(kids).map(|t| (t.id, !t.audible.is_empty())).collect())
        })
    }

    /// What swipe.js reports: clicks in a list, and swipes on any page that
    /// isn't in a YouTube or Google account stack.
    pub(super) fn swipe_message(&self, web: &WKWebView, body: &str) -> bool {
        let Some((kind, rest)) = body.split_once('|').filter(|b| ["trail", "swipe?", "swipe"].contains(&b.0)) else { return false };
        let Some(id) = self.tab_by_web(web, |t| t.id).filter(|id| self.st(|s| s.active == *id)) else { return true };
        let url = web_url(web);
        if kind == "trail" {
            let clicked = core::Trail::parse(rest).map(|trail| core::Clicked { when: Instant::now(), tab: id, page: url, trail });
            self.st(|s| s.clicked = clicked);
            return true;
        }
        let parent = self.st(|s| {
            let t = s.tabs.iter().find(|t| t.id == id)?;
            t.opener.or(t.parent).filter(|p| s.tabs.iter().any(|t| t.id == *p))
        });
        match (kind, rest) {
            ("swipe?", list) => {
                // These stacks have swipes of their own, see `scrolled`.
                let taken = self.youtube_stack(id).is_some_and(|l| l.len() > 1) || self.account_stack(id).is_some_and(|l| l.len() > 1);
                let (back, forward) = unsafe { (web.canGoBack(), web.canGoForward()) };
                let ahead = self.st(|s| {
                    let moved = s.clicked.as_ref().is_some_and(|c| c.tab == id && c.page != url);
                    let trail = if moved { s.clicked.take().map(|c| c.trail) } else { None };
                    let t = s.tabs.iter_mut().find(|t| t.id == id)?;
                    t.trail = trail.or(t.trail.take());
                    let around = core::Around { trail: t.trail.as_ref(), url: &url, list: list == "1", back, forward, parent: parent.is_some(), system: true };
                    Some(core::swipe_ahead(&around)).filter(|_| !taken && !core::coasting(&s.swiped))
                });
                let js = format!("globalThis.peakSwipe&&peakSwipe({})", core::json(&ahead.unwrap_or_default()));
                self.eval(web, &js, None);
            }
            (_, "next") => {
                self.st(|s| s.swiped = Some(Instant::now()));
                let Some((to, line)) = self.tab_by_web(web, |t| t.trail.as_mut().and_then(core::Trail::step)).flatten() else { return true };
                let light = self.st(|s| s.settings.light_video);
                match core::light_video(&to).filter(|_| light) {
                    Some(player) => self.go(id, &player),
                    None => {
                        // In place of this item, so that going back leads to the list.
                        self.tab_by_web(web, |t| t.url = to.clone());
                        self.eval(web, &format!("location.replace({})", core::json(&to)), None);
                    }
                }
                self.say(&line);
            }
            (_, way @ ("back" | "close")) => {
                let Some(parent) = parent else { return true };
                self.st(|s| s.swiped = Some(Instant::now()));
                self.select(parent);
                if way == "close" {
                    self.close(id);
                }
            }
            _ => {}
        }
        true
    }

    /// The tabs of your Google accounts for the app in this tab, such as Gmail.
    /// Other links in the same stack are left out.
    fn account_stack(&self, of: u64) -> Option<Vec<(u64, bool)>> {
        self.st(|s| {
            let now = s.tabs.iter().find(|t| t.id == of)?;
            let (app, _) = core::google_app(&now.url)?;
            let same = |t: &&Tab| t.stack() == now.stack() && core::google_app(&t.url).is_some_and(|a| a.0 == app);
            Some(s.tabs.iter().filter(same).map(|t| (t.id, false)).collect())
        })
    }

    /// A click on a tab in the tab bar.
    pub(super) fn tab_pressed(&self, id: u64, again: bool) {
        let stack = self.youtube_stack(id).filter(|l| l.len() > 1);
        match stack {
            // The second half of a double click would go back to where you were.
            Some(_) if again => {}
            Some(l) => self.select(core::click_to(&l, self.st(|s| s.active)).unwrap_or(id)),
            None => self.select(id),
        }
    }

    /// True if the page should not get this event.
    fn scrolled(&self, e: &NSEvent) -> bool {
        if !e.momentumPhase().is_empty() {
            return self.st(|s| s.extra.swiped);
        }
        let phase = e.phase();
        let close = e.modifierFlags().contains(NSEventModifierFlags::Command);
        if phase.contains(NSEventPhase::MayBegin) || phase.contains(NSEventPhase::Began) {
            let new = self.swipe_begins(e, close);
            self.st(|s| {
                s.extra.swiped = false;
                s.extra.swipe = new;
            });
        }
        let Some(mut w) = self.st(|s| s.extra.swipe) else { return false };
        // To the right is always positive, whichever way scrolling is set up.
        let sign = if e.isDirectionInvertedFromDevice() { 1.0 } else { -1.0 };
        w.dx += e.scrollingDeltaX() * sign;
        w.dy += e.scrollingDeltaY();
        w.close |= close;
        if !w.taken && !w.left_alone && w.dx.abs() + w.dy.abs() > 12.0 {
            w.taken = w.dx.abs() > w.dy.abs() * 1.5 && if w.dx > 0.0 { w.back } else { w.forward };
            w.left_alone = !w.taken;
        }
        let over = phase.contains(NSEventPhase::Ended) || phase.contains(NSEventPhase::Cancelled);
        self.st(|s| s.extra.swipe = (!over).then_some(w));
        if !w.taken {
            return false;
        }
        if !over {
            // The page follows your fingers a little.
            let reach = if w.dx > 0.0 && !w.back || w.dx < 0.0 && !w.forward { 0.0 } else { (w.dx * 0.4).clamp(-130.0, 130.0) };
            if !theme::still() {
                let ui = self.ui();
                let both: [&NSView; 3] = [&ui.page, &ui.preview, &ui.cover];
                for v in both {
                    v.setFrameOrigin(NSPoint::new(reach.round(), v.frame().origin.y));
                }
            }
            return true;
        }
        let go = phase.contains(NSEventPhase::Ended) && (w.dx > 70.0 && w.back || w.dx < -70.0 && w.forward);
        self.st(|s| {
            s.extra.swiped = true;
            s.extra.swipe_go = go.then_some((w.dx < 0.0, w.close));
        });
        // After this event, so the page that saw the swipe begin also sees it end.
        unsafe { self.performSelector_withObject_afterDelay(sel!(swipeDone:), None, 0.0) };
        false
    }

    /// Whether a swipe that starts now can be ours, and in which directions.
    fn swipe_begins(&self, e: &NSEvent, close: bool) -> Option<Swipe> {
        let ui = self.ui();
        let here = e.window(self.mtm()).is_some_and(|w| std::ptr::eq(Retained::as_ptr(&w), Retained::as_ptr(&ui.window)));
        let p = ui.page.convertPoint_fromView(e.locationInWindow(), None);
        let size = ui.page.bounds().size;
        let inside = p.x >= 0.0 && p.y >= 0.0 && p.x <= size.width && p.y <= size.height;
        if !here || !inside || !e.hasPreciseScrollingDeltas() || !ui.veil.isHidden() || !ui.command.isHidden() {
            return None;
        }
        let (now, split, preview) = self.st(|s| (s.active, s.extra.split.is_some(), s.extra.preview == Some(s.active)));
        let web = self.active_web();
        let accounts = self.account_stack(now);
        let mail = accounts.is_some();
        let stack = accounts.or_else(|| self.youtube_stack(now)).filter(|l| l.len() > 1 && !split);
        let Some(stack) = stack else {
            if let Some(w) = web {
                unsafe { w.setAllowsBackForwardNavigationGestures(true) };
            }
            return None;
        };
        let video = preview || self.active_tab(|t| core::is_video(&t.url)).unwrap_or(false);
        let stacked = stack[0].0 != now;
        let (can_back, can_forward) = web.as_ref().filter(|_| !preview).map_or((false, false), |w| unsafe { (w.canGoBack(), w.canGoForward()) });
        // On a video a swipe always moves through the stack. Other pages first use
        // it for their own back and forward.
        let list = mail && web.as_ref().is_some_and(|w| core::is_mail_list(&web_url(w)));
        let ours = stacked && (video || close || list);
        // From a list of mails, forward is the next account. In an open mail, back
        // goes to the list first.
        let forward = ours || list || !can_forward;
        if let Some(w) = web {
            unsafe { w.setAllowsBackForwardNavigationGestures(!ours && !(list && can_forward)) };
        }
        Some(Swipe { back: stacked && (ours || !can_back), forward, close, ..Swipe::default() })
    }

    pub(super) fn swipe_done(&self) {
        let go = self.st(|s| s.extra.swipe_go.take());
        let now = self.st(|s| s.active);
        let accounts = self.account_stack(now);
        let mail = accounts.is_some();
        let to = go.and_then(|(forward, _)| match accounts {
            Some(l) => core::swipe_account(&l, now, forward),
            None => core::swipe_to(&self.youtube_stack(now)?, now, forward),
        });
        if let (Some((forward, close)), Some(to)) = (go, to) {
            let show = self.st(|s| {
                s.extra.page_from = if forward { 1.0 } else { -1.0 };
                // A video that isn't playing is only shown, so that the other goes on.
                s.tabs.iter().any(|t| t.id == to && t.audible.is_empty() && core::is_video(&t.url)) && forward
            });
            if show {
                self.show_preview(to);
            } else {
                self.select(to);
            }
            if mail {
                // Inboxes look alike, so say whose this is.
                let who = self.st(|s| {
                    let n = s.tabs.iter().find(|t| t.id == to).and_then(|t| core::google_app(&t.url))?.1;
                    s.settings.accounts.iter().find(|a| a.0 == n).map(|a| a.1.clone())
                });
                if let Some(who) = who {
                    self.say(&who);
                }
            }
            if close && !forward {
                self.close(now);
            }
            self.st(|s| s.extra.motion.clone()).start(Move::Page, clock());
        } else if go.is_some() {
            self.say("This is the only tab in the stack");
        }
        self.layout();
    }

    fn show_preview(&self, id: u64) {
        self.leave_mini(id);
        let url = self.st(|s| {
            let old = s.active;
            for t in s.tabs.iter_mut().filter(|t| t.id == old || t.id == id) {
                t.used = Instant::now();
            }
            s.active = id;
            s.extra.preview = Some(id);
            s.find_note.clear();
            s.tabs.iter().find(|t| t.id == id).map(|t| t.url.clone()).unwrap_or_default()
        });
        self.place_panes();
        let ui = self.ui();
        ui.address.abortEditing();
        ui.window.makeFirstResponder(None);
        self.refresh_soon();
        let Some(video) = study::video_id(&url) else { return };
        if self.st(|s| s.extra.thumbs.iter().any(|t| t.0 == video)) {
            return;
        }
        std::thread::spawn(move || {
            // The wide picture doesn't exist for every video.
            let found = ["hq720", "mqdefault"].into_iter().find_map(|size| {
                let url = format!("https://i.ytimg.com/vi/{video}/{size}.jpg");
                let out = std::process::Command::new("/usr/bin/curl")
                    .args(["-fsS", "--proto", "=https", "--max-time", "12", "--max-filesize", "3000000", "--url", &url])
                    .output()
                    .ok()?;
                (out.status.success() && core::picture_type(&out.stdout).is_some()).then_some(out.stdout)
            });
            if let Ok(mut l) = THUMBS.lock() {
                l.push((video, found.unwrap_or_default()));
            }
        });
        unsafe { self.performSelector_withObject_afterDelay(sel!(thumbTick:), None, 0.15) };
    }

    /// Waits for the picture of the video in the preview.
    pub(super) fn thumb_tick(&self) {
        let new = THUMBS.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default();
        for (video, bytes) in new {
            let image = (!bytes.is_empty()).then(|| NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(&bytes))).flatten();
            self.st(|s| {
                if s.extra.thumbs.len() > 7 {
                    s.extra.thumbs.remove(0);
                }
                s.extra.thumbs.push((video, image));
            });
            self.refresh_soon();
        }
        let waiting = self.st(|s| {
            let t = s.tabs.iter().find(|t| s.extra.preview == Some(t.id))?;
            let v = study::video_id(&t.url)?;
            (!s.extra.thumbs.iter().any(|x| x.0 == v)).then_some(())
        });
        if waiting.is_some() {
            unsafe { self.performSelector_withObject_afterDelay(sel!(thumbTick:), None, 0.15) };
        }
    }

    /// Space plays the video in the preview. Anywhere else it is just a space.
    fn space(&self, e: &NSEvent) -> bool {
        let ui = self.ui();
        let here = e.window(self.mtm()).is_some_and(|w| std::ptr::eq(Retained::as_ptr(&w), Retained::as_ptr(&ui.window)));
        let typing = ui.address.currentEditor().is_some() || ui.find_field.currentEditor().is_some() || !ui.command.isHidden() || !ui.veil.isHidden();
        let plain = !e.modifierFlags().intersects(
            NSEventModifierFlags::Command | NSEventModifierFlags::Control | NSEventModifierFlags::Option | NSEventModifierFlags::Shift,
        );
        if !here || typing || !plain || !self.st(|s| s.extra.preview == Some(s.active)) {
            return false;
        }
        if !e.isARepeat() {
            self.play_preview();
        }
        true
    }

    pub(super) fn play_preview(&self) {
        let Some(id) = self.st(|s| s.extra.preview) else { return };
        // Pause what plays now first, or the new one would wait for it.
        let others: Vec<_> = self.st(|s| {
            s.tabs
                .iter_mut()
                .filter(|t| t.id != id && !t.audible.is_empty())
                .filter_map(|t| {
                    t.audible.clear();
                    Some((t.web.clone()?, t.media_frame.clone()))
                })
                .collect()
        });
        for (web, frame) in others {
            self.eval(&web, "globalThis.peakHold&&peakHold()", frame.as_deref());
        }
        self.sound_changed(false);
        let loaded = self.st(|s| s.tabs.iter().find(|t| t.id == id).and_then(|t| t.web.clone()));
        self.select(id);
        // A video that was only paused goes on where it was.
        if let Some(web) = loaded {
            self.eval(&web, "globalThis.peakBusy=false;document.querySelector('video')?.play()", None);
        }
    }

    // ---- the player alone, or all of YouTube

    /// Switches the video on screen, and goes on at the same moment. On other
    /// YouTube pages it chooses how videos open.
    pub(super) fn switch_player(&self) {
        let Some((id, url)) = self.active_tab(|t| (t.id, t.url.clone())) else { return };
        let url = self.active_web().map(|w| web_url(&w)).filter(|u| core::is_video(u)).unwrap_or(url);
        if !core::is_video(&url) {
            if youtube(&url) {
                let on = self.change(|s| {
                    s.light_video = !s.light_video;
                    s.light_video
                });
                self.install_scripts();
                // Pages that are open already learn of it when they load again.
                self.say(if on { "Videos now open in the player only. Reloading" } else { "Videos now open on full YouTube. Reloading" });
                if let Some(w) = self.active_web() {
                    unsafe { w.reload() };
                }
            }
            return;
        }
        let to_player = !core::is_player(&url);
        let go = move |me: &Delegate, secs: u64| {
            // You may have moved on while the page was asked for the time.
            let there = me.st(|s| s.active == id && s.tabs.iter().any(|t| t.id == id));
            let Some(full) = core::video_at(&url, secs).filter(|_| there) else { return };
            let to = if to_player { core::light_video(&full).unwrap_or(full) } else { full };
            me.active_tab(|t| t.full_video = !to_player);
            me.go(id, &to);
        };
        if self.active_web().is_none() {
            go(self, 0);
            return;
        }
        self.ask_page("String(Math.floor([...document.querySelectorAll('video')].map(v=>v.currentTime||0).sort((a,b)=>b-a)[0]||0))", move |me, r| {
            go(me, r.and_then(|t| t.parse().ok()).unwrap_or(0));
        });
    }

    // ---- loading screens

    /// The current tab, its address, and since when its loading screen is up.
    fn cover_now(&self) -> Option<(u64, String, f64)> {
        self.st(|s| {
            let t = s.tabs.iter().find(|t| t.id == s.active)?;
            let show = s.settings.splash && s.extra.split.is_none() && s.extra.preview != Some(t.id) && t.web.is_some();
            Some((t.id, core::lasting(&t.url), t.cover.filter(|_| show)?))
        })
    }

    /// Shows the page, ready or not.
    pub(super) fn uncover(&self) {
        let motion = self.st(|s| {
            let active = s.active;
            if let Some(t) = s.tabs.iter_mut().find(|t| t.id == active) {
                t.cover = None;
            }
            s.extra.motion.clone()
        });
        motion.start(Move::Uncover, clock());
        self.refresh_soon();
    }

    /// Before the next frame, so an empty page is never seen.
    pub(super) fn cover_at_once(&self) {
        if self.cover_now().is_some() {
            let private = self.active_tab(|t| t.private).unwrap_or(false);
            self.draw_cover(self.ui().page.frame(), self.is_dark(), private);
        }
    }

    fn draw_cover(&self, page: NSRect, dark: bool, private: bool) {
        let ui = self.ui();
        let icons = HashMap::new();
        if let Some((id, url, start)) = self.cover_now() {
            // Going to a new site, the address already says where.
            let url = self.active_web().map(|w| web_url(&w)).filter(|u| core::is_web(u)).unwrap_or(url);
            let new = self.st(|s| s.extra.covered.replace((id, url.clone())).is_none_or(|c| c.0 != id));
            if new || ui.cover.isHidden() {
                self.st(|s| s.extra.cover_part = 0.0);
            }
            let (at, scene) = splash::screen(&splash::of(&url).0, clock() - start > 5.0, page.size.width, page.size.height, dark, private);
            ui.cover.setFrame(page);
            ui.cover.setAlphaValue(1.0);
            ui.cover.setHidden(false);
            ui.cover.show(scene, &icons);
            ui.motif.setFrame(area(&at));
            ui.motif.setHidden(false);
            self.draw_motif(&url, start, dark, private);
            self.next_cover_tick();
            return;
        }
        // Fading away, over the page that is ready.
        let fade = 1.0 - self.st(|s| s.extra.motion.clone()).at(Move::Uncover, clock()).clamp(0.0, 1.0);
        let same = self.st(|s| s.extra.covered.as_ref().is_some_and(|c| c.0 == s.active));
        ui.cover.setHidden(fade <= 0.0 || !same || ui.cover.isHidden());
        ui.cover.setAlphaValue(fade);
        if ui.cover.isHidden() {
            self.st(|s| s.extra.covered = None);
        }
    }

    fn draw_motif(&self, url: &str, start: f64, dark: bool, private: bool) {
        let real = self.active_web().map_or(0.0, |w| unsafe { w.estimatedProgress() });
        let part = self.st(|s| {
            // Slows down near the end while it waits for the page to be ready.
            let goal = if s.tabs.iter().any(|t| t.id == s.active && t.ready) { 1.0 } else { real.min(0.94) };
            s.extra.cover_part += (goal - s.extra.cover_part).max(0.0) * 0.14;
            s.extra.cover_part
        });
        let (_, motif, hot) = splash::of(url);
        // Basic stands still, at a moment that shows the whole drawing.
        let t = if theme::still() { 2.3 } else { clock() - start };
        self.ui().motif.show(splash::draw(motif, hot, t, part, dark, private), &HashMap::new());
    }

    fn next_cover_tick(&self) {
        if !self.st(|s| std::mem::replace(&mut s.extra.cover_queued, true)) {
            let wait = if theme::still() { 0.15 } else { 1.0 / 30.0 };
            unsafe { self.performSelector_withObject_afterDelay(sel!(coverTick:), None, wait) };
        }
    }

    /// Thirty times a second, but only while a loading screen is on display.
    pub(super) fn cover_tick(&self) {
        let Some((id, _, start)) = self.cover_now() else { return };
        let url = self.active_web().map(|w| web_url(&w)).unwrap_or_default();
        let (ready, private) = self.active_tab(|t| (t.ready, t.private)).unwrap_or_default();
        let age = clock() - start;
        let busy = self.active_web().is_some_and(|w| unsafe { w.isLoading() });
        // Some pages never finish, and some never say that they are ready.
        let limit = match (splash::known(&url), busy) {
            (true, true) => 15.0,
            (false, true) => 10.0,
            (_, false) => 9.0,
        };
        if ready && age > 0.35 || age > limit {
            self.uncover();
            return;
        }
        if self.st(|s| s.extra.covered.as_ref().is_none_or(|c| c.0 != id)) || (4.9..5.3).contains(&age) {
            self.refresh(); // another tab, or time to offer a way out
            return;
        }
        if !self.ui().window.isMiniaturized() {
            self.draw_motif(&url, start, self.is_dark(), private);
        }
        self.next_cover_tick();
    }

    // ---- mini player

    pub(super) fn toggle_mini(&self) {
        if let Some(id) = self.st(|s| s.extra.mini) {
            self.select(id); // brings it back into the window
            return;
        }
        let id = self.st(|s| {
            let player = |t: &&Tab| core::is_player(&t.url) && t.web.is_some() && s.extra.peek != Some(t.id);
            s.tabs.iter().find(|t| t.id == s.active).filter(player).or(s.tabs.iter().find(|t| player(t) && !t.audible.is_empty())).map(|t| t.id)
        });
        match id {
            Some(id) => self.start_mini(id),
            None => self.say("The mini player works with the light YouTube player"),
        }
    }

    pub(super) fn start_mini(&self, id: u64) {
        // Show something else in the window first.
        let next = self.st(|s| {
            s.extra.gone(id);
            if s.active != id {
                return Some(s.active);
            }
            let t = s.tabs.iter().find(|t| t.id == id)?;
            let usable = |o: u64| s.tabs.iter().any(|t| t.id == o && !t.queued) && o != id;
            t.opener.filter(|o| usable(*o)).or(t.parent.filter(|o| usable(*o))).or(s.tabs.iter().find(|t| usable(t.id)).map(|t| t.id))
        });
        self.wake(id);
        match next {
            Some(n) if n != self.st(|s| s.active) => self.select(n),
            None => self.open_tab(core::START, false, false),
            _ => {}
        }
        let Some(web) = self.st(|s| s.tabs.iter().find(|t| t.id == id).and_then(|t| t.web.clone())) else { return };
        let panel = self.st(|s| s.extra.panel.clone()).unwrap_or_else(|| self.make_panel());
        if let Some(v) = panel.contentView() {
            web.removeFromSuperview();
            web.setFrame(v.bounds());
            v.addSubview(&web);
        }
        panel.orderFrontRegardless();
        self.st(|s| {
            s.extra.panel = Some(panel);
            s.extra.mini = Some(id);
        });
        self.refresh_soon();
    }

    fn make_panel(&self) -> Retained<NSPanel> {
        let mtm = self.mtm();
        let screen = self.ui().window.screen().map_or(rect(0.0, 0.0, 1440.0, 900.0), |s| s.visibleFrame());
        let at = rect(screen.origin.x + screen.size.width - 440.0, screen.origin.y + 24.0, 416.0, 234.0);
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            at,
            NSWindowStyleMask::Titled
                | NSWindowStyleMask::Closable
                | NSWindowStyleMask::Resizable
                | NSWindowStyleMask::UtilityWindow
                | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            false,
        );
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setTitle(&ns("Peak"));
        panel.setFloatingPanel(true);
        panel.setHidesOnDeactivate(false);
        panel.setBecomesKeyOnlyIfNeeded(true);
        panel.setContentAspectRatio(NSSize::new(16.0, 9.0));
        panel.setContentMinSize(NSSize::new(240.0, 135.0));
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::FullScreenAuxiliary,
        );
        panel.setFrameAutosaveName(&ns("PeakMini"));
        panel.setDelegate(Some(ProtocolObject::from_ref(self)));
        panel
    }

    /// Takes a page out of the mini player, because it is needed elsewhere.
    pub(super) fn leave_mini(&self, id: u64) {
        let panel = self.st(|s| {
            let here = s.extra.mini == Some(id);
            if here {
                s.extra.mini = None;
            }
            s.extra.panel.clone().filter(|_| here)
        });
        let Some(panel) = panel else { return };
        for v in panel.contentView().map(|v| v.subviews().to_vec()).unwrap_or_default() {
            v.removeFromSuperview();
        }
        panel.orderOut(None);
    }

    /// The mini player's own close button stops the video.
    pub(super) fn mini_closed(&self, n: &NSNotification) {
        let (panel, mini) = self.st(|s| (s.extra.panel.clone(), s.extra.mini));
        let from = n.object().map_or(std::ptr::null(), |o| Retained::as_ptr(&o).cast::<NSPanel>());
        let (Some(panel), Some(id)) = (panel, mini) else { return };
        if std::ptr::eq(from, Retained::as_ptr(&panel)) {
            self.sleep_tab(id);
        }
    }

    // ---- focus mode

    pub(super) fn hover_focus(&self, from: Kind, spot: Option<Spot>) {
        if from != Kind::Top || !self.st(|s| s.extra.focus) {
            return;
        }
        if spot.is_some() {
            if self.st(|s| !std::mem::replace(&mut s.extra.focus_out, true)) {
                self.layout();
            }
        } else {
            unsafe { self.performSelector_withObject_afterDelay(sel!(hideFocusBar:), None, 0.6) };
        }
    }

    pub(super) fn hide_focus_bar(&self) {
        let busy = self.ui().address.currentEditor().is_some();
        let hide = self.st(|s| {
            // Still in use: the pointer is on it, or its stairs are open.
            let used = busy || s.hover.is_some() || s.open_stack.is_some();
            s.extra.focus && !used && std::mem::replace(&mut s.extra.focus_out, false)
        });
        if hide {
            self.layout();
        } else if self.st(|s| s.extra.focus && s.extra.focus_out && s.hover.is_none()) {
            unsafe { self.performSelector_withObject_afterDelay(sel!(hideFocusBar:), None, 0.6) };
        }
    }

    // ---- themes and motion

    /// Picks the theme for this moment.
    pub(super) fn use_theme(&self) -> Theme {
        let reduce: bool = unsafe { msg_send![&*NSWorkspace::sharedWorkspace(), accessibilityDisplayShouldReduceMotion] };
        let (day, night, still) = self.st(|s| (s.settings.theme, s.settings.theme_night, !s.settings.motion || s.extra.saving));
        let t = theme::pick(day, night, hour());
        theme::set(t);
        theme::set_still(still || reduce);
        t
    }

    /// Looks for a new theme, and lets everything that depends on it know.
    pub(super) fn theme_changed(&self) {
        let t = self.use_theme();
        let (old, motion) = self.st(|s| (s.extra.shown.replace(t), s.extra.motion.clone()));
        let again = self.st(|s| std::mem::take(&mut s.extra.redraw_pages));
        let now = clock();
        if old != Some(t) {
            let ui = self.ui();
            for (field, size) in [(&**ui.address, 13.0), (&*ui.find_field, 13.0), (&*ui.command_field, 17.0)] {
                field.setFont(Some(&font(size, false)));
            }
            self.fun_changed();
            if let Some(old) = old {
                self.st(|s| s.extra.before = old);
                motion.start(Move::Theme, now);
            }
        }
        if old.is_some_and(|o| o != t) || again {
            let pages: Vec<_> = self.st(|s| s.tabs.iter().filter(|t| t.url.starts_with("peak://")).filter_map(|t| t.web.clone()).collect());
            for web in pages {
                unsafe { web.reload() };
            }
        }
        let part = motion.at(Move::Theme, now).clamp(0.0, 1.0);
        let before = self.st(|s| s.extra.before);
        let dark = NSApplication::sharedApplication(self.mtm()).effectiveAppearance().name().to_string().contains("Dark");
        theme::set_change((part < 1.0).then_some((before, dark, part)));
        // The text cursor must show on dark bars, even while websites are light.
        let dark = self.is_dark();
        let name = unsafe { if dark { NSAppearanceNameDarkAqua } else { NSAppearanceNameAqua } };
        let ui = self.ui();
        for v in [&ui.top, &ui.command] {
            if v.appearance().is_none_or(|a| a.name().to_string() != name.to_string()) {
                v.setAppearance(NSAppearance::appearanceNamed(name).as_deref());
            }
        }
    }

    /// Compares this frame with the last one, and starts what should move.
    pub(super) fn animate(&self, look: &mut Look) {
        let now = clock();
        let (last, motion) = self.st(|s| (s.extra.last.clone(), s.extra.motion.clone()));
        let new = self.st(|s| Last {
            width: look.width,
            front: look::front(look),
            tabs: look.tabs.iter().map(|t| t.id).collect(),
            hover: look.hover,
            stairs: look.open_stack,
            peek: s.extra.peek.is_some(),
            command: s.extra.command.is_some(),
            ask: s.extra.ask.is_some(),
            toast: !s.message.is_empty(),
        });
        let mut slide = self.st(|s| s.extra.slide);
        if let (Some(a), Some(b)) = (last.front, new.front) {
            if a.0 != b.0 && last.width == new.width {
                // From where the highlight is right now, even if it was still moving.
                slide = a.1 + slide * (1.0 - motion.at(Move::Front, now)) - b.1;
                motion.start(Move::Front, now);
            }
        }
        if !last.tabs.is_empty() {
            for t in look.tabs.iter().filter(|t| !t.pinned && !last.tabs.contains(&t.id)) {
                motion.start(Move::Tab(t.id), now);
            }
        }
        if new.hover.is_some() && new.hover != last.hover {
            motion.start(Move::Hover, now);
        }
        if new.stairs.is_some() && new.stairs != last.stairs {
            motion.start(Move::Stairs, now);
        }
        for (m, a, b) in [
            (Move::Peek, last.peek, new.peek),
            (Move::Command, last.command, new.command),
            (Move::Ask, last.ask, new.ask),
            (Move::Toast, last.toast, new.toast),
        ] {
            if b && !a {
                motion.start(m, now);
            }
        }
        look.slide = (slide * (1.0 - motion.at(Move::Front, now))).round();
        look.hover_left = (1.0 - motion.at(Move::Hover, now)).clamp(0.0, 1.0);
        look.stairs_left = (1.0 - motion.at(Move::Stairs, now)).clamp(0.0, 1.0);
        look.growing = look.tabs.iter().map(|t| (t.id, motion.at(Move::Tab(t.id), now))).filter(|g| g.1 < 1.0).collect();
        self.st(|s| {
            s.extra.last = new;
            s.extra.slide = slide;
        });
    }

    /// Fades a view in, and tells how far it has come.
    pub(super) fn arrive(&self, view: &NSView, m: Move) -> f64 {
        let at = self.st(|s| s.extra.motion.clone()).at(m, clock());
        view.setAlphaValue(at.clamp(0.0, 1.0));
        at
    }

    /// Draws the next frame if something still moves. Otherwise nothing runs.
    pub(super) fn keep_moving(&self) {
        let busy = self.st(|s| s.extra.motion.clone()).busy(clock());
        if busy && !self.st(|s| std::mem::replace(&mut s.extra.moving, true)) {
            unsafe { self.performSelector_withObject_afterDelay(sel!(motionTick:), None, 1.0 / 60.0) };
        }
    }

    pub(super) fn jokes(&self) -> String {
        std::fs::read_to_string(self.file("jokes.txt")).unwrap_or_default()
    }

    pub(super) fn edit_jokes(&self) {
        let path = self.file("jokes.txt");
        if !path.exists() {
            let text = format!("# One joke per line. Save, then open a new tab in the Cool theme.\n{}", theme::JOKES);
            if std::fs::write(&path, text).is_err() {
                self.say("The file couldn't be made");
                return;
            }
        }
        let _ = std::process::Command::new("/usr/bin/open").arg("-t").arg(&path).spawn();
    }

    // ---- drawing

    pub(super) fn draw_extras(&self, look: &Look, size: NSSize) {
        let ui = self.ui();
        let icons = HashMap::new();
        let hover = look.hover;
        // After a swipe the new page comes in from that side.
        let (from, held) = self.st(|s| (s.extra.page_from, s.extra.swipe.is_some_and(|w| w.taken)));
        let off = (from * (1.0 - self.st(|s| s.extra.motion.clone()).at(Move::Page, clock())) * 110.0).round();
        let at = ui.page.frame();
        if !held && at.origin.x != off {
            ui.page.setFrameOrigin(NSPoint::new(off, at.origin.y));
        }
        let page = ui.page.frame();

        let preview = self.st(|s| {
            let id = s.extra.preview.filter(|id| *id == s.active)?;
            let t = s.tabs.iter().find(|t| t.id == id)?;
            let list: Vec<u64> = s.tabs.iter().filter(|k| k.stack() == t.stack() && k.parent.is_some()).map(|k| k.id).collect();
            let place = format!("{} of {} in this stack", list.iter().position(|k| *k == id).map_or(1, |i| i + 1), list.len().max(1));
            let other = s.tabs.iter().any(|k| k.id != id && !k.audible.is_empty());
            let video = study::video_id(&t.url).unwrap_or_default();
            let image = s.extra.thumbs.iter().find(|x| x.0 == video).and_then(|x| x.1.clone());
            Some((t.title.clone(), place, other, image))
        });
        ui.preview.setHidden(preview.is_none());
        self.draw_cover(page, look.dark, look.private);
        if let Some((title, place, other, image)) = preview {
            ui.preview.setFrame(page);
            let title = if title.is_empty() { "YouTube video" } else { &title };
            let scene = look::preview(title, &place, other, image.is_some(), page.size.width, page.size.height, hover, look.dark);
            let icons = HashMap::from([(look::THUMB.to_string(), image)]);
            ui.preview.show(scene, &icons);
        }

        let halves = self.st(|s| s.extra.split.filter(|(a, b)| s.active == *a || s.active == *b).map(|(a, _)| (s.active == a, s.extra.ratio)));
        ui.divider.setHidden(halves.is_none());
        if let Some((left, ratio)) = halves {
            let x = page.origin.x + (page.size.width * ratio).round() - 4.0;
            ui.divider.setFrame(rect(x, page.origin.y, 7.0, page.size.height));
            ui.divider.show(look::divider(page.size.height, left, hover, look.dark), &icons);
        }

        let peek = self.st(|s| {
            let id = s.extra.peek?;
            s.tabs.iter().find(|t| t.id == id).map(|t| (t.title.clone(), t.url.clone(), t.web.clone()))
        });
        ui.veil.setHidden(peek.is_none());
        if let Some((title, url, web)) = peek {
            ui.veil.setFrame(page);
            self.arrive(&ui.veil, Move::Peek);
            let title = if title.is_empty() { core::site(&url).unwrap_or_default() } else { title };
            let scene = look::peek(&title, page.size.width, page.size.height, hover, look.dark);
            if let Some(web) = web {
                web.setFrame(area(&scene.address));
            }
            ui.veil.show(scene, &icons);
        }

        let bar = self.st(|s| {
            let c = s.extra.command.as_ref()?;
            let items: Vec<Item> =
                c.items.iter().map(|(i, _)| Item { kind: i.kind, title: i.title.clone(), hint: i.hint.clone() }).collect();
            Some(look::command(&items, c.chosen, hover, size.width, look.dark))
        });
        ui.command.setHidden(bar.is_none());
        if let Some((at, scene)) = bar {
            let y = size.height - look::TABS_H - 60.0 - at.h;
            let in_now = self.arrive(&ui.command, Move::Command);
            ui.command.setFrame(rect(((size.width - at.w) / 2.0).round(), y + (1.0 - in_now) * 18.0, at.w, at.h));
            ui.command_field.setFrame(area(&scene.address));
            ui.command_field.setTextColor(Some(&color(look::Rgba(look::colors(look.dark, false).text, 1.0))));
            ui.command.show(scene, &icons);
        }

        let ask = self.st(|s| {
            Some(match s.extra.ask.as_ref()? {
                Ask::Login { host, user, update, .. } => {
                    let title = if *update { "Update this password?" } else { "Save this password?" };
                    let who = if user.is_empty() { host.clone() } else { format!("{user} for {host}") };
                    (title, who, vec!["Save", "Not now", "Never"])
                }
                Ask::Backup => (
                    "Keep a backup of Peak?",
                    "One locked file to bring everything back.".to_string(),
                    vec!["Choose a place…", "Later"],
                ),
            })
        });
        ui.ask.setHidden(ask.is_none());
        if let Some((title, text, buttons)) = ask {
            let (w, h, scene) = look::ask(title, &text, &buttons, hover, look.dark);
            let in_now = self.arrive(&ui.ask, Move::Ask);
            ui.ask.setFrame(rect(size.width - w + (1.0 - in_now) * 30.0, page.origin.y + page.size.height - h, w, h));
            ui.ask.show(scene, &icons);
        }
    }

    // ---- command bar and sums

    pub(super) fn toggle_command(&self) {
        if self.st(|s| s.extra.command.is_some()) {
            self.close_command();
            return;
        }
        self.ui().command_field.setStringValue(&ns(""));
        self.fill_command("");
        self.refresh(); // the field must be on screen before it can be typed in
        self.ui().window.makeFirstResponder(Some(&self.ui().command_field));
    }

    fn close_command(&self) {
        self.st(|s| s.extra.command = None);
        self.focus_page();
        self.refresh_soon();
    }

    fn fill_command(&self, typed: &str) {
        let typed = typed.trim();
        let item = |kind, title: &str, hint: &str| Item { kind, title: title.to_string(), hint: hint.to_string() };
        let sum = study::calculate(typed).filter(|_| typed.chars().any(|c| !c.is_ascii_digit() && c != '.')).map(study::show_number);
        let items = self.st(|s| {
            let mut found: Vec<(u32, Item, Go)> = vec![];
            for t in s.tabs.iter().filter(|t| t.id != s.active && s.extra.peek != Some(t.id)) {
                let site = core::site(&core::lasting(&t.url)).unwrap_or_default();
                let n = study::score(&format!("{} {site}", t.title), typed);
                let title = if t.title.is_empty() { "New Tab" } else { &t.title };
                found.push((n * 10 + 5 * u32::from(n > 0), item(ItemKind::Tab, title, "Tab"), Go::Tab(t.id)));
            }
            if !typed.is_empty() {
                for (name, words, key, action) in commands() {
                    let n = study::score(name, typed).max(study::score(words, typed) * 2 / 3);
                    found.push((n * 10 + 4 * u32::from(n > 0), item(ItemKind::Command, name, key), Go::Run(action)));
                }
                for t in theme::ALL {
                    let n = study::score(&format!("{} theme", t.name()), typed).max(study::score("theme look colours", typed) * 2 / 3);
                    found.push((n * 10 + 2 * u32::from(n > 0), item(ItemKind::Command, &format!("Theme: {}", t.name()), ""), Go::Theme(t as u8)));
                }
                for (i, w) in s.workspaces.iter().enumerate() {
                    let n = study::score(&w.name, typed);
                    found.push((n * 10, item(ItemKind::Command, &format!("Open workspace {}", w.name), ""), Go::Workspace(i)));
                }
                let mut seen = BTreeSet::new();
                let pages = s.bookmarks.iter().map(|p| (ItemKind::Bookmark, p)).chain(s.history.iter().rev().take(3000).map(|p| (ItemKind::History, p)));
                for (kind, p) in pages {
                    let site = core::site(&p.url).unwrap_or_default();
                    let n = study::score(&p.title, typed).max(study::score(&site, typed));
                    if n > 0 && seen.insert(p.url.clone()) {
                        let more = if kind == ItemKind::Bookmark { 3 } else { 0 };
                        let title = if p.title.is_empty() { &p.url } else { &p.title };
                        found.push((n * 10 + more, item(kind, title, &site), Go::Open(p.url.clone())));
                    }
                }
            }
            found.retain(|f| f.0 > 0);
            found.sort_by_key(|f| std::cmp::Reverse(f.0));
            let mut list: Vec<(Item, Go)> = vec![];
            if let Some(v) = sum {
                list.push((item(ItemKind::Sum, &v, "Copy"), Go::Copy(v.clone())));
            }
            list.extend(found.into_iter().take(7).map(|(_, i, g)| (i, g)));
            if !typed.is_empty() {
                let url = core::resolve(typed, s.settings.google);
                let who = if s.settings.google { "Google" } else { "DuckDuckGo" };
                let searching = url.contains("google.com/search") || url.contains("duckduckgo.com/?q");
                let title = if searching { format!("Search {who} for “{typed}”") } else { format!("Go to {}", core::pretty(&url)) };
                list.push((item(ItemKind::Search, &title, ""), Go::Open(url)));
                if s.settings.page_memory {
                    let find = format!("{}?q={}", core::HISTORY, core::encode(typed));
                    list.push((item(ItemKind::History, &format!("Find “{typed}” inside pages you've read"), ""), Go::Open(find)));
                }
            }
            list
        });
        self.st(|s| s.extra.command = Some(Command { items, chosen: 0 }));
    }

    pub(super) fn typed_more(&self, n: &NSNotification) {
        let ui = self.ui();
        let from = n.object().map_or(std::ptr::null(), |o| Retained::as_ptr(&o).cast::<NSTextField>());
        if std::ptr::eq(from, Retained::as_ptr(&ui.command_field)) {
            self.fill_command(&ui.command_field.stringValue().to_string());
            self.refresh_soon();
        } else if std::ptr::eq(from, Retained::as_ptr(&ui.address).cast::<NSTextField>()) {
            let text = ui.address.stringValue().to_string();
            let answer = study::is_formula(&text).then(|| study::calculate(&text).map(study::show_number)).flatten().or_else(|| theme::run(&text));
            self.st(|s| s.extra.answer = answer);
            self.refresh_soon();
        }
    }

    /// Up, down and Esc in the command bar.
    pub(super) fn command_key(&self, cmd: Sel) -> bool {
        let by: isize = if cmd == sel!(moveDown:) || cmd == sel!(insertTab:) {
            1
        } else if cmd == sel!(moveUp:) || cmd == sel!(insertBacktab:) {
            -1
        } else if cmd == sel!(cancelOperation:) {
            self.close_command();
            return true;
        } else {
            return false;
        };
        self.st(|s| {
            if let Some(c) = s.extra.command.as_mut().filter(|c| !c.items.is_empty()) {
                c.chosen = (c.chosen as isize + by).rem_euclid(c.items.len() as isize) as usize;
            }
        });
        self.refresh_soon();
        true
    }

    pub(super) fn command_run(&self, n: usize) {
        let go = self.st(|s| {
            let c = s.extra.command.take()?;
            c.items.into_iter().nth(n).map(|(_, g)| g)
        });
        self.close_command();
        match go {
            Some(Go::Tab(id)) => self.select(id),
            Some(Go::Open(url)) => self.open_tab(&url, false, false),
            Some(Go::Copy(text)) => {
                self.copy(&text);
                self.say(&format!("Copied {text}"));
            }
            Some(Go::Theme(n)) => self.change(|s| s.theme = n),
            Some(Go::Workspace(i)) => {
                let w = self.st(|s| s.workspaces.get(i).cloned());
                let ids = w.map(|w| self.add_pages(&w.tabs)).unwrap_or_default();
                if let Some(id) = ids.first() {
                    self.select(*id);
                }
            }
            Some(Go::Run(action)) => {
                let app = NSApplication::sharedApplication(self.mtm());
                unsafe { app.sendAction_to_from(action, Some(self), None) };
            }
            None => {}
        }
    }

    fn copy(&self, text: &str) {
        let board = NSPasteboard::generalPasteboard();
        board.clearContents();
        board.setString_forType(&ns(text), unsafe { NSPasteboardTypeString });
    }

    // ---- notes, reading list, citations, page memory, sponsors

    /// Runs a page script and hands over the text it returns.
    fn ask_page(&self, js: &str, then: impl Fn(&Delegate, Option<String>) + 'static) {
        let Some(web) = self.active_web() else { return };
        let me = self.retain();
        let done = RcBlock::new(move |r: *mut AnyObject, _e: *mut NSError| {
            let r = unsafe { Retained::retain(r) }.and_then(|o| o.downcast::<NSString>().ok());
            then(&me, r.map(|s| s.to_string()));
        });
        unsafe {
            web.evaluateJavaScript_inFrame_inContentWorld_completionHandler(
                &ns(js),
                None,
                &WKContentWorld::defaultClientWorld(self.mtm()),
                Some(&done),
            )
        };
    }

    fn save_notes(&self) {
        let list = self.st(|s| s.extra.notes.clone());
        core::save(&self.file("notes.json"), &list);
    }

    pub(super) fn highlight_text(&self) {
        let id = self.st(|s| s.extra.notes.iter().map(|n| n.id).max().unwrap_or(0)) + 1;
        self.ask_page(&format!("globalThis.peakMark?peakMark({id}):'none'"), |me, r| {
            me.say(if r.as_deref() == Some("ok") { "Highlighted. Click it to add a note" } else { "Select some text first" });
        });
    }

    pub(super) fn save_article(&self) {
        let Some((url, private)) = self.active_tab(|t| (core::lasting(&t.url), t.private)) else { return };
        let js = concat!("globalThis.peakKeep=true;", include_str!("../../assets/reader.js"));
        self.ask_page(js, move |me, r| {
            let found = r.and_then(|t| serde_json::from_str::<Article>(&t).ok()).filter(|a| !a.html.is_empty());
            let Some(a) = found else {
                me.say("No article found on this page");
                return;
            };
            let time = core::now();
            let a = Article { id: time, url: url.clone(), time, ..a };
            let _ = std::fs::create_dir_all(me.file("reading"));
            core::save(&me.file("reading").join(format!("{time}.json")), &a);
            me.say(if private { "Saved for offline, outside this private tab" } else { "Saved for offline" });
        });
    }

    fn articles(&self) -> Vec<Article> {
        let files = std::fs::read_dir(self.file("reading")).into_iter().flatten().flatten();
        let mut list: Vec<Article> = files
            .filter(|f| f.path().extension().is_some_and(|e| e == "json"))
            .filter_map(|f| serde_json::from_str(&std::fs::read_to_string(f.path()).ok()?).ok())
            .collect();
        list.sort_by_key(|a| std::cmp::Reverse(a.time));
        list
    }

    /// What some built-in pages need from the disk.
    #[allow(clippy::type_complexity)]
    pub(super) fn page_facts(&self, url: &str, query: &str) -> (Vec<Article>, Vec<(Page, String)>, Vec<(u64, String, String)>) {
        let articles = if url.starts_with(core::READING) { self.articles() } else { vec![] };
        let hits = if url.starts_with(core::HISTORY) && query.trim().len() > 1 {
            let text = std::fs::read_to_string(self.file("read.jsonl")).unwrap_or_default();
            study::search_read(&text, query, 20)
        } else {
            vec![]
        };
        let logins = if url.starts_with(core::PASSWORDS) && self.open_vault() {
            self.st(|s| {
                let mut l: Vec<_> = s.extra.vault.iter().flat_map(|v| &v.logins).map(|l| (l.id, l.host.clone(), l.user.clone())).collect();
                l.sort_by(|a, b| a.1.cmp(&b.1));
                l
            })
        } else {
            vec![]
        };
        (articles, hits, logins)
    }

    pub(super) fn cite(&self, bibtex: bool) {
        self.ask_page(include_str!("../../assets/cite.js"), move |me, r| {
            let Some(s) = r.and_then(|t| serde_json::from_str::<study::Source>(&t).ok()) else {
                me.say("This page can't be cited");
                return;
            };
            me.copy(&if bibtex { study::bibtex(&s, core::now()) } else { study::apa(&s) });
            me.say(if bibtex { "BibTeX citation copied. Check it before you use it" } else { "APA citation copied. Check it before you use it" });
        });
    }

    /// Messages from the page scripts of this file. True if it was one.
    pub(super) fn extra_message(&self, web: &WKWebView, m: &WKScriptMessage, body: &str) -> bool {
        let (kind, rest) = body.split_once('|').unwrap_or((body, ""));
        let Some((id, url, title, private)) = self.tab_by_web(web, |t| (t.id, t.url.clone(), t.title.clone(), t.private)) else {
            return false;
        };
        let key = study::note_key(&url);
        match kind {
            "marks?" => {
                let list: Vec<Note> = self.st(|s| s.extra.notes.iter().filter(|n| n.url == key).cloned().collect());
                if !list.is_empty() {
                    self.eval(web, &format!("globalThis.peakMarks&&peakMarks({})", core::json(&list)), None);
                }
            }
            "mark" => {
                if let Ok(n) = serde_json::from_str::<Note>(rest) {
                    if private {
                        self.say("Private tab: this highlight won't be kept");
                        return true;
                    }
                    self.st(|s| {
                        s.extra.notes.retain(|o| o.id != n.id);
                        s.extra.notes.push(Note { url: key, title, time: core::now(), ..n });
                    });
                    self.save_notes();
                }
            }
            "markset" | "markdel" => {
                let (n, text) = rest.split_once('|').unwrap_or((rest, ""));
                let n: u64 = n.parse().unwrap_or(0);
                // Only notes of this very page.
                self.st(|s| {
                    if kind == "markdel" {
                        s.extra.notes.retain(|o| o.id != n || o.url != key);
                    } else if let Some(o) = s.extra.notes.iter_mut().find(|o| o.id == n && o.url == key) {
                        o.note = text.to_string();
                    }
                });
                self.save_notes();
            }
            "read" => {
                let keep = self.st(|s| s.settings.page_memory) && !private && core::is_web(&url) && !study::too_private(&url);
                if keep {
                    let line = core::json(&study::Read { url: key, title, time: core::now(), text: rest.to_string() }) + "\n";
                    use std::io::Write;
                    let file = std::fs::OpenOptions::new().create(true).append(true).open(self.file("read.jsonl"));
                    if let Ok(mut f) = file {
                        let _ = f.write_all(line.as_bytes());
                    }
                }
            }
            "sponsors?" => {
                let Some(video) = study::video_id(&format!("https://youtu.be/{rest}")) else { return true };
                if private || !self.st(|s| s.settings.sponsors) {
                    return true;
                }
                std::thread::spawn(move || {
                    let url = format!("https://sponsor.ajay.app/api/skipSegments/{}?category=sponsor&category=selfpromo", study::sponsor_prefix(&video));
                    let parts = curl(&url).map(|t| study::sponsor_parts(&t, &video)).unwrap_or_default();
                    if let Ok(mut l) = SPONSORS.lock() {
                        l.push((id, video, parts));
                    }
                });
            }
            "skipped" => {
                if self.is_active(web) {
                    self.say(&format!("Skipped {} seconds of sponsor", rest.parse::<u32>().unwrap_or(0)));
                }
            }
            "seekfail" | "seekmiss" => {
                // Replaced each time, so it stays small. It doesn't say which video.
                let text: String = format!("Peak {}\n{kind}\n{rest}\n", env!("CARGO_PKG_VERSION")).chars().take(6000).collect();
                let _ = std::fs::write(self.file("video-click.txt"), text);
                if kind == "seekfail" {
                    self.say("YouTube didn't accept that click. Saved a note in video-click.txt");
                }
            }
            "loginform" => self.login_form(web, m, rest == "1"),
            "login" => self.login_sent(m, rest, private),
            _ => return false,
        }
        true
    }

    // ---- passwords

    /// Loads the saved passwords if there are any. False if they can't be opened.
    fn open_vault(&self) -> bool {
        if self.st(|s| s.extra.vault.is_some()) {
            return true;
        }
        let path = self.file("vault.bin");
        if self.st(|s| s.extra.vault_refused) || !path.exists() {
            return false;
        }
        let key = keychain_get("passwords").ok().flatten().and_then(|k| Key::try_from(k).ok());
        let vault = key.as_ref().and_then(|k| Vault::open(k, &std::fs::read(&path).ok()?));
        if vault.is_none() {
            self.st(|s| s.extra.vault_refused = true);
            self.say("Your saved passwords couldn't be unlocked");
            return false;
        }
        self.st(|s| {
            s.extra.vault = vault;
            s.extra.vault_key = key;
        });
        true
    }

    /// Changes the saved passwords and writes them. Makes the key the first time.
    fn change_vault(&self, f: impl FnOnce(&mut Vault)) -> bool {
        if !self.open_vault() {
            // Passwords that exist but can't be opened must not be replaced.
            if self.file("vault.bin").exists() {
                return false;
            }
            let Some(key) = vault::random::<32>() else { return false };
            if !keychain_set("passwords", &key) {
                self.say("The Keychain didn't accept the key, so nothing was saved");
                return false;
            }
            self.st(|s| {
                s.extra.vault = Some(Vault::default());
                s.extra.vault_key = Some(key);
            });
        }
        let data = self.st(|s| {
            let v = s.extra.vault.as_mut()?;
            f(v);
            v.seal(s.extra.vault_key.as_ref()?)
        });
        let ok = data.is_some_and(|d| write_safely(&self.file("vault.bin"), &d).is_ok());
        if !ok {
            self.say("The passwords couldn't be saved");
        }
        self.refresh_soon();
        ok
    }

    fn frame_origin(m: &WKScriptMessage) -> Option<(Retained<WKFrameInfo>, String)> {
        let frame = unsafe { m.frameInfo() };
        let origin = unsafe { frame.securityOrigin() };
        let (https, host, port) = unsafe { (origin.protocol().to_string() == "https", origin.host().to_string(), origin.port()) };
        (https && !host.is_empty() && (port == 0 || port == 443)).then_some((frame, host))
    }

    fn login_form(&self, web: &WKWebView, m: &WKScriptMessage, here: bool) {
        let Some((frame, host)) = Self::frame_origin(m) else { return };
        if here {
            self.open_vault();
        }
        self.tab_by_web(web, |t| {
            if here {
                t.login = Some((frame, host));
            } else if t.login.as_ref().is_some_and(|(_, h)| *h == host) {
                t.login = None;
            }
        });
        self.refresh_soon();
    }

    fn login_sent(&self, m: &WKScriptMessage, json: &str, private: bool) {
        #[derive(serde::Deserialize)]
        struct Sent {
            user: String,
            password: String,
        }
        let Some((_, host)) = Self::frame_origin(m) else { return };
        let Ok(sent) = serde_json::from_str::<Sent>(json) else { return };
        if private || !self.st(|s| s.settings.save_logins) {
            return;
        }
        self.open_vault();
        let change = self.st(|s| match &s.extra.vault {
            _ if s.extra.vault_refused => Change::Same,
            Some(v) if v.never.contains(&host) => Change::Same,
            Some(v) => v.compare(&host, &sent.user, &sent.password),
            None => Change::New,
        });
        if matches!(change, Change::Same) {
            return;
        }
        let update = matches!(change, Change::Update);
        self.st(|s| {
            s.extra.ask = Some(Ask::Login { host, user: sent.user, password: sent.password, update });
            s.extra.ask_ticks = 0;
        });
        self.refresh_soon();
    }

    /// A button on the question card.
    pub(super) fn answer(&self, n: usize) {
        match (self.st(|s| s.extra.ask.take()), n) {
            (Some(Ask::Login { host, user, password, .. }), 0) => {
                if self.change_vault(|v| v.put(&host, &user, &password, core::now())) {
                    self.say("Password saved");
                }
            }
            (Some(Ask::Login { host, .. }), 2) => {
                self.change_vault(|v| v.never.push(host));
            }
            (Some(Ask::Backup), 0) => self.set_up_backup(),
            _ => {}
        }
        self.refresh_soon();
    }

    pub(super) fn fill_login(&self, view: &Canvas, e: &NSEvent) {
        let Some(host) = self.active_tab(|t| t.login.as_ref().map(|l| l.1.clone())).flatten() else { return };
        let all: Vec<(u64, String)> = self.st(|s| s.extra.vault.iter().flat_map(|v| v.of(&host)).map(|l| (l.id, l.user.clone())).collect());
        if let [(id, _)] = all[..] {
            self.fill_with(id);
            return;
        }
        let m = NSMenu::new(self.mtm());
        for (id, user) in all {
            let name = if user.is_empty() { "No name" } else { &user };
            add_item(self.mtm(), &m, name, sel!(fillFrom:), "", NSEventModifierFlags::empty(), id as isize);
        }
        NSMenu::popUpContextMenu_withEvent_forView(&m, e, view);
    }

    pub(super) fn fill_with(&self, id: u64) {
        let Some((Some(web), Some((frame, host)))) = self.active_tab(|t| (t.web.clone(), t.login.clone())) else { return };
        let login = self.st(|s| s.extra.vault.as_ref()?.logins.iter().find(|l| l.id == id && l.host == host).cloned());
        let Some(l) = login else { return };
        // The page script checks again that the frame is still on this site.
        let js = format!(
            "globalThis.peakFill&&peakFill({},{},{})",
            core::json(&format!("https://{host}")),
            core::json(&l.user),
            core::json(&l.password)
        );
        self.eval(&web, &js, Some(&frame));
    }

    /// Asks for your Mac password before a saved password leaves Peak.
    fn copy_password(&self, id: u64) {
        if self.st(|s| s.extra.unlocked.is_some_and(|t| t.elapsed().as_secs() < 300)) {
            self.copy_now(id);
            return;
        }
        let Some(class) = AnyClass::get(c"LAContext") else { return };
        const OWNER: isize = 2; // Touch ID or the Mac password
        unsafe {
            let context: Retained<NSObject> = msg_send![class, new];
            let can: bool = msg_send![&*context, canEvaluatePolicy: OWNER, error: std::ptr::null_mut::<*mut NSError>()];
            if !can {
                self.say("Set a password for your Mac first");
                return;
            }
            UNLOCK.store(1, Ordering::Release);
            let keep = context.clone();
            let done = RcBlock::new(move |ok: Bool, _e: *mut NSError| {
                let _ = &keep; // the question disappears if this is dropped
                UNLOCK.store(if ok.as_bool() { 2 } else { 3 }, Ordering::Release);
            });
            let _: () = msg_send![&*context, evaluatePolicy: OWNER, localizedReason: &*ns("copy a saved password"), reply: &*done];
        }
        self.st(|s| s.extra.copy_after = Some(id));
        unsafe { self.performSelector_withObject_afterDelay(sel!(unlockTick:), None, 0.25) };
    }

    pub(super) fn unlock_tick(&self) {
        match UNLOCK.load(Ordering::Acquire) {
            1 => unsafe { self.performSelector_withObject_afterDelay(sel!(unlockTick:), None, 0.25) },
            2 => {
                UNLOCK.store(0, Ordering::Release);
                let id = self.st(|s| {
                    s.extra.unlocked = Some(Instant::now());
                    s.extra.copy_after.take()
                });
                if let Some(id) = id {
                    self.copy_now(id);
                }
            }
            _ => {
                self.st(|s| s.extra.copy_after = None);
            }
        }
    }

    fn copy_now(&self, id: u64) {
        let password = self.st(|s| s.extra.vault.as_ref()?.logins.iter().find(|l| l.id == id).map(|l| l.password.clone()));
        let Some(password) = password else { return };
        self.copy(&password);
        let board = NSPasteboard::generalPasteboard();
        // Asks clipboard history apps not to keep it.
        board.setString_forType(&ns(""), &ns("org.nspasteboard.ConcealedType"));
        self.st(|s| s.extra.copied = board.changeCount());
        unsafe { self.performSelector_withObject_afterDelay(sel!(forgetCopied:), None, 45.0) };
        self.say("Password copied. It leaves the clipboard in 45 seconds");
    }

    pub(super) fn forget_copied(&self) {
        let board = NSPasteboard::generalPasteboard();
        if board.changeCount() == self.st(|s| s.extra.copied) {
            board.clearContents();
        }
    }

    fn import_passwords(&self) {
        let Some(path) = self.choose_file("Choose the CSV file with your passwords") else { return };
        let text = std::fs::read(&path).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default();
        let found = vault::from_csv(&text, core::now());
        if found.logins.is_empty() {
            self.say("No passwords found in that file");
            return;
        }
        let mut n = 0;
        if self.change_vault(|v| n = v.merge(found)) {
            let title = format!("Imported {n} passwords");
            self.dialog(&title, "Delete the CSV file now. Anyone who opens it can read every password in it.", &["OK"], None);
        }
    }

    fn choose_file(&self, text: &str) -> Option<PathBuf> {
        let panel = NSOpenPanel::openPanel(self.mtm());
        panel.setMessage(Some(&ns(text)));
        panel.setCanChooseFiles(true);
        panel.setAllowsMultipleSelection(false);
        (panel.runModal() == NSModalResponseOK).then(|| panel.URL()).flatten()?.path().map(|p| PathBuf::from(p.to_string()))
    }

    fn choose_place(&self, name: &str, text: &str) -> Option<PathBuf> {
        let panel = NSSavePanel::savePanel(self.mtm());
        panel.setNameFieldStringValue(&ns(name));
        panel.setMessage(Some(&ns(text)));
        (panel.runModal() == NSModalResponseOK).then(|| panel.URL()).flatten()?.path().map(|p| PathBuf::from(p.to_string()))
    }

    // ---- backup

    fn ask_password(&self, title: &str, text: &str) -> Option<String> {
        let field: Retained<NSSecureTextField> =
            unsafe { msg_send![NSSecureTextField::alloc(self.mtm()), initWithFrame: rect(0.0, 0.0, 280.0, 24.0)] };
        (self.dialog(title, text, &["OK", "Cancel"], Some(&field)) == 0).then(|| field.stringValue().to_string())
    }

    fn set_up_backup(&self) {
        let text = "Choose a password for the backup file. You need it to bring everything back. If you forget it, nobody can open the file, not even Peak.";
        let Some(password) = self.ask_password("Lock the backup", text) else { return };
        if password.chars().count() < 8 {
            self.dialog("Use at least 8 characters", "The file holds your saved passwords, so a short password is too easy to guess.", &["OK"], None);
            return;
        }
        if self.ask_password("Type it again", "To be sure there is no typing mistake.") != Some(password.clone()) {
            self.dialog("Those didn't match", "No backup was set up. Please try again.", &["OK"], None);
            return;
        }
        let Some(path) = self.choose_place("Peak Backup.peakbackup", "Best on a USB drive or another disk, in case this Mac breaks.") else { return };
        let key = vault::random::<16>().and_then(|salt| BackupKey::from_password(&password, salt));
        let Some(_) = key.filter(|k| keychain_set("backup", &k.to_bytes())) else {
            self.say("The Keychain didn't accept the key, so no backup was set up");
            return;
        };
        // The save dialog already asked before replacing a file.
        if path.exists() {
            let _ = std::fs::remove_file(&path);
        }
        self.change(|s| {
            s.backup_path = path.to_string_lossy().into_owned();
            s.backup_time = 0;
        });
        self.back_up(true);
    }

    fn snapshot(&self) -> Snapshot {
        self.save_all();
        let history = self.st(|s| s.history.clone());
        core::save(&self.file("history.json"), &history);
        let mut files = std::collections::BTreeMap::new();
        for name in ["settings.json", "bookmarks.json", "history.json", "workspaces.json", "session.json", "notes.json", "habits.json", "blocklist.txt", "jokes.txt"] {
            if let Ok(t) = std::fs::read_to_string(self.file(name)) {
                files.insert(name.to_string(), t);
            }
        }
        for a in self.articles() {
            files.insert(format!("reading/{}.json", a.id), core::json(&a));
        }
        self.open_vault();
        let vault = self.st(|s| s.extra.vault.clone()).unwrap_or_default();
        Snapshot { time: core::now(), files, vault }
    }

    pub(super) fn back_up(&self, asked: bool) {
        let path = self.st(|s| s.settings.backup_path.clone());
        if path.is_empty() {
            if asked {
                self.set_up_backup();
            }
            return;
        }
        let path = PathBuf::from(path);
        // A USB drive that isn't there is normal. Only mention it when you asked.
        if !asked && !path.parent().is_some_and(Path::is_dir) {
            return;
        }
        let key = keychain_get("backup").ok().flatten().and_then(|b| BackupKey::from_bytes(&b));
        let Some(key) = key else {
            self.say("The backup key is missing. Set the backup up again in Settings");
            return;
        };
        if self.file("vault.bin").exists() && !self.open_vault() {
            self.say("No backup: your saved passwords are locked");
            return;
        }
        let now = self.snapshot();
        std::thread::spawn(move || {
            let r = write_backup(&path, &key, now);
            if let Ok(mut d) = BACKED_UP.lock() {
                *d = Some(r);
            }
        });
    }

    pub(super) fn restore_backup(&self) {
        let Some(path) = self.choose_file("Choose your Peak backup file") else { return };
        let Some((file, salt)) = std::fs::read(&path).ok().and_then(|f| Backup::salt(&f).map(|s| (f, s))) else {
            self.dialog("That isn't a Peak backup", "Choose a file that ends in .peakbackup.", &["OK"], None);
            return;
        };
        let Some(password) = self.ask_password("Unlock the backup", "Type the password you chose for it.") else { return };
        let key = BackupKey::from_password(&password, salt);
        let Some((key, backup)) = key.and_then(|k| Backup::read(&file, &k).map(|b| (k, b))) else {
            self.dialog("That password doesn't open it", "Check it and try again. Nothing was changed.", &["OK"], None);
            return;
        };
        let pick = NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(self.mtm()), rect(0.0, 0.0, 280.0, 26.0), false);
        for (i, s) in backup.snapshots.iter().rev().enumerate() {
            let list: Vec<Page> = s.files.get("bookmarks.json").and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
            // Numbered, because the menu drops a line that repeats another.
            let n = (list.len(), s.vault.logins.len());
            pick.addItemWithTitle(&ns(&format!("{}. {}: {} bookmarks, {} passwords", i + 1, study::show_date(s.time), n.0, n.1)));
        }
        let text = "Bookmarks, history, notes, settings, tabs and the reading list go back to that day. Saved passwords are added to the ones you have. Websites will ask you to sign in again.";
        if backup.snapshots.is_empty() || self.dialog_with("Which day?", text, &["Restore", "Cancel"], Some(&pick)) != 0 {
            return;
        }
        let n = backup.snapshots.len() - 1 - (pick.indexOfSelectedItem().max(0) as usize).min(backup.snapshots.len() - 1);
        let Some(s) = backup.snapshots.into_iter().nth(n) else { return };
        // From here on, closing Peak must not write today's state over the old one.
        self.st(|s| s.extra.restored = true);
        let _ = std::fs::remove_dir_all(self.file("reading"));
        let _ = std::fs::create_dir_all(self.file("reading"));
        for (name, text) in s.files.iter().filter(|(n, _)| vault::allowed_file(n)) {
            let _ = write_safely(&self.file(name), text.as_bytes());
        }
        let mut settings = core::load::<Settings>(&self.file("settings.json"));
        settings.backup_path = path.to_string_lossy().into_owned();
        core::save(&self.file("settings.json"), &settings);
        keychain_set("backup", &key.to_bytes());
        let vault = s.vault;
        if !vault.logins.is_empty() || !vault.never.is_empty() {
            self.change_vault(|v| {
                v.merge(vault);
            });
        }
        self.dialog("Everything is back", "Peak will close now. Open it again to see it.", &["OK"], None);
        NSApplication::sharedApplication(self.mtm()).terminate(None);
    }

    pub(super) fn extra_setting(&self, key: &str, n: u64) {
        match key {
            "backup" => self.set_up_backup(),
            "backupnow" => self.back_up(true),
            "restore" => self.restore_backup(),
            "pwcopy" => self.copy_password(n),
            "pwimport" => self.import_passwords(),
            "pwdel" => {
                let who = self.st(|s| s.extra.vault.as_ref()?.logins.iter().find(|l| l.id == n).map(|l| l.host.clone()));
                if let Some(host) = who {
                    let title = format!("Delete the password for {host}?");
                    if self.dialog(&title, "This can't be undone, except from a backup.", &["Delete", "Cancel"], None) == 0 {
                        self.change_vault(|v| v.logins.retain(|l| l.id != n));
                    }
                }
            }
            "notedel" => {
                self.st(|s| s.extra.notes.retain(|o| o.id != n));
                self.save_notes();
            }
            "notesexport" => {
                let text = self.st(|s| study::notes_markdown(&s.extra.notes));
                if let Some(path) = self.choose_place("Peak Notes.md", "Saves your highlights and notes as text.") {
                    let ok = std::fs::write(&path, text).is_ok();
                    self.say(if ok { "Notes exported" } else { "The file couldn't be saved" });
                }
            }
            "readdel" => {
                let _ = std::fs::remove_file(self.file("reading").join(format!("{n}.json")));
            }
            _ => {}
        }
    }
}
