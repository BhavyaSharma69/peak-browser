//! Peak on Windows: the window, tabs, menus and keys, with WebView2 for pages.
//! What it looks like comes from look.rs, and what it knows from core.rs, which
//! the Mac version uses too.
//!
//! One rule for the code: state is only touched inside `self.st(|s| …)`, and
//! nothing that can call back into Peak may run in there.

mod act;
mod draw;
#[cfg(feature = "drive")]
mod drive;
mod page;
mod view;

use crate::core::{self, Page, Refuse, Session, Settings, TabInfo};
use crate::desk::{self, Desk, Stage};
use crate::habits::{self, Habits};
use crate::look::{self, Scene, Spot};
use crate::study::Note;
use crate::theme::{Motion, Theme};
use draw::{Icons, Painter};
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeSet;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;
use webview2_com::Microsoft::Web::WebView2::Win32::*;
use windows::core::{w, Interface, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::DwmExtendFrameIntoClientArea;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::SystemInformation::{GetLocalTime, GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};
use windows::Win32::UI::Controls::{EM_SETSEL, MARGINS, WM_MOUSELEAVE};
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;

const WM_LATER: u32 = WM_APP + 1;
const WM_DONE: u32 = WM_APP + 2;
const TICK: usize = 1;
const FRAME: usize = 2;
const COVER: usize = 3;
const HIDE_STACK: usize = 4;

thread_local! {
    static APP: Cell<Option<&'static App>> = const { Cell::new(None) };
}
static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// What other threads have found out.
static DONE: Mutex<Vec<Done>> = Mutex::new(Vec::new());

enum Done {
    Title(u64, String),
    Sponsors(u64, String, Vec<(f64, f64)>),
    Lists,
    /// A block list that was read, and its size.
    Refuse(u8, bool, Refuse),
    #[cfg(feature = "drive")]
    Drive(String),
}

fn done(d: Done) {
    if let Ok(mut l) = DONE.lock() {
        l.push(d);
    }
    let window = HWND(WINDOW.load(Ordering::Relaxed) as *mut _);
    unsafe {
        let _ = PostMessageW(Some(window), WM_DONE, WPARAM(0), LPARAM(0));
    }
}

/// The curl that comes with Windows, without a window of its own.
fn curl(args: &[&str]) -> Option<Vec<u8>> {
    let root = std::env::var("SystemRoot").unwrap_or("C:\\Windows".into());
    let out = std::process::Command::new(format!("{root}\\System32\\curl.exe"))
        .args(["-fsSL", "--proto", "=https", "--max-time", "40"])
        .args(args)
        .creation_flags(0x0800_0000)
        .output()
        .ok()?;
    out.status.success().then_some(out.stdout)
}

struct Web {
    control: ICoreWebView2Controller,
    view: ICoreWebView2,
    /// The page scripts, to take them out again when settings change.
    script: RefCell<Vec<String>>,
}

#[derive(Default)]
struct Tab {
    id: u64,
    web: Option<Rc<Web>>,
    /// The web page is being made, which takes a moment.
    making: bool,
    url: String,
    title: String,
    private: bool,
    parent: Option<u64>,
    opener: Option<u64>,
    error: bool,
    dirty: bool,
    keep_awake: bool,
    pinned: bool,
    muted: bool,
    full_video: bool,
    queued: bool,
    watched: Option<u64>,
    loading: bool,
    /// The website on display. Empty until the first page is there.
    on: String,
    again: bool,
    cover: Option<f64>,
    ready: bool,
    used: Option<Instant>,
    speed: f64,
    /// Plays something: what its page says, and what WebView2 says.
    heard: bool,
    sounds: bool,
    playing: bool,
    cleaned: String,
    /// The list it was opened from, for swiping on to the next item.
    trail: Option<core::Trail>,
}

impl Tab {
    fn stack(&self) -> u64 {
        self.parent.unwrap_or(self.id)
    }
    fn audible(&self) -> bool {
        self.heard || self.sounds
    }
}

#[derive(Default, Clone, PartialEq)]
struct Last {
    width: f64,
    front: Option<(u64, f64)>,
    tabs: Vec<u64>,
    hover: Option<Spot>,
    stairs: Option<u64>,
    toast: bool,
}

#[derive(Default)]
struct State {
    settings: Settings,
    bookmarks: Vec<Page>,
    history: Vec<Page>,
    history_changed: bool,
    habits: Habits,
    desk: Desk,
    session_saved: u64,
    notes: Vec<Note>,
    tabs: Vec<Tab>,
    active: u64,
    next_id: u64,
    closed: Vec<String>,
    ready: bool,
    message: String,
    message_ticks: u32,
    ticks: u64,
    memory: u64,
    battery: Option<(u32, bool)>,
    saving: bool,
    relieved: u64,
    hover: Option<Spot>,
    pressed: Option<Spot>,
    dragging: Option<u64>,
    open_stack: Option<u64>,
    stack_keep: bool,
    /// The window button under the pointer: 0 minimise, 1 maximise, 2 close.
    caption: Option<usize>,
    tracking: bool,
    answer: Option<String>,
    /// Letters in the address field, or None while Peak itself changes it.
    typed_len: Option<usize>,
    sounding: bool,
    ended: Option<(u64, u64)>,
    /// A middle click or the right-click menu was used just now.
    behind: Option<Instant>,
    full: bool,
    before_full: RECT,
    last: Last,
    slide: f64,
    shown: Option<Theme>,
    before: Theme,
    covered: Option<u64>,
    /// The last click on an item of a list.
    clicked: Option<core::Clicked>,
    /// When a swipe last led somewhere.
    swiped: Option<Instant>,
    cover_part: f64,
}

impl State {
    fn tab(&mut self, id: u64) -> Option<&mut Tab> {
        self.tabs.iter_mut().find(|t| t.id == id)
    }
    fn now(&mut self) -> Option<&mut Tab> {
        let id = self.active;
        self.tab(id)
    }
    fn front(&self) -> u64 {
        self.tabs.iter().find(|t| t.id == self.active).map_or(0, Tab::stack)
    }
    fn arrange(&mut self) {
        let all: Vec<u64> = self.tabs.iter().map(|t| t.id).collect();
        for t in &mut self.tabs {
            t.parent = t.parent.filter(|p| all.contains(p));
        }
        let now: Vec<_> = self.tabs.iter().map(|t| (t.id, t.parent, t.pinned)).collect();
        let order = core::stack_order(&now);
        self.tabs.sort_by_key(|t| order.iter().position(|id| *id == t.id).unwrap_or(usize::MAX));
    }
    fn move_front(&mut self, id: u64, to: usize) {
        let mut first: Vec<u64> = self.tabs.iter().filter(|t| t.parent.is_none()).map(|t| t.id).collect();
        let Some(from) = first.iter().position(|x| *x == id).filter(|f| *f != to && to < first.len()) else { return };
        let moved = first.remove(from);
        first.insert(to, moved);
        self.tabs.sort_by_key(|t| first.iter().position(|x| *x == t.stack()).unwrap_or(usize::MAX));
        self.arrange();
    }
}

struct App {
    dir: PathBuf,
    st: RefCell<State>,
    window: HWND,
    edit: HWND,
    /// The steps of a stack, and short messages. Both are see-through windows.
    stairs: HWND,
    toast: HWND,
    /// The loading screen, over the page.
    cover: HWND,
    painter: Painter,
    icons: RefCell<Icons>,
    font: Cell<HFONT>,
    pill: Cell<HBRUSH>,
    ink: Cell<u32>,
    env: OnceCell<ICoreWebView2Environment>,
    refuse: RefCell<Refuse>,
    motion: Motion,
    jobs: RefCell<Vec<Box<dyn FnOnce(&'static App)>>>,
    queued: Cell<bool>,
    stairs_scene: RefCell<Option<Scene>>,
    top_scene: RefCell<Option<Scene>>,
    /// Running downloads: their number in the list, and the tab they came from.
    downs: RefCell<Vec<(u64, u64, ICoreWebView2DownloadOperation)>>,
    /// Pages of closed tabs that still have a download to finish. Without them it can't be followed.
    lasting: RefCell<Vec<(u64, Rc<Web>)>>,
}

// ---------------------------------------------------------------- small things

fn clock() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

/// How much memory is free, on the scale of `habits::patience`. Windows keeps
/// three quarters in use even on a good day.
fn free_memory() -> u32 {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    if unsafe { GlobalMemoryStatusEx(&mut m) }.is_err() {
        return 100;
    }
    match m.dwMemoryLoad {
        0..=77 => 100,
        78..=83 => 35,
        84..=89 => 20,
        _ => 10,
    }
}

fn hour() -> u32 {
    unsafe { GetLocalTime() }.wHour.into()
}

/// A time as the clock here shows it then, with summer time taken into account.
fn local_at(at: i64) -> i64 {
    use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime};
    const SINCE_1601: i64 = 11_644_473_600;
    let n = ((at + SINCE_1601).max(0) * 10_000_000) as u64;
    let (mut utc, mut here, mut out) = (SYSTEMTIME::default(), SYSTEMTIME::default(), FILETIME::default());
    let ok = unsafe {
        FileTimeToSystemTime(&FILETIME { dwLowDateTime: n as u32, dwHighDateTime: (n >> 32) as u32 }, &mut utc)
            .and_then(|_| SystemTimeToTzSpecificLocalTime(None, &utc, &mut here))
            .and_then(|_| SystemTimeToFileTime(&here, &mut out))
    };
    if ok.is_err() {
        return at;
    }
    ((u64::from(out.dwHighDateTime) << 32 | u64::from(out.dwLowDateTime)) / 10_000_000) as i64 - SINCE_1601
}

/// Seconds since anyone touched the keyboard or mouse.
fn idle() -> u32 {
    let mut i = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    let ok = unsafe { GetLastInputInfo(&mut i) }.as_bool();
    if ok { unsafe { windows::Win32::System::SystemInformation::GetTickCount() }.wrapping_sub(i.dwTime) / 1000 } else { 0 }
}

/// Seconds since 1970 as if this time zone were the only one.
fn local_time() -> u64 {
    let t = unsafe { GetLocalTime() };
    let now = core::now();
    let here = i64::from(t.wHour) * 3600 + i64::from(t.wMinute) * 60 + i64::from(t.wSecond);
    // The time zone is the difference of the two clocks, from -12 h to +14 h.
    let mut diff = here - (now % 86_400) as i64;
    if diff > 50_400 {
        diff -= 86_400;
    } else if diff < -43_200 {
        diff += 86_400;
    }
    (now as i64 + diff).max(0) as u64
}

fn youtube(url: &str) -> bool {
    core::site(&core::lasting(url)).is_some_and(|h| h == "youtube.com" || h.ends_with(".youtube.com"))
}

fn held(key: VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(key.0.into()) < 0 }
}

fn window_text(h: HWND) -> String {
    unsafe {
        let mut buf = vec![0u16; GetWindowTextLengthW(h) as usize + 1];
        let n = GetWindowTextW(h, &mut buf) as usize;
        String::from_utf16_lossy(&buf[..n])
    }
}

fn close_web(web: Option<Rc<Web>>) {
    if let Some(w) = web {
        unsafe {
            let _ = w.control.Close();
        }
    }
}

fn private_memory(pid: u32) -> u64 {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return 0 };
        let mut m = PROCESS_MEMORY_COUNTERS_EX { cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32, ..Default::default() };
        let ok = K32GetProcessMemoryInfo(p, (&raw mut m).cast::<PROCESS_MEMORY_COUNTERS>(), m.cb).as_bool();
        let _ = CloseHandle(p);
        if ok { m.PrivateUsage as u64 } else { 0 }
    }
}

// ---------------------------------------------------------------- start

pub fn run() {
    clock(); // counts from here
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let asked: Vec<String> = std::env::args().skip(1).filter(|a| core::is_web(a)).collect();
    let elsewhere = std::env::var_os("PEAK_DIR").map(PathBuf::from);
    // A second start opens its address in the window that is already there.
    if elsewhere.is_none() {
        if let Ok(old) = unsafe { FindWindowW(w!("PeakWindow"), None) } {
            let urls = asked.join("\n").into_bytes();
            let data = COPYDATASTRUCT { dwData: 1, cbData: urls.len() as u32, lpData: urls.as_ptr() as *mut _ };
            unsafe {
                if IsIconic(old).as_bool() {
                    let _ = ShowWindow(old, SW_RESTORE);
                }
                let _ = SetForegroundWindow(old);
                SendMessageW(old, WM_COPYDATA, None, Some(LPARAM(&raw const data as isize)));
            }
            return;
        }
    }
    let dir = elsewhere.unwrap_or_else(|| PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Peak"));
    let _ = std::fs::create_dir_all(dir.join("icons"));
    let _ = std::fs::create_dir_all(dir.join("reading"));
    let log = dir.join("crash.txt");
    std::panic::set_hook(Box::new(move |info| {
        let _ = std::fs::write(&log, format!("Peak {} on Windows\n{info}\n", env!("CARGO_PKG_VERSION")));
    }));
    let app = match App::new(dir) {
        Ok(app) => app,
        Err(e) => {
            let text = windows::core::HSTRING::from(format!("Peak couldn't open its window.\n\n{e}"));
            unsafe { MessageBoxW(None, &text, w!("Peak"), MB_ICONERROR) };
            return;
        }
    };
    app.start(asked);
    let mut m = MSG::default();
    unsafe {
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            // Keys for Peak's own windows. Pages report theirs themselves.
            let ours = m.hwnd == app.window || m.hwnd == app.edit;
            if ours && (m.message == WM_KEYDOWN || m.message == WM_SYSKEYDOWN) && app.key(m.wParam.0 as u32) {
                continue;
            }
            let _ = TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

extern "system" fn main_window(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match APP.with(Cell::get) {
        Some(app) => app.message(h, m, w, l),
        None => unsafe { DefWindowProcW(h, m, w, l) },
    }
}

extern "system" fn small_window(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match APP.with(Cell::get) {
        Some(app) => app.small_message(h, m, w, l),
        None => unsafe { DefWindowProcW(h, m, w, l) },
    }
}

extern "system" fn edit_window(h: HWND, m: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    unsafe {
        let Some(app) = APP.with(Cell::get) else { return DefSubclassProc(h, m, w, l) };
        match m {
            // Return, Esc and Ctrl+A would beep.
            WM_CHAR if [13, 27, 1].contains(&w.0) => LRESULT(0),
            WM_SETFOCUS | WM_KILLFOCUS => {
                let r = DefSubclassProc(h, m, w, l);
                app.edit_focused(m == WM_SETFOCUS);
                r
            }
            // The first click selects the whole address.
            WM_LBUTTONDOWN if GetFocus() != h => {
                let _ = SetFocus(Some(h));
                LRESULT(0)
            }
            _ => DefSubclassProc(h, m, w, l),
        }
    }
}

impl App {
    fn new(dir: PathBuf) -> windows::core::Result<&'static App> {
        unsafe {
            let module = GetModuleHandleW(None)?;
            let icon = LoadIconW(Some(module.into()), PCWSTR(1 as *const u16)).unwrap_or_default();
            let class = |name: PCWSTR, f: WNDPROC| -> windows::core::Result<()> {
                RegisterClassExW(&WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as u32,
                    style: CS_DBLCLKS,
                    lpfnWndProc: f,
                    hInstance: module.into(),
                    hIcon: icon,
                    hCursor: LoadCursorW(None, IDC_ARROW)?,
                    lpszClassName: name,
                    ..Default::default()
                });
                Ok(())
            };
            class(w!("PeakWindow"), Some(main_window))?;
            class(w!("PeakSmall"), Some(small_window))?;
            let scale = f64::from(GetDpiForSystem()) / 96.0;
            let px = |v: f64| (v * scale) as i32;
            let window = CreateWindowExW(
                WINDOW_EX_STYLE(0), w!("PeakWindow"), w!("Peak"), WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
                CW_USEDEFAULT, CW_USEDEFAULT, px(1200.0), px(780.0), None, None, Some(module.into()), None,
            )?;
            let child = |name: PCWSTR, style: WINDOW_STYLE| {
                CreateWindowExW(WINDOW_EX_STYLE(0), name, w!(""), WS_CHILD | style, 0, 0, 10, 10, Some(window), None, Some(module.into()), None)
            };
            let edit = child(w!("EDIT"), WS_VISIBLE | WINDOW_STYLE(ES_AUTOHSCROLL as u32))?;
            let _ = SetWindowSubclass(edit, Some(edit_window), 1, 0);
            let cover = child(w!("PeakSmall"), WS_CLIPSIBLINGS)?;
            let popup = |more: WINDOW_EX_STYLE| {
                let style = WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | more;
                CreateWindowExW(style, w!("PeakSmall"), w!(""), WS_POPUP, 0, 0, 1, 1, Some(window), None, Some(module.into()), None)
            };
            let app: &'static App = Box::leak(Box::new(App {
                st: RefCell::new(State { next_id: 1, ..Default::default() }),
                window,
                edit,
                stairs: popup(WINDOW_EX_STYLE(0))?,
                toast: popup(WS_EX_TRANSPARENT)?,
                cover,
                painter: Painter::new()?,
                icons: RefCell::default(),
                font: Cell::default(),
                pill: Cell::default(),
                ink: Cell::new(0),
                env: OnceCell::new(),
                refuse: RefCell::new(Refuse::new(&[], true)),
                motion: Motion::default(),
                jobs: RefCell::default(),
                queued: Cell::new(false),
                stairs_scene: RefCell::default(),
                top_scene: RefCell::default(),
                downs: RefCell::default(),
                lasting: RefCell::default(),
                dir,
            }));
            APP.with(|a| a.set(Some(app)));
            WINDOW.store(window.0 as isize, Ordering::Relaxed);
            let _ = DwmExtendFrameIntoClientArea(window, &MARGINS { cyTopHeight: 1, ..Default::default() });
            let _ = SetWindowPos(window, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER);
            Ok(app)
        }
    }

    fn st<R>(&self, f: impl FnOnce(&mut State) -> R) -> R {
        f(&mut self.st.borrow_mut())
    }
    fn file(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }
    fn change<R>(&self, f: impl FnOnce(&mut Settings) -> R) -> R {
        let (r, copy) = self.st(|s| (f(&mut s.settings), s.settings.clone()));
        core::save(&self.file("settings.json"), &copy);
        self.refresh_soon();
        r
    }
    /// Runs something after the current event, when WebView2 isn't in the middle of a call.
    fn later(&self, f: impl FnOnce(&'static App) + 'static) {
        self.jobs.borrow_mut().push(Box::new(f));
        unsafe {
            let _ = PostMessageW(Some(self.window), WM_LATER, WPARAM(0), LPARAM(0));
        }
    }
    fn refresh_soon(&self) {
        if !self.queued.replace(true) {
            self.later(|app| {
                app.queued.set(false);
                app.refresh();
            });
        }
    }
    fn say(&self, text: &str) {
        self.st(|s| {
            s.message = core::words(text);
            s.message_ticks = 5;
        });
        self.refresh_soon();
    }

    fn start(&'static self, asked: Vec<String>) {
        // WebView2 takes longest, so it goes first and starts while the rest is read.
        self.make_environment();
        let settings: Settings = core::load(&self.file("settings.json"));
        let bookmarks = core::load(&self.file("bookmarks.json"));
        let history = core::load(&self.file("history.json"));
        let notes = core::load(&self.file("notes.json"));
        let habits = core::load(&self.file("habits.json"));
        let session: Session = core::load(&self.file("session.json"));
        let new = settings.name.is_none();
        self.st(|s| {
            (s.settings, s.bookmarks, s.history, s.notes) = (settings, bookmarks, history, notes);
            s.habits = habits;
            s.desk = Desk::load(&self.dir, local_time());
            s.habits.begin(&s.history, local_time() as i64 - core::now() as i64);
        });
        self.use_lists();
        self.add_pages(&session.tabs);
        let first = self.st(|s| {
            s.ready = true;
            s.tabs.get(session.active).or(s.tabs.first()).map(|t| t.id)
        });
        if new {
            self.open_tab(core::WELCOME, false);
        } else if let Some(id) = first {
            self.select(id);
        } else if asked.is_empty() {
            self.open_tab(core::START, false);
        }
        if !new && !self.st(|s| s.settings.toured) {
            self.act("Take the tour");
        }
        for url in asked {
            self.open_tab(&url, false);
        }
        unsafe {
            let _ = ShowWindow(self.window, SW_SHOWDEFAULT);
            SetTimer(Some(self.window), TICK, 1000, None);
        }
        self.layout();
        #[cfg(feature = "drive")]
        drive::start(self);
    }

    // ---------------------------------------------------------------- tabs

    fn push_tab(&self, url: &str, private: bool) -> u64 {
        self.st(|s| {
            let id = s.next_id;
            s.next_id += 1;
            let trail = core::trail_for_new(&s.clicked, url);
            s.tabs.push(Tab { id, trail, url: url.into(), private, speed: 1.0, used: Some(Instant::now()), ..Default::default() });
            id
        })
    }

    fn add_pages(&self, pages: &[Page]) {
        let mut first = None;
        for p in pages {
            let id = self.push_tab(&p.url, false);
            let parent = first.filter(|_| p.nested);
            if parent.is_none() {
                first = Some(id);
            }
            self.st(|s| {
                if let Some(t) = s.tab(id) {
                    (t.title, t.pinned, t.parent, t.used) = (p.title.clone(), p.pinned && parent.is_none(), parent, None);
                }
            });
        }
        self.st(State::arrange);
    }

    fn open_tab(&'static self, url: &str, private: bool) {
        // One tab is enough for each of Peak's own pages.
        let own = url.starts_with("peak://") && url != core::START && !private;
        let have = self.st(|s| s.tabs.iter().find(|t| own && t.url == url).map(|t| t.id));
        let id = have.unwrap_or_else(|| self.push_tab(url, private));
        self.st(State::arrange);
        self.select(id);
        if url == core::START {
            self.focus_edit();
        }
    }

    /// Opens a link in the stack of the tab it was clicked in.
    fn open_under(&'static self, from: u64, url: &str, behind: bool) {
        let Some(private) = self.st(|s| s.tab(from).map(|t| t.private)) else { return };
        let (queue, light) = self.st(|s| (s.settings.queue && behind, s.settings.light_video));
        let player = core::light_video(url).filter(|_| light);
        let url = player.as_deref().unwrap_or(url);
        let id = self.push_tab(url, private);
        self.st(|s| {
            let top = s.tab(from).map(|t| t.stack()).filter(|_| s.settings.stack);
            if let Some(t) = s.tab(id) {
                t.parent = top;
                t.opener = (!behind).then_some(from);
            }
            s.arrange();
        });
        if !behind {
            self.select(id);
            return;
        }
        if queue && core::is_video(url) {
            let waiting = self.st(|s| {
                if let Some(t) = s.tab(id) {
                    (t.queued, t.title) = (true, "YouTube video".into());
                }
                s.tabs.iter().filter(|t| t.queued).count()
            });
            self.say(&if waiting == 1 { "Up next".to_string() } else { format!("Added to the queue, number {waiting}") });
            // Only the title, a few hundred bytes, so you can tell the videos apart.
            let ask = format!("https://www.youtube.com/oembed?format=json&url={}", core::lasting(url));
            std::thread::spawn(move || {
                let got = curl(&["--max-filesize", "100000", "--url", &ask]);
                if let Some(t) = got.and_then(|b| core::video_title(&String::from_utf8_lossy(&b))) {
                    done(Done::Title(id, t));
                }
            });
            return;
        }
        // Past the limit, tabs behind wait and load when first opened.
        if self.st(|s| s.tabs.iter().filter(|t| t.web.is_some()).count() < s.settings.live_limit) {
            self.wake(id);
        }
        self.say(if self.st(|s| s.settings.stack) { "Opened below this tab" } else { "Opened in a new tab" });
    }

    fn select(&'static self, id: u64) {
        let old = self.st(|s| {
            let old = s.active;
            for t in s.tabs.iter_mut().filter(|t| t.id == old || t.id == id) {
                t.used = Some(Instant::now());
            }
            s.tab(id)?.queued = false;
            s.active = id;
            s.answer = None;
            if let Some((url, false)) = s.tab(id).filter(|t| !t.title.is_empty()).map(|t| (t.url.clone(), t.private)) {
                s.habits.arrive(&url, local_time());
            }
            Some(old)
        });
        let Some(old) = old else { return };
        if let Some(w) = self.web(old).filter(|_| old != id) {
            unsafe {
                let _ = w.control.SetIsVisible(false);
            }
        }
        self.wake(id);
        self.place_page();
        self.focus_page();
        self.refresh_soon();
        self.later(|app| {
            app.sleep_idle(false);
        });
    }

    fn close(&'static self, id: u64) {
        let taken = self.st(|s| {
            let i = s.tabs.iter().position(|t| t.id == id)?;
            if s.tabs.len() == 1 && s.tabs[0].url == core::START {
                return Some((None, 0, true));
            }
            let t = s.tabs.remove(i);
            // Closing the first tab of a stack keeps the rest: the next one takes its place.
            let heir = s.tabs.iter().find(|k| k.parent == Some(id)).map(|k| k.id);
            if let Some(heir) = heir {
                for k in &mut s.tabs {
                    if k.id == heir {
                        (k.parent, k.pinned) = (None, t.pinned);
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
            let next = if s.active != id {
                s.active
            } else {
                let opener = t.opener.filter(|o| s.tabs.iter().any(|t| t.id == *o));
                opener.or(heir).or(t.parent).or(s.tabs.get(i).or(s.tabs.last()).map(|t| t.id)).unwrap_or(0)
            };
            s.arrange();
            if s.open_stack == Some(id) {
                s.open_stack = heir;
            }
            Some((t.web, next, false))
        });
        let Some((web, next, quit)) = taken else { return };
        if quit {
            unsafe {
                let _ = PostMessageW(Some(self.window), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            return;
        }
        match web {
            Some(w) if self.downs.borrow().iter().any(|d| d.1 == id) => {
                let _ = unsafe { w.control.SetIsVisible(false) };
                self.lasting.borrow_mut().push((id, w));
            }
            web => close_web(web),
        }
        self.sound_changed(false);
        if next == 0 {
            self.open_tab(core::START, false);
        } else if next != self.st(|s| s.active) {
            self.select(next);
        }
        self.refresh_soon();
    }

    /// The × on a tab. On a YouTube stack it takes one video off the stack.
    fn close_one(&'static self, id: u64) {
        let one = self.st(|s| {
            let first = s.tabs.iter().find(|t| t.id == id && t.parent.is_none() && youtube(&t.url))?;
            let kids = s.tabs.iter().filter(|t| t.parent == Some(id));
            let all: Vec<_> = std::iter::once(first).chain(kids).map(|t| (t.id, t.watched)).collect();
            core::first_to_close(&all)
        });
        self.close(one.unwrap_or(id));
    }

    /// Ctrl and the ×: the tab and everything stacked under it.
    fn close_stack(&'static self, id: u64) {
        let (all, away) = self.st(|s| {
            let all: Vec<u64> = s.tabs.iter().filter(|t| t.stack() == id || t.id == id).map(|t| t.id).collect();
            // Go to a tab outside first, so that none inside wakes up on the way.
            let away = all.contains(&s.active).then(|| {
                let at = s.tabs.iter().position(|t| t.id == id).unwrap_or(0);
                let out = |t: &&Tab| !all.contains(&t.id) && t.parent.is_none() && !t.queued;
                s.tabs[at..].iter().find(out).or(s.tabs[..at].iter().rev().find(out)).map(|t| t.id)
            });
            (all, away)
        });
        match away {
            Some(Some(other)) => self.select(other),
            Some(None) if all.len() > 1 => self.open_tab(core::START, false),
            _ => {}
        }
        for id in all.iter().rev() {
            self.close(*id);
        }
        if all.len() > 1 {
            self.say(&format!("Closed {} tabs. ⇧⌘T brings them back one by one", all.len()));
        }
    }

    fn step(&'static self, by: isize) {
        let id = self.st(|s| {
            let i = s.tabs.iter().position(|t| t.id == s.active)? as isize;
            s.tabs.get((i + by).rem_euclid(s.tabs.len() as isize) as usize).map(|t| t.id)
        });
        if let Some(id) = id {
            self.select(id);
        }
    }

    fn save_all(&self) {
        if !self.st(|s| s.ready) {
            return;
        }
        let (session, history, mut last) = self.st(|s| {
            let keep: Vec<&Tab> = s.tabs.iter().filter(|t| !t.private && t.url != core::WELCOME && t.url != core::TOUR).collect();
            let page = |t: &&Tab| Page { pinned: t.pinned, nested: keep.iter().any(|f| Some(f.id) == t.parent), ..Page::new(&t.url, &t.title) };
            let session = Session { active: keep.iter().position(|t| t.id == s.active).unwrap_or(0), tabs: keep.iter().map(page).collect() };
            (session, std::mem::take(&mut s.history_changed).then(|| (s.history.clone(), s.habits.clone())), s.session_saved)
        });
        core::save_if_new(&self.file("session.json"), &session, &mut last);
        self.st(|s| s.session_saved = last);
        if let Some((h, habits)) = history {
            core::save(&self.file("history.json"), &h);
            core::save(&self.file("habits.json"), &habits);
        }
        self.st(|s| s.desk.save());
    }

    // ---------------------------------------------------------------- sleeping

    fn sleep_tab(&self, id: u64) {
        let web = self.st(|s| {
            let t = s.tab(id)?;
            (t.loading, t.heard, t.sounds, t.playing, t.dirty, t.making) = (false, false, false, false, false, false);
            t.web.take()
        });
        close_web(web);
        self.sound_changed(false);
        self.refresh_soon();
    }

    /// Puts tabs to sleep that have been idle long enough. `now` is for when the
    /// PC is short of memory.
    fn sleep_idle(&self, now: bool) -> usize {
        let ids = self.st(|s| {
            let info = |t: &Tab| TabInfo {
                id: t.id,
                idle: t.used.map_or(u64::MAX / 2, |t| t.elapsed().as_secs()),
                awake: t.web.is_some(),
                active: t.id == s.active,
                protected: t.audible() && !t.muted || t.dirty || t.keep_awake || t.making || self.downs.borrow().iter().any(|d| d.1 == t.id),
            };
            let list: Vec<TabInfo> = s.tabs.iter().map(info).collect();
            let (mut secs, mut live) = (s.settings.sleep_secs, s.settings.live_limit);
            if now {
                return core::to_sleep(&list, 10, usize::MAX);
            }
            if s.saving {
                (secs, live) = (if secs == 0 { 60 } else { secs.min(60) }, live.min(2));
            }
            let (secs, live) = if s.settings.eager { habits::patience(free_memory(), secs, live) } else { (secs, live) };
            core::to_sleep(&list, secs, live)
        });
        for id in &ids {
            self.sleep_tab(*id);
        }
        ids.len()
    }

    fn web(&self, id: u64) -> Option<Rc<Web>> {
        self.st(|s| s.tab(id).and_then(|t| t.web.clone()))
    }
    fn active_web(&self) -> Option<Rc<Web>> {
        let id = self.st(|s| s.active);
        self.web(id)
    }

    // ---------------------------------------------------------------- messages of Windows

    fn message(&'static self, h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        let scale = self.scale();
        let (lx, ly) = (i32::from((l.0 & 0xffff) as i16), i32::from((l.0 >> 16 & 0xffff) as i16));
        let at = || (f64::from(lx) / scale, f64::from(ly) / scale);
        // For messages that count from the corner of the screen.
        let inside = || unsafe {
            let mut p = POINT { x: lx, y: ly };
            let _ = ScreenToClient(h, &mut p);
            (f64::from(p.x) / scale, f64::from(p.y) / scale)
        };
        unsafe {
            match m {
                WM_LATER => {
                    let jobs = std::mem::take(&mut *self.jobs.borrow_mut());
                    for j in jobs {
                        j(self);
                    }
                }
                WM_DONE => self.news(),
                WM_NCCALCSIZE if w.0 != 0 && !self.st.try_borrow().is_ok_and(|s| s.full) => {
                    // No title bar: the tabs go there. The other edges stay as they are.
                    let p = &mut *(l.0 as *mut NCCALCSIZE_PARAMS);
                    let top = p.rgrc[0].top;
                    let r = DefWindowProcW(h, m, w, l);
                    p.rgrc[0].top = top;
                    if IsZoomed(h).as_bool() {
                        let dpi = GetDpiForWindow(h);
                        p.rgrc[0].top += GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi);
                    }
                    return r;
                }
                WM_NCHITTEST => {
                    let r = DefWindowProcW(h, m, w, l);
                    if r.0 as u32 != HTCLIENT || self.st(|s| s.full) {
                        return r;
                    }
                    let (x, y) = inside();
                    let hit = match self.caption_at(x, y) {
                        _ if y < 5.0 && !IsZoomed(h).as_bool() => HTTOP,
                        // Windows shows its layouts when it is told that this is the button.
                        Some(0) => HTMINBUTTON,
                        Some(1) => HTMAXBUTTON,
                        Some(_) => HTCLOSE,
                        None if y < look::TABS_H && self.spot(x, y) == Spot::Empty => HTCAPTION,
                        None => HTCLIENT,
                    };
                    return LRESULT(hit as isize);
                }
                WM_NCMOUSEMOVE => {
                    let (x, y) = inside();
                    let on = self.caption_at(x, y);
                    if self.st(|s| std::mem::replace(&mut s.caption, on)) != on {
                        self.refresh_soon();
                    }
                    self.hover(false, None);
                    self.watch_leaving(h, TME_LEAVE | TME_NONCLIENT);
                    return DefWindowProcW(h, m, w, l);
                }
                WM_NCMOUSELEAVE => {
                    self.st(|s| s.caption = None);
                    self.refresh_soon();
                }
                WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if [HTMINBUTTON, HTMAXBUTTON, HTCLOSE].contains(&(w.0 as u32)) => {}
                WM_NCLBUTTONUP => match w.0 as u32 {
                    HTMINBUTTON => {
                        let _ = ShowWindow(h, SW_MINIMIZE);
                    }
                    HTMAXBUTTON => {
                        let _ = ShowWindow(h, if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE });
                    }
                    HTCLOSE => {
                        let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
                    }
                    _ => return DefWindowProcW(h, m, w, l),
                },
                WM_MOUSEMOVE => {
                    let (x, y) = at();
                    self.mouse_moved(x, y);
                    if !self.st(|s| std::mem::replace(&mut s.tracking, true)) {
                        self.watch_leaving(h, TME_LEAVE);
                    }
                }
                WM_MOUSELEAVE => {
                    self.st(|s| s.tracking = false);
                    self.hover(false, None);
                }
                WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                    let (x, y) = at();
                    self.pressed(self.spot(x, y), m == WM_LBUTTONDBLCLK);
                }
                WM_LBUTTONUP => {
                    let (x, y) = at();
                    self.released(self.spot(x, y));
                }
                WM_MBUTTONUP => {
                    let (x, y) = at();
                    if let Spot::Tab(id) | Spot::CloseTab(id) = self.spot(x, y) {
                        self.close(id);
                    }
                }
                WM_RBUTTONUP => {
                    let (x, y) = at();
                    self.tab_menu(self.spot(x, y));
                }
                WM_PAINT => self.paint(h),
                WM_ERASEBKGND => return LRESULT(1),
                WM_CTLCOLOREDIT => return self.edit_colors(HDC(w.0 as *mut _)),
                WM_COMMAND if (w.0 >> 16) as u32 == EN_CHANGE && l.0 == self.edit.0 as isize => self.typed(),
                WM_SIZE => {
                    self.place_page();
                    self.refresh(); // at once, so that nothing lags behind the edge
                }
                WM_MOVE | WM_ACTIVATE => {
                    if let Some(c) = self.active_web() {
                        let _ = c.control.NotifyParentWindowPositionChanged();
                    }
                    self.refresh_soon();
                    return DefWindowProcW(h, m, w, l);
                }
                WM_SETFOCUS => self.focus_page(),
                WM_DPICHANGED => {
                    let r = &*(l.0 as *const RECT);
                    let _ = SetWindowPos(h, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
                    self.make_font();
                    self.layout();
                }
                WM_GETMINMAXINFO => {
                    let i = &mut *(l.0 as *mut MINMAXINFO);
                    i.ptMinTrackSize = POINT { x: (520.0 * scale) as i32, y: (360.0 * scale) as i32 };
                }
                WM_SETTINGCHANGE => self.refresh_soon(),
                WM_TIMER => match w.0 {
                    TICK => self.tick(),
                    FRAME => self.refresh(),
                    COVER => self.cover_tick(),
                    _ => {
                        let _ = KillTimer(Some(h), HIDE_STACK);
                        if self.st(|s| !s.stack_keep && s.open_stack.take().is_some()) {
                            self.refresh_soon();
                        }
                    }
                },
                WM_COPYDATA => {
                    let d = &*(l.0 as *const COPYDATASTRUCT);
                    if d.dwData == 1 && !d.lpData.is_null() && d.cbData < 100_000 {
                        let bytes = std::slice::from_raw_parts(d.lpData.cast::<u8>(), d.cbData as usize);
                        for url in String::from_utf8_lossy(bytes).lines().filter(|u| core::is_web(u)).map(str::to_string) {
                            self.later(move |a| a.open_tab(&url, false));
                        }
                    }
                    return LRESULT(1);
                }
                WM_CLOSE | WM_ENDSESSION => {
                    let on = self.downs.borrow().len();
                    if m == WM_CLOSE && on > 0 && !self.ask("Close Peak?", &format!("{} still on the way. Closing Peak stops {}.", if on == 1 { "A download is".into() } else { format!("{on} downloads are") }, if on == 1 { "it" } else { "them" })) {
                        return LRESULT(0);
                    }
                    self.save_all();
                    self.st(|s| s.ready = false);
                    let webs: Vec<_> = self.st(|s| s.tabs.iter_mut().filter_map(|t| t.web.take()).collect());
                    for w in webs {
                        close_web(Some(w));
                    }
                    let _ = DestroyWindow(h);
                }
                WM_DESTROY => PostQuitMessage(0),
                _ => return DefWindowProcW(h, m, w, l),
            }
        }
        LRESULT(0)
    }

    /// The steps of a stack, and the loading screen.
    fn small_message(&'static self, h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        let scale = self.scale();
        let at = (f64::from((l.0 & 0xffff) as i16) / scale, f64::from((l.0 >> 16 & 0xffff) as i16) / scale);
        let spot = || if h == self.cover { Spot::Reveal } else { self.stairs_scene.borrow().as_ref().map_or(Spot::Empty, |s| look::spot_at(s, at.0, at.1)) };
        unsafe {
            match m {
                WM_PAINT if h == self.cover => self.paint_cover(h),
                WM_ERASEBKGND => return LRESULT(1),
                WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
                WM_MOUSEMOVE if h == self.stairs => {
                    self.hover(true, Some(spot()));
                    self.watch_leaving(h, TME_LEAVE);
                }
                WM_MOUSELEAVE => self.hover(false, None),
                WM_LBUTTONDOWN => {
                    let on = spot();
                    self.st(|s| s.pressed = Some(on));
                }
                WM_LBUTTONUP => self.released(spot()),
                WM_MBUTTONUP => {
                    if let Spot::Tab(id) | Spot::CloseTab(id) = spot() {
                        self.close(id);
                    }
                }
                _ => return DefWindowProcW(h, m, w, l),
            }
        }
        LRESULT(0)
    }

    fn watch_leaving(&self, h: HWND, what: TRACKMOUSEEVENT_FLAGS) {
        let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: what, hwndTrack: h, dwHoverTime: 0 };
        unsafe {
            let _ = TrackMouseEvent(&mut t);
        }
    }

    // ---------------------------------------------------------------- once a second

    fn news(&'static self) {
        let list = DONE.lock().map(|mut l| std::mem::take(&mut *l)).unwrap_or_default();
        for d in list {
            match d {
                // Once it has loaded, the page's own title counts.
                Done::Title(id, title) => self.st(|s| {
                    if let Some(t) = s.tab(id).filter(|t| t.web.is_none()) {
                        t.title = title;
                    }
                }),
                Done::Sponsors(id, video, parts) => {
                    self.eval(id, &format!("globalThis.peakSponsors&&peakSponsors({},{})", core::json(&video), core::json(&parts)));
                }
                Done::Lists => self.use_lists(),
                Done::Refuse(size, heavy, r) => {
                    if self.st(|s| (s.settings.lists, s.settings.heavy)) == (size, heavy) {
                        *self.refuse.borrow_mut() = r;
                    }
                }
                #[cfg(feature = "drive")]
                Done::Drive(line) => self.drive(&line),
            }
        }
        self.refresh_soon();
    }

    fn tick(&'static self) {
        let (n, hide) = self.st(|s| {
            s.ticks += 1;
            s.message_ticks = s.message_ticks.saturating_sub(1);
            let hide = s.message_ticks == 0 && !s.message.is_empty();
            if hide {
                s.message.clear();
            }
            (s.ticks, hide)
        });
        if hide {
            self.refresh_soon();
        }
        if let Some((id, _)) = self.st(|s| s.ended).filter(|e| n >= e.1) {
            self.st(|s| s.ended = None);
            if self.st(|s| s.settings.queue && !s.tabs.iter().any(|t| !t.muted && t.heard)) {
                self.play_next(id);
            }
        }
        self.desk_tick(n);
        if n % 4 == 1 && !unsafe { IsIconic(self.window) }.as_bool() {
            self.measure();
        }
        if n % 5 == 2 {
            self.watch_memory(n);
        }
        if n % 30 == 3 {
            self.watch_battery();
        }
        if n % 10 == 0 {
            self.sleep_idle(false);
            self.refresh_soon(); // the night theme starts by itself
        }
        if n % 20 == 0 {
            self.save_all();
        }
    }

    // ---------------------------------------------------------------- clock, calendar, mountain, earlier tabs, downloads

    fn desk_tick(&'static self, n: u64) {
        self.watch_downloads();
        let (local, visible) = (local_time(), !unsafe { IsIconic(self.window) }.as_bool());
        let front = unsafe { GetForegroundWindow() } == self.window;
        let away = idle() > 120;
        let found = self.st(|s| {
            let now = s.tabs.iter().find(|t| t.id == s.active && !t.private).map(|t| (t.url.clone(), t.title.clone(), t.audible()));
            let here = now.as_ref().filter(|t| front && (!away || t.2 || !core::is_web(&t.0))).map(|t| (t.0.as_str(), t.1.as_str()));
            s.desk.tick(&s.settings, &desk::Now { local, utc: core::now(), page: here }, local_at);
            if s.ready && n % 10 == 4 {
                let keep: Vec<&Tab> = s.tabs.iter().filter(|t| !t.private).collect();
                let pages: Vec<Page> = keep.iter().map(|t| Page::new(&t.url, &t.title)).collect();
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
            for w in webs {
                let _ = unsafe { w.view.Reload() };
            }
        }
        if visible {
            let job = self.st(|s| {
                let t = s.tabs.iter().find(|t| t.id == s.active && !t.private && !t.loading && t.web.is_some())?;
                let (id, url) = (t.id, t.url.clone());
                Some((id, s.desk.freshen(id, &url, &s.settings, local)?))
            });
            if let Some((id, js)) = job {
                self.eval(id, &js);
            }
        }
    }

    fn watch_downloads(&self) {
        let mut ended = vec![];
        let list = self.downs.borrow().clone();
        for (id, _, op) in &list {
            let (mut got, mut total, mut state, mut why) = (0i64, 0i64, COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS, COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_NONE);
            unsafe {
                let _ = op.BytesReceived(&mut got);
                let _ = op.TotalBytesToReceive(&mut total);
                let _ = op.State(&mut state);
                let _ = op.InterruptReason(&mut why);
            }
            self.st(|s| {
                let paused = s.desk.down(*id).is_some_and(|d| d.stage == Stage::Paused);
                if !paused || got > 0 {
                    s.desk.progress(*id, got.max(0) as u64, total.max(0) as u64);
                }
                if state == COREWEBVIEW2_DOWNLOAD_STATE_COMPLETED {
                    s.desk.stage(*id, Stage::Done);
                    ended.push((*id, s.desk.down(*id).map(|d| format!("Saved {} to Downloads", d.name))));
                } else if state == COREWEBVIEW2_DOWNLOAD_STATE_INTERRUPTED && !(paused || why == COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_USER_PAUSED) {
                    let text = match why {
                        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_NO_SPACE => "The disk is full",
                        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_ACCESS_DENIED => "Windows didn't allow the file",
                        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_MALICIOUS | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_FILE_BLOCKED_BY_POLICY => "Blocked as unsafe",
                        COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_NETWORK_FAILED | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_NETWORK_DISCONNECTED | COREWEBVIEW2_DOWNLOAD_INTERRUPT_REASON_NETWORK_TIMEOUT => "The connection was lost",
                        _ => "Stopped",
                    };
                    s.desk.stage(*id, Stage::Failed(text.into()));
                    ended.push((*id, s.desk.down(*id).map(|d| format!("{}: {}", d.name, text.to_lowercase()))));
                }
            });
        }
        if !list.is_empty() {
            self.refresh_soon();
        }
        for (id, text) in ended {
            self.downs.borrow_mut().retain(|d| d.0 != id);
            self.say(&text.unwrap_or_default());
        }
        // Nothing more to wait for.
        let over: Vec<_> = {
            let (downs, mut list) = (self.downs.borrow(), self.lasting.borrow_mut());
            let (stay, over) = std::mem::take(&mut *list).into_iter().partition(|l| downs.iter().any(|d| d.1 == l.0));
            *list = stay;
            over
        };
        for (_, w) in over {
            close_web(Some(w));
        }
    }

    fn download_button(&'static self, tab: u64, what: &str, id: u64) {
        let op = self.downs.borrow().iter().find(|d| d.0 == id).map(|d| d.2.clone());
        let Some((path, url)) = self.st(|s| s.desk.down(id).map(|d| (d.path.clone(), d.url.clone()))) else { return };
        unsafe {
            match (what, op) {
                ("pause", Some(op)) => {
                    if op.Pause().is_ok() {
                        self.st(|s| s.desk.stage(id, Stage::Paused));
                    }
                }
                ("resume", Some(op)) => {
                    if op.Resume().is_ok() {
                        self.st(|s| s.desk.stage(id, Stage::Running));
                    }
                }
                // It ended some time ago, so it starts again as a new one.
                ("resume", None) if core::is_web(&url) => {
                    self.st(|s| s.desk.downs.retain(|d| d.id != id));
                    self.later(move |app| app.go(tab, &url));
                }
                ("resume", None) => self.say("Start this one again from its page"),
                ("stop", op) => {
                    self.downs.borrow_mut().retain(|d| d.0 != id);
                    if let Some(op) = op {
                        let _r = op.Cancel(); // takes the half file with it
                        #[cfg(feature = "drive")]
                        drive::note(&format!("  cancel {_r:?}"));
                    }
                    self.st(|s| {
                        s.desk.downs.retain(|d| d.id != id);
                        s.desk.save_downs();
                    });
                }
                ("open" | "show", _) if !path.exists() => self.say("That file was moved or deleted"),
                ("open", _) => self.open_outside(&path.to_string_lossy()),
                ("show", _) => {
                    let text = path.to_string_lossy().replace('"', "");
                    let _ = std::process::Command::new("explorer.exe").raw_arg(format!("/select,\"{text}\"")).spawn();
                }
                _ => {}
            }
        }
    }

    /// Adds up what Peak and the processes of its pages use.
    fn measure(&self) {
        let mut pids = BTreeSet::from([std::process::id()]);
        unsafe {
            let list = self.env.get().and_then(|e| e.cast::<ICoreWebView2Environment8>().ok()).and_then(|e| e.GetProcessInfos().ok());
            if let Some(list) = list {
                let mut n = 0;
                let _ = list.Count(&mut n);
                for i in 0..n {
                    let mut pid = 0;
                    if list.GetValueAtIndex(i).and_then(|p| p.ProcessId(&mut pid)).is_ok() {
                        pids.insert(pid as u32);
                    }
                }
            }
        }
        let total: u64 = pids.into_iter().map(private_memory).sum();
        if core::megabytes(self.st(|s| std::mem::replace(&mut s.memory, total))) != core::megabytes(total) {
            self.refresh_soon();
        }
    }

    fn watch_memory(&self, n: u64) {
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        if unsafe { GlobalMemoryStatusEx(&mut m) }.is_err() || m.dwMemoryLoad < 90 || n < self.st(|s| s.relieved) + 60 {
            return;
        }
        self.st(|s| s.relieved = n);
        let slept = self.sleep_idle(true);
        if slept > 0 {
            self.say(&format!("Your PC is low on memory. {slept} {} to sleep", if slept == 1 { "tab went" } else { "tabs went" }));
        }
    }

    fn watch_battery(&self) {
        let mut p = SYSTEM_POWER_STATUS::default();
        // 128 stands for a PC without a battery.
        let known = unsafe { GetSystemPowerStatus(&mut p) }.is_ok() && p.BatteryLifePercent <= 100 && p.BatteryFlag & 128 == 0;
        let (changed, on) = self.st(|s| {
            s.battery = known.then_some((p.BatteryLifePercent.into(), p.ACLineStatus == 0));
            let on = s.battery.is_some_and(|(part, on)| on && part <= s.settings.saver && s.settings.saver > 0);
            (std::mem::replace(&mut s.saving, on) != on, on)
        });
        if changed {
            self.say(if on { "Battery saver on: tabs sleep after 1 minute" } else { "Battery saver off" });
        }
    }

    fn select_all(&self) {
        unsafe { SendMessageW(self.edit, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1))) };
    }
}
