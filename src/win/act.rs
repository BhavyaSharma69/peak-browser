//! What you can do on Windows: clicks, keys, menus and settings.

use super::*;
use crate::study;
use crate::theme;
use windows::core::HSTRING;
use windows::Win32::UI::Shell::ShellExecuteW;

/// Everything the menus offer: its name, its key with Ctrl+Shift, and its key with Ctrl+Alt.
const ACTIONS: [(&str, Option<char>, Option<char>); 33] = [
    ("New tab", None, None),
    ("New private tab", Some('N'), None),
    ("Reopen closed tab", Some('T'), None),
    ("History", None, None),
    ("Bookmarks", Some('O'), None),
    ("Notes", None, None),
    ("Reading list", None, None),
    ("Downloads", None, Some('L')),
    ("Time travel", None, Some('T')),
    ("Your mountain", None, None),
    ("Print", None, None),
    ("Settings", None, None),
    ("Reader mode", Some('R'), None),
    ("Highlight selected text", Some('H'), None),
    ("Save article for offline", Some('S'), None),
    ("Copy citation as BibTeX", Some('B'), None),
    ("Copy citation as APA", Some('A'), None),
    ("Dark websites", Some('D'), None),
    ("Zap part of this page", Some('X'), None),
    ("Copy clean link", Some('C'), None),
    ("Player or full YouTube", Some('Y'), None),
    ("Play next in queue", None, Some('N')),
    ("Mute tab", Some('M'), None),
    ("Pin tab", None, Some('P')),
    ("Keep this tab awake", None, None),
    ("Close other tabs", None, Some('W')),
    ("Put other tabs to sleep", None, Some('S')),
    ("Allow ads on this site", None, None),
    ("Keep this site light", None, None),
    ("Show hidden parts again", None, None),
    ("Climb, an offline game", None, None),
    ("Shoot this page apart", Some('K'), None),
    ("Take the tour", None, None),
];

const MAIN_MENU: &[&str] = &[
    "New tab", "New private tab", "Reopen closed tab", "",
    "History", "Time travel", "Bookmarks", "Downloads", "Notes", "Reading list", "Your mountain", "",
    "Highlight selected text", "Save article for offline", "Print", "",
    "Player or full YouTube", "Play next in queue", "",
    "Put other tabs to sleep", "Close other tabs", "",
    "Take the tour", "Climb, an offline game", "Shoot this page apart", "Settings",
];
const SITE_MENU: &[&str] = &[
    "Allow ads on this site", "Keep this site light", "",
    "Zap part of this page", "Show hidden parts again", "",
    "Copy clean link", "Copy citation as BibTeX", "Copy citation as APA",
];
const TAB_MENU: &[&str] = &["Pin tab", "Mute tab", "Keep this tab awake", "", "Copy clean link", "", "Close other tabs", "Reopen closed tab"];

impl App {
    pub(super) fn open_outside(&self, what: &str) {
        unsafe { ShellExecuteW(Some(self.window), w!("open"), &HSTRING::from(what), None, None, SW_SHOWNORMAL) };
    }
    pub(super) fn ask(&self, title: &str, text: &str) -> bool {
        unsafe { MessageBoxW(Some(self.window), &HSTRING::from(text), &HSTRING::from(title), MB_YESNO | MB_ICONQUESTION) == IDYES }
    }

    // ---------------------------------------------------------------- clicks

    pub(super) fn pressed(&'static self, spot: Spot, double: bool) {
        match spot {
            Spot::Address => self.focus_edit(),
            Spot::Tab(id) => {
                let stack = self.st(|s| {
                    let first = s.tabs.iter().find(|t| t.id == id && youtube(&t.url))?;
                    let kids = s.tabs.iter().filter(|t| t.parent == Some(id));
                    Some((std::iter::once(first).chain(kids).map(|t| (t.id, t.audible())).collect::<Vec<_>>(), s.active))
                });
                match stack.filter(|l| l.0.len() > 1) {
                    // The second click of a double click would go back again.
                    Some(_) if double => {}
                    Some((l, now)) => self.select(core::click_to(&l, now).unwrap_or(id)),
                    None => self.select(id),
                }
                self.st(|s| s.dragging = Some(id));
                unsafe { SetCapture(self.window) };
            }
            _ => {
                self.st(|s| s.pressed = Some(spot));
                self.refresh_soon();
            }
        }
    }

    pub(super) fn released(&'static self, spot: Spot) {
        let pressed = self.st(|s| {
            s.dragging = None;
            s.pressed.take()
        });
        unsafe {
            let _ = ReleaseCapture();
        }
        self.refresh_soon();
        if pressed != Some(spot) {
            return;
        }
        match spot {
            // Only in the steps of a stack. Tabs at the top react to the press.
            Spot::Tab(id) => {
                self.st(|s| s.open_stack = None);
                self.select(id);
            }
            Spot::CloseTab(id) if held(VK_CONTROL) => self.close_stack(id),
            Spot::CloseTab(id) => self.close_one(id),
            Spot::NewTab => self.open_tab(core::START, false),
            Spot::Back => self.back(true),
            Spot::Forward => self.back(false),
            Spot::Reload => self.reload(),
            Spot::Star => self.toggle_bookmark(),
            Spot::Reader => self.reader(),
            Spot::Moon => self.toggle_dark(),
            Spot::Player => self.switch_player(),
            Spot::Downloads => self.act("Downloads"),
            Spot::Memory => self.act("Put other tabs to sleep"),
            Spot::Reveal => self.uncover(),
            Spot::Speed => {
                let now = self.st(|s| {
                    let t = s.now()?;
                    t.speed = [1.25, 1.5, 2.0].into_iter().find(|v| *v > t.speed).unwrap_or(1.0);
                    Some((t.id, t.speed))
                });
                if let Some((id, v)) = now {
                    self.eval(id, &format!("globalThis.peakSpeed&&peakSpeed({v})"));
                }
            }
            Spot::Site => self.menu(SITE_MENU),
            Spot::Settings => self.menu(MAIN_MENU),
            _ => {}
        }
    }

    pub(super) fn tab_menu(&'static self, spot: Spot) {
        if let Spot::Tab(id) | Spot::CloseTab(id) = spot {
            self.select(id);
            self.menu(TAB_MENU);
        }
    }

    /// Shows a menu at the pointer, and does what was chosen.
    fn menu(&'static self, names: &[&str]) {
        let (s, url, tab) = self.st(|s| {
            let set = s.settings.clone();
            s.now().map_or((set.clone(), String::new(), [false; 3]), |t| (set.clone(), t.url.clone(), [t.muted, t.pinned, t.keep_awake]))
        });
        let site = core::site(&url).unwrap_or_default();
        unsafe {
            let Ok(m) = CreatePopupMenu() else { return };
            for name in names {
                let Some(n) = ACTIONS.iter().position(|a| a.0 == *name) else {
                    let _ = AppendMenuW(m, MF_SEPARATOR, 0, None);
                    continue;
                };
                let keys = match ACTIONS[n] {
                    ("New tab", ..) => "Ctrl+T".into(),
                    ("History", ..) => "Ctrl+H".into(),
                    ("Print", ..) => "Ctrl+P".into(),
                    ("Settings", ..) => "Ctrl+,".into(),
                    (_, Some(c), _) => format!("Ctrl+Shift+{c}"),
                    (_, _, Some(c)) => format!("Ctrl+Alt+{c}"),
                    _ => String::new(),
                };
                let on = match *name {
                    "Mute tab" => tab[0],
                    "Pin tab" => tab[1],
                    "Keep this tab awake" => tab[2],
                    "Allow ads on this site" => s.ads_off.contains(&site),
                    "Keep this site light" => s.dark_off.contains(&site),
                    _ => false,
                };
                let _ = AppendMenuW(m, if on { MF_CHECKED } else { MF_STRING }, n + 1, &HSTRING::from(format!("{name}\t{keys}")));
            }
            let mut p = POINT::default();
            let _ = GetCursorPos(&mut p);
            let _ = SetForegroundWindow(self.window);
            let mut r = RECT::default();
            let _ = GetWindowRect(self.window, &mut r);
            let side = if p.x > (r.left + r.right) / 2 { TPM_RIGHTALIGN } else { TPM_LEFTALIGN };
            let n = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON | side, p.x, p.y, None, self.window, None).0;
            let _ = DestroyMenu(m);
            if let Some(a) = (n as usize).checked_sub(1).and_then(|n| ACTIONS.get(n)) {
                self.later(|app| app.act(a.0));
            }
        }
    }

    // ---------------------------------------------------------------- keys

    /// A key that belongs to Peak. False leaves it to the page or the text field.
    pub(super) fn key(&'static self, key: u32) -> bool {
        let (ctrl, shift, alt) = (held(VK_CONTROL), held(VK_SHIFT), held(VK_MENU));
        // AltGr counts as Ctrl and Alt, and writes letters on many keyboards.
        if ctrl && alt && held(VK_RMENU) {
            return false;
        }
        self.key_with(key, ctrl, shift, alt)
    }

    pub(super) fn key_with(&'static self, key: u32, ctrl: bool, shift: bool, alt: bool) -> bool {
        let typing = unsafe { GetFocus() } == self.edit;
        let k = VIRTUAL_KEY(key as u16);
        let letter = char::from_u32(key).unwrap_or(' ');
        match (ctrl, shift, alt) {
            (false, _, false) => match k {
                VK_RETURN if typing => self.later(App::entered),
                VK_ESCAPE if typing => {
                    self.focus_page();
                    self.refresh_soon();
                }
                VK_ESCAPE if self.st(|s| s.covered.is_some()) => self.uncover(),
                VK_F5 => self.later(App::reload),
                VK_F6 => self.focus_edit(),
                VK_F11 => {
                    let on = !self.st(|s| s.full);
                    self.later(move |a| a.full_screen(on));
                }
                _ => return false,
            },
            (false, false, true) if k == VK_LEFT || k == VK_RIGHT => self.back(k == VK_LEFT),
            (true, false, false) => match (k, letter) {
                (VK_TAB, _) => self.later(|a| a.step(1)),
                (VK_OEM_COMMA, _) => self.later(|a| a.act("Settings")),
                (VK_F4, _) | (_, 'W') => self.later(|a| a.close(a.st(|s| s.active))),
                (_, 'A') if typing => self.select_all(),
                (_, 'T') => self.later(|a| a.act("New tab")),
                (_, 'L' | 'K') => self.focus_edit(),
                (_, 'R') => self.later(App::reload),
                (_, 'D') => self.toggle_bookmark(),
                (_, 'H') => self.later(|a| a.act("History")),
                (_, '1'..='9') => {
                    let n = (key - u32::from('1')) as usize;
                    self.later(move |a| {
                        let id = a.st(|s| {
                            let mut first = s.tabs.iter().filter(|t| t.parent.is_none());
                            if n == 8 { first.next_back() } else { first.nth(n) }.map(|t| t.id)
                        });
                        if let Some(id) = id {
                            a.select(id);
                        }
                    });
                }
                _ => return false,
            },
            (true, true, false) if k == VK_TAB => self.later(|a| a.step(-1)),
            (true, true, false) | (true, false, true) => {
                let Some(a) = ACTIONS.iter().find(|a| (if alt { a.2 } else { a.1 }) == Some(letter)) else { return false };
                self.later(|app| app.act(a.0));
            }
            _ => return false,
        }
        true
    }

    pub(super) fn back(&self, back: bool) {
        if let Some(w) = self.active_web() {
            unsafe {
                let _ = if back { w.view.GoBack() } else { w.view.GoForward() };
            }
        }
    }

    // ---------------------------------------------------------------- actions

    pub(super) fn act(&'static self, name: &str) {
        let id = self.st(|s| s.active);
        let (url, private) = self.st(|s| s.now().map_or((String::new(), false), |t| (t.url.clone(), t.private)));
        let site = core::site(&url).filter(|_| core::is_web(&url));
        match name {
            "New tab" => self.open_tab(core::START, false),
            "New private tab" => self.open_tab(core::START, true),
            "Reopen closed tab" => {
                if let Some(url) = self.st(|s| s.closed.pop()) {
                    self.open_tab(&url, false);
                }
            }
            "History" => self.open_tab(core::HISTORY, false),
            "Bookmarks" => self.open_tab(core::BOOKMARKS, false),
            "Notes" => self.open_tab(core::NOTES, false),
            "Reading list" => self.open_tab(core::READING, false),
            "Settings" => self.open_tab(core::SETTINGS, false),
            "Shoot this page apart" => {
                self.focus_page();
                self.eval(id, "globalThis.peakBlast&&peakBlast()");
            }
            "Climb, an offline game" => self.open_tab(core::CLIMB, private),
            "Take the tour" => {
                self.change(|s| s.toured = true);
                self.open_tab(core::TOUR, false);
            }
            "Downloads" => self.open_tab(core::DOWNLOADS, false),
            "Time travel" => self.open_tab(core::PAST, false),
            "Your mountain" => self.open_tab(core::MOUNTAIN, false),
            "Print" => self.eval(id, "print()"),
            "Reader mode" => self.reader(),
            "Highlight selected text" => self.highlight(),
            "Save article for offline" => self.save_article(),
            "Copy citation as BibTeX" => self.cite(true),
            "Copy citation as APA" => self.cite(false),
            "Dark websites" => self.toggle_dark(),
            "Zap part of this page" => {
                self.focus_page();
                self.eval(id, "globalThis.peakZap&&peakZap()");
                self.say("Click the part to hide. Esc cancels");
            }
            "Copy clean link" => {
                let url = core::lasting(&url);
                self.copy(&core::clean_link(&url).unwrap_or(url));
                self.say("Link copied");
            }
            "Player or full YouTube" => self.switch_player(),
            "Play next in queue" => {
                let now = self.st(|s| s.tabs.iter().find(|t| t.heard).map_or(s.active, |t| t.id));
                if !self.play_next(now) {
                    self.say("Nothing is waiting to play");
                }
            }
            "Mute tab" => {
                let on = self.st(|s| {
                    s.now().is_some_and(|t| {
                        t.muted = !t.muted;
                        t.muted
                    })
                });
                if let Some(v) = self.active_web().and_then(|w| w.view.cast::<ICoreWebView2_8>().ok()) {
                    unsafe {
                        let _ = v.SetIsMuted(on);
                    }
                }
                self.sound_changed(false);
                self.refresh_soon();
            }
            "Pin tab" => {
                self.st(|s| {
                    let id = s.front();
                    if let Some(t) = s.tab(id) {
                        t.pinned = !t.pinned;
                    }
                    s.arrange();
                });
                self.refresh_soon();
            }
            "Keep this tab awake" => {
                let on = self.st(|s| {
                    s.now().is_some_and(|t| {
                        t.keep_awake = !t.keep_awake;
                        t.keep_awake
                    })
                });
                self.say(if on { "This tab stays awake" } else { "This tab may sleep again" });
            }
            "Close other tabs" => {
                let ids: Vec<u64> = self.st(|s| {
                    let a = s.front();
                    let pinned: Vec<u64> = s.tabs.iter().filter(|t| t.pinned).map(|t| t.id).collect();
                    s.tabs.iter().rev().filter(|t| t.stack() != a && !pinned.contains(&t.stack())).map(|t| t.id).collect()
                });
                for id in ids {
                    self.close(id);
                }
            }
            "Put other tabs to sleep" => {
                let ids: Vec<u64> = self.st(|s| s.tabs.iter().filter(|t| t.id != s.active && t.web.is_some() && (!t.audible() || t.muted)).map(|t| t.id).collect());
                for id in ids {
                    self.sleep_tab(id);
                }
                self.say("Other tabs are asleep");
            }
            "Allow ads on this site" => {
                let Some(h) = site else { return };
                let blocked = self.change(|s| s.ads_off.remove(&h) || !s.ads_off.insert(h));
                self.scripts_changed();
                self.say(if blocked { "Ads are blocked here again" } else { "Ads are allowed on this site" });
                self.reload();
            }
            "Keep this site light" => {
                let Some(h) = site else { return };
                self.change(|s| {
                    if !s.dark_off.remove(&h) {
                        s.dark_off.insert(h);
                    }
                });
                self.scripts_changed();
                self.reload();
            }
            "Show hidden parts again" => {
                let Some(h) = site else { return };
                self.change(|s| s.zapped.remove(&h));
                self.scripts_changed();
                self.eval(id, "globalThis.peakUnzap&&peakUnzap()");
            }
            _ => {}
        }
    }

    pub(super) fn toggle_dark(&self) {
        let on = self.change(|s| {
            s.dark = !s.dark;
            s.dark
        });
        self.scripts_changed();
        let ids: Vec<u64> = self.st(|s| s.tabs.iter().filter(|t| t.web.is_some()).map(|t| t.id).collect());
        for id in ids {
            self.eval(id, &format!("globalThis.peakDark&&peakDark({on})"));
        }
        self.reload_own(None);
    }

    fn toggle_bookmark(&self) {
        let Some((url, title)) = self.st(|s| s.now().map(|t| (core::lasting(&t.url), t.title.clone()))).filter(|t| core::is_web(&t.0)) else { return };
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

    /// Copies through a hidden text field, which already knows how to.
    pub(super) fn copy(&self, text: &str) {
        unsafe {
            let Ok(module) = GetModuleHandleW(None) else { return };
            let style = WS_CHILD | WINDOW_STYLE((ES_MULTILINE | ES_AUTOHSCROLL) as u32);
            let text = HSTRING::from(text.replace('\n', "\r\n"));
            if let Ok(e) = CreateWindowExW(WINDOW_EX_STYLE(0), w!("EDIT"), &text, style, 0, 0, 1, 1, Some(self.window), None, Some(module.into()), None) {
                SendMessageW(e, EM_SETSEL, Some(WPARAM(0)), Some(LPARAM(-1)));
                SendMessageW(e, WM_COPY, None, None);
                let _ = DestroyWindow(e);
            }
        }
    }

    // ---------------------------------------------------------------- settings

    pub(super) fn setting(&'static self, id: u64, name: &str) {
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
                        return self.refresh_soon();
                    }
                    desk::Then::Down(what, n) => self.download_button(id, &what, n),
                    _ => {}
                }
                self.fun_changed();
                if let Some(w) = self.web(id) {
                    let _ = unsafe { w.view.Reload() };
                }
                return;
            }
        }
        let (path, query) = name.split_once('?').unwrap_or((name, ""));
        let (key, value) = path.trim_end_matches('/').split_once('-').unwrap_or((path.trim_end_matches('/'), ""));
        let n: u64 = value.parse().unwrap_or(0);
        // Some settings live in the scripts of every page.
        let in_pages = ["video", "sponsors", "memory", "cookies", "ads", "swipes", "early"].contains(&key);
        match key {
            "name" => {
                if query.is_empty() {
                    return self.open_tab(core::WELCOME, false);
                }
                let name = query.strip_prefix("q=").map(|q| core::clean_name(&core::decode(q)));
                let first = self.st(|s| s.settings.name.is_none());
                // Saving an empty field keeps the name there was.
                if first || name.as_deref() != Some("") {
                    self.change(|s| s.name = Some(name.unwrap_or_default()));
                }
                let tour = first && !self.st(|s| s.settings.toured);
                if tour {
                    self.change(|s| s.toured = true);
                }
                self.go(id, if tour { core::TOUR } else if first { core::START } else { core::SETTINGS });
                self.reload_own(Some(id));
                return;
            }
            "dark" => return self.toggle_dark(),
            "theme" => self.change(|s| s.theme = n.min(99) as u8),
            "night" => self.change(|s| s.theme_night = (n < 99).then_some(n as u8)),
            "motion" => self.change(|s| s.motion = !s.motion),
            "splash" => self.change(|s| s.splash = !s.splash),
            "swipes" => self.change(|s| s.swipes = !s.swipes),
            "lite" => self.change(|s| s.lite = !s.lite),
            "video" => self.change(|s| s.light_video = !s.light_video),
            "sponsors" => self.change(|s| s.sponsors = !s.sponsors),
            "memory" => self.change(|s| s.page_memory = !s.page_memory),
            "cookies" => self.change(|s| s.refuse_cookies = !s.refuse_cookies),
            "ads" => self.change(|s| s.ads_blocked = !s.ads_blocked),
            "logins" => self.change(|s| s.save_logins = !s.save_logins),
            "links" => self.change(|s| s.clean_links = !s.clean_links),
            "stack" => self.change(|s| s.stack = !s.stack),
            "queue" => self.change(|s| s.queue = !s.queue),
            "one" => {
                self.change(|s| s.one_sound = !s.one_sound);
                self.sound_changed(true);
            }
            "sleep" => self.change(|s| s.sleep_secs = n),
            "live" => self.change(|s| s.live_limit = (n as usize).clamp(2, 50)),
            "saver" => self.change(|s| s.saver = n.min(100) as u32),
            "search" => self.change(|s| s.google = n == 1),
            "guess" => self.change(|s| s.guess = !s.guess),
            "early" => self.change(|s| s.early = n.min(2) as u8),
            "eager" => self.change(|s| s.eager = !s.eager),
            "heavy" => {
                self.change(|s| s.heavy = !s.heavy);
                self.use_lists();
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
            "lists" => {
                self.change(|s| s.lists = n.min(2) as u8);
                self.use_lists();
            }
            "clear" => self.clear_data(),
            "import" => self.import_bookmarks(),
            "jokes" => {
                let path = self.file("jokes.txt");
                if !path.exists() {
                    let text = format!("# One joke per line. Save, then open a new tab in the Cool theme.\n{}", theme::JOKES).replace('\n', "\r\n");
                    let _ = std::fs::write(&path, text);
                }
                let _ = std::process::Command::new("notepad.exe").arg(path).spawn();
            }
            "notedel" => {
                self.st(|s| s.notes.retain(|o| o.id != n));
                self.save_notes();
            }
            "notesexport" => {
                let text = self.st(|s| study::notes_markdown(&s.notes));
                let folder = PathBuf::from(std::env::var_os("USERPROFILE").unwrap_or_default()).join("Downloads");
                let ok = std::fs::write(core::free_path(&folder, "Peak Notes.md"), text).is_ok();
                self.say(if ok { "Saved as Peak Notes.md in Downloads" } else { "The file couldn't be saved" });
            }
            "readdel" => {
                let _ = std::fs::remove_file(self.file("reading").join(format!("{n}.json")));
            }
            _ => return,
        }
        if in_pages {
            self.scripts_changed();
        }
        self.reload_own(None);
    }

    fn import_bookmarks(&self) {
        let base = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
        let mut found = vec![];
        for app in ["Google\\Chrome", "Microsoft\\Edge", "BraveSoftware\\Brave-Browser", "Vivaldi", "Chromium"] {
            if let Ok(json) = std::fs::read_to_string(base.join(app).join("User Data\\Default\\Bookmarks")) {
                found.extend(core::chromium_bookmarks(&json));
            }
        }
        let (n, list) = self.st(|s| {
            let mut have: BTreeSet<String> = s.bookmarks.iter().map(|b| b.url.clone()).collect();
            let before = s.bookmarks.len();
            s.bookmarks.extend(found.into_iter().filter(|p| have.insert(p.url.clone())));
            (s.bookmarks.len() - before, s.bookmarks.clone())
        });
        core::save(&self.file("bookmarks.json"), &list);
        self.say(&if n == 0 { "No new bookmarks found".to_string() } else { format!("Imported {n} bookmarks") });
    }
}
