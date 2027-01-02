//! Only for tests: does what a script says, writes down the state, takes pictures.

use super::*;
use std::io::Write;

pub(super) fn note(line: &str) {
    let path = std::env::var_os("PEAK_LOG").unwrap_or("drive.log".into());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

pub(super) fn start(_: &'static App) {
    let Some(path) = std::env::var_os("PEAK_DRIVE") else { return };
    let script = std::fs::read_to_string(path).unwrap_or_default();
    std::thread::spawn(move || {
        for line in script.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            if let Some(ms) = line.strip_prefix("wait ") {
                std::thread::sleep(std::time::Duration::from_millis(ms.parse().unwrap_or(500)));
                continue;
            }
            done(Done::Drive(line.to_string()));
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    });
}

fn mouse(flags: MOUSE_EVENT_FLAGS) {
    let i = INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dwFlags: flags, ..Default::default() } } };
    unsafe { SendInput(&[i], size_of::<INPUT>() as i32) };
}

fn press(vk: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) {
    let i = INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: flags, ..Default::default() } } };
    unsafe { SendInput(&[i], size_of::<INPUT>() as i32) };
}

fn key(name: &str) {
    let list: Vec<VIRTUAL_KEY> = name
        .split('+')
        .map(|k| match k {
            "ctrl" => VK_CONTROL,
            "shift" => VK_SHIFT,
            "alt" => VK_MENU,
            "enter" => VK_RETURN,
            "esc" => VK_ESCAPE,
            "tab" => VK_TAB,
            "f11" => VK_F11,
            "left" => VK_LEFT,
            "up" => VK_UP,
            "space" => VK_SPACE,
            "," => VK_OEM_COMMA,
            k => VIRTUAL_KEY(k.to_uppercase().bytes().next().unwrap_or(0).into()),
        })
        .collect();
    for k in &list {
        press(*k, 0, KEYBD_EVENT_FLAGS(0));
    }
    for k in list.iter().rev() {
        press(*k, 0, KEYEVENTF_KEYUP);
    }
}

impl App {
    pub(super) fn drive(&'static self, line: &str) {
        let (what, rest) = line.split_once(' ').unwrap_or((line, ""));
        note(&format!("> {line}"));
        let point = || {
            let mut n = rest.split(' ').map(|v| v.parse::<f64>().unwrap_or(0.0));
            let (x, y) = (n.next().unwrap_or(0.0), n.next().unwrap_or(0.0));
            // Counted from the right or the bottom when negative.
            let (w, h) = self.size();
            let (x, y) = (if x < 0.0 { w + x } else { x }, if y < 0.0 { h + y } else { y });
            let mut p = POINT { x: (x * self.scale()) as i32, y: (y * self.scale()) as i32 };
            unsafe {
                let _ = ClientToScreen(self.window, &mut p);
                let _ = SetCursorPos(p.x, p.y);
            }
            mouse(MOUSEEVENTF_MOVE);
        };
        match what {
            "open" => self.open_tab(rest, false),
            "go" => self.go(self.st(|s| s.active), rest),
            "act" => {
                let name: &'static str = Box::leak(rest.to_string().into_boxed_str());
                self.later(|a| a.act(name));
            }
            "set" => self.setting(self.st(|s| s.active), rest),
            "front" => unsafe {
                let _ = SetForegroundWindow(self.window);
            },
            "size" => {
                let mut n = rest.split(' ').map(|v| v.parse::<i32>().unwrap_or(800));
                let (w, h) = (n.next().unwrap_or(800), n.next().unwrap_or(600));
                unsafe {
                    let _ = SetWindowPos(self.window, None, 20, 10, w, h, SWP_NOZORDER);
                }
            }
            "move" => point(),
            "click" | "middle" | "right" | "double" => {
                point();
                let (down, up) = match what {
                    "middle" => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
                    "right" => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
                    _ => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
                };
                for _ in 0..if what == "double" { 2 } else { 1 } {
                    mouse(down);
                    mouse(up);
                }
            }
            "swipe" => {
                let by: i32 = rest.parse().unwrap_or(30);
                std::thread::spawn(move || {
                    for _ in 0..16 {
                        let mi = MOUSEINPUT { dwFlags: MOUSEEVENTF_HWHEEL, mouseData: by as u32, ..Default::default() };
                        unsafe { SendInput(&[INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }], size_of::<INPUT>() as i32) };
                        std::thread::sleep(std::time::Duration::from_millis(12));
                    }
                });
            }
            // Clicks the middle of the first thing that a selector finds.
            "on" | "hov" => {
                let go = if what == "on" { "click" } else { "move" };
                let js = format!("(()=>{{const e=document.querySelector({});e.scrollIntoView({{block:'center'}});const r=e.getBoundingClientRect();return Math.round(r.x+Math.min(40,r.width/2))+' '+Math.round(r.y+r.height/2)}})()", core::json(&rest));
                let id = self.st(|s| s.active);
                self.ask_page(id, &js, move |a, r| {
                    let at = page::from_json(&r).unwrap_or_default();
                    let (x, y) = at.split_once(' ').unwrap_or(("0", "0"));
                    let line = format!("{go} {x} {}", y.parse::<f64>().unwrap_or(0.0) + look::height(false));
                    a.later(move |a| a.drive(&line));
                });
            }
            "down" => mouse(MOUSEEVENTF_LEFTDOWN),
            "up" => mouse(MOUSEEVENTF_LEFTUP),
            "key" => key(rest),
            "keydown" => press(VK_CONTROL, 0, KEYBD_EVENT_FLAGS(0)),
            "keyup" => press(VK_CONTROL, 0, KEYEVENTF_KEYUP),
            "type" => {
                for c in rest.encode_utf16() {
                    press(VIRTUAL_KEY(0), c, KEYEVENTF_UNICODE);
                    press(VIRTUAL_KEY(0), c, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP);
                }
            }
            "js" => {
                let id = self.st(|s| s.active);
                if self.web(id).is_none() {
                    note("  no page");
                }
                self.ask_page(id, rest, |_, r| note(&format!("  = {r}")));
            }
            "state" => {
                let (message, list) = self.st(|s| {
                    let tab = |t: &Tab| {
                        let flags = [
                            (t.id == s.active, "ACTIVE"), (t.web.is_none(), "asleep"), (t.parent.is_some(), "nested"), (t.private, "private"), (t.queued, "queued"), (t.pinned, "pinned"),
                            (t.heard, "heard"), (t.sounds, "sounds"), (t.loading, "loading"), (t.cover.is_some(), "covered"), (t.error, "error"), (t.dirty, "dirty"),
                        ];
                        let on: Vec<&str> = flags.iter().filter(|f| f.0).map(|f| f.1).collect();
                        format!("  {} {} {:?} [{}]", t.id, t.url, t.title, on.join(" "))
                    };
                    (format!("  message {:?} memory {:?} answer {:?} bookmarks {} notes {} closed {}", s.message, core::megabytes(s.memory), s.answer, s.bookmarks.len(), s.notes.len(), s.closed.len()), s.tabs.iter().map(tab).collect::<Vec<_>>())
                });
                let guesses = self.st(|s| {
                    let list: Vec<String> = s.habits.guesses(local_time(), 3).into_iter().map(|g| format!("{} {:.2} {:?}", g.url, g.sure, g.why)).collect();
                    format!("{} score {:?}", list.join(", "), s.habits.score())
                });
                note(&format!("  guesses {guesses}"));
                note(&format!("{message}\n{}\n  address {:?}", list.join("\n"), window_text(self.edit)));
            }
            "shot" => self.shot(rest),
            "quit" => unsafe {
                let _ = PostMessageW(Some(self.window), WM_CLOSE, WPARAM(0), LPARAM(0));
            },
            _ => note("  ?"),
        }
    }

    /// What is on the screen where the window is.
    fn shot(&self, name: &str) {
        unsafe {
            let mut r = RECT::default();
            let _ = GetWindowRect(self.window, &mut r);
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            let screen = GetDC(None);
            let dc = CreateCompatibleDC(Some(screen));
            let bmp = CreateCompatibleBitmap(screen, w, h);
            let old = SelectObject(dc, bmp.into());
            let _ = BitBlt(dc, 0, 0, w, h, Some(screen), r.left, r.top, SRCCOPY | CAPTUREBLT);
            SelectObject(dc, old);
            let mut info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: h, biPlanes: 1, biBitCount: 32, ..Default::default() },
                ..Default::default()
            };
            let mut pixels = vec![0u8; (w * h * 4) as usize];
            GetDIBits(dc, bmp, 0, h as u32, Some(pixels.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
            let mut file = b"BM".to_vec();
            file.extend((54 + pixels.len() as u32).to_le_bytes());
            file.extend([0; 4]);
            file.extend(54u32.to_le_bytes());
            file.extend(40u32.to_le_bytes());
            file.extend(w.to_le_bytes());
            file.extend(h.to_le_bytes());
            file.extend([1, 0, 32, 0]);
            file.extend([0; 24]);
            file.extend(pixels);
            let _ = std::fs::write(format!("{name}.bmp"), file);
            let _ = DeleteObject(bmp.into());
            let _ = DeleteDC(dc);
            ReleaseDC(None, screen);
        }
    }
}
