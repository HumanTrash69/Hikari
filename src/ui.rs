use crate::{
    adjust,
    hardware::{self, Reply, Request, Screen},
    period,
};
use std::{
    cell::RefCell,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
    sync::mpsc::{Receiver, Sender},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::{LibraryLoader::*, Registry::*, SystemInformation::*, Threading::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};
mod feedback;
mod options;
mod paint;

use crate::prefs::{Key, Prefs};
const TRAY: u32 = WM_APP + 1;
const WIDTH: i32 = 364;
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
#[cfg(not(feature = "store"))]
mod login;
#[cfg(not(feature = "store"))]
use crate::startup::State;
#[cfg(feature = "store")]
mod store_login;
#[cfg(feature = "store")]
use store_login::State;
fn file() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default())
        .join("Hikari")
        .join("preferences.json")
}
struct App {
    menu: Option<options::Menu>,
    setting_drag: Option<usize>,
    prefs: Prefs,
    tab: usize,
    selected: usize,
    capture: Option<usize>,
    edit: Option<String>,
    actions: Vec<(Option<usize>, i32)>,
    seen: std::collections::HashSet<String>,
    retries: usize,
    accent: u32,

    fade: Option<(Vec<u32>, u32, u32)>,
    osd: HWND,

    hook: HHOOK,
    wheel_remainder: i32,
    overlay_until: Option<std::time::Instant>,
    h: HWND,
    icon: HICON,
    restart: u32,
    scale: f32,
    work: RECT,
    light: bool,
    demo: bool,
    tx: Sender<Request>,
    rx: Receiver<Reply>,
    screens: Vec<Screen>,
    scanning: bool,
    rescan: bool,
    settings: bool,
    drag: Option<usize>,
    focus: usize,
    offset: usize,
    capacity: usize,
    linked: bool,
    hotkeys: bool,
    login: State,
    #[cfg(feature = "store")]
    startup_task: store_login::Task,
    tray_attempts: std::cell::Cell<u8>,
    schedule: bool,
    times: [u32; 2],
    levels: [u32; 2],
    last: Option<usize>,
    error: String,
}
impl App {
    fn save(&mut self) {
        if self.demo {
            return;
        }
        let path = file();
        let _ = std::fs::create_dir_all(path.parent().unwrap());
        let prefs = &mut self.prefs;
        prefs.linked = self.linked;
        prefs.hotkeys = self.hotkeys;
        prefs.schedule = self.schedule;
        prefs.times = self.times;
        prefs.levels = self.levels;
        if prefs.restore {
            for screen in &self.screens {
                prefs.screens.get_mut(&screen.id).unwrap().remembered = Some(screen.level);
            }
        }
        if let Ok(data) = serde_json::to_vec_pretty(&prefs) {
            let _ = std::fs::write(path, data);
        }
    }
    unsafe fn tray(&self, op: u32) {
        let mut n: NOTIFYICONDATAW = zeroed();
        n.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        n.hWnd = self.h;
        n.uID = 1;
        n.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        n.uCallbackMessage = TRAY;
        n.hIcon = self.icon;
        let tip = wide(&format!(
            "Hikari  {}",
            self.screens
                .iter()
                .map(|s| format!("{}%", s.level))
                .collect::<Vec<_>>()
                .join("  /  ")
        ));
        let len = tip.len().min(127);
        n.szTip[..len].copy_from_slice(&tip[..len]);
        let mut ok = Shell_NotifyIconW(op, &n) != 0;
        if op == NIM_ADD && !ok {
            ok = Shell_NotifyIconW(NIM_MODIFY, &n) != 0
        }
        if ok || op == NIM_DELETE {
            KillTimer(self.h, 7);
            self.tray_attempts.set(0);
        } else if self.tray_attempts.get() < 30 {
            self.tray_attempts.set(self.tray_attempts.get() + 1);
            SetTimer(self.h, 7, 1000, None);
        }
    }
    unsafe fn apply_theme(&mut self) {
        self.accent = if self.light { 0xb55208 } else { 0xffbc67 };
        self.redraw();
    }
    fn height(&self) -> i32 {
        if self.settings {
            444
        } else {
            116 + 86 * self.screens.len().clamp(1, self.capacity) as i32
        }
    }
    unsafe fn layout(&mut self, open: bool) {
        KillTimer(self.h, 9);
        if self.settings {
            self.refresh_login();
            if !self.demo {
                SetTimer(self.h, 9, 1200, None);
            }
        }
        if open {
            let mut p = zeroed();
            GetCursorPos(&mut p);
            let m = MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            GetMonitorInfoW(m, &mut mi);
            self.work = mi.rcWork;
            let (mut x, mut y) = (96, 96);
            GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
            self.scale = (x as f32 / 96.)
                .min((self.work.bottom - self.work.top - 24) as f32 / 444.)
                .max(0.75);
            self.capacity =
                ((((self.work.bottom - self.work.top - 24) as f32 / self.scale) as i32 - 116) / 86)
                    .max(1) as usize;
            self.offset = self
                .offset
                .min(self.screens.len().saturating_sub(self.capacity));
        }
        let w = (WIDTH as f32 * self.scale).round() as i32;
        let h = (self.height() as f32 * self.scale).round() as i32;
        SetWindowPos(
            self.h,
            HWND_TOPMOST,
            self.work.right - w - 12,
            self.work.bottom - h - 12,
            w,
            h,
            SWP_NOACTIVATE,
        );
        if open {
            ShowWindow(self.h, SW_SHOW);
            SetForegroundWindow(self.h);
        }
        self.redraw();
    }
    unsafe fn redraw(&self) {
        InvalidateRect(self.h, null(), 0);
    }
    unsafe fn scan(&mut self) {
        if self.scanning || self.drag.is_some() || self.setting_drag.is_some() {
            self.rescan = true;
            return;
        }
        self.stop_fade();
        self.cancel();
        self.scanning = true;
        self.error.clear();
        let _ = self.tx.send(Request::Scan);
        self.redraw();
    }
    unsafe fn update(&mut self, values: Vec<u32>) {
        if self.scanning {
            return;
        }
        let mut changed = false;
        for (s, v) in self.screens.iter_mut().zip(values) {
            let v = self.prefs.screens[&s.id].limit(v);
            let i = s.slot;
            if s.level != v {
                changed = true;
                s.level = v;
                let _ = self.tx.send(Request::Set(i, v));
            }
        }
        self.redraw();
        if changed {
            SetTimer(self.h, 3, 180, None);
        }
    }
    unsafe fn change(&mut self, i: usize, d: i32, all: bool) {
        self.stop_fade();
        let mut values = self.screens.iter().map(|s| s.level).collect::<Vec<_>>();
        adjust(&mut values, i, all, d);
        self.update(values);
    }
    unsafe fn slider(&mut self, i: usize, x: i32) {
        self.stop_fade();
        let v = ((x - 26).clamp(0, 312) * 100 + 156) / 312;
        self.update(
            self.screens
                .iter()
                .enumerate()
                .map(|(j, s)| {
                    if i == j || self.linked {
                        v as u32
                    } else {
                        s.level
                    }
                })
                .collect(),
        );
    }
    unsafe fn clock(&mut self) {
        KillTimer(self.h, 1);
        if !self.schedule {
            return;
        }
        let mut t = zeroed();
        GetLocalTime(&mut t);
        let now = t.wHour as u32 * 60 + t.wMinute as u32;
        let p = period(now, self.times[0], self.times[1]);
        if self.last != Some(p) && !self.scanning && !self.screens.is_empty() {
            self.stop_fade();
            if self.prefs.fade {
                self.fade = Some((
                    self.screens.iter().map(|s| s.level).collect(),
                    self.levels[p],
                    0,
                ));
                SetTimer(self.h, 4, 150, None);
            } else {
                self.update(vec![self.levels[p]; self.screens.len()]);
            }
            self.last = Some(p);
        }
        let minutes = (self.times[1 - p] + 1440 - now) % 1440;
        SetTimer(
            self.h,
            1,
            minutes.max(1) * 60000 - t.wSecond as u32 * 1000,
            None,
        );
    }
    unsafe fn replies(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Reply::Found(s) => {
                    self.cancel();
                    let selected_id = self.screens.get(self.selected).map(|s| s.id.clone());
                    let previous = std::mem::replace(&mut self.screens, s);
                    for (i, s) in self.screens.iter_mut().enumerate() {
                        s.slot = i;
                        self.prefs.add(&s.id);
                        s.original = s.name.clone();
                        let alias = &self.prefs.screens[&s.id].alias;
                        if !alias.is_empty() {
                            s.name = alias.clone()
                        }
                    }
                    self.screens.sort_by_key(|s| self.prefs.rank(&s.id));
                    self.selected = self
                        .screens
                        .iter()
                        .position(|s| Some(&s.id) == selected_id.as_ref())
                        .unwrap_or(0);
                    self.keys(self.hotkeys);
                    self.focus = 0;
                    self.offset = 0;
                    self.scanning = false;
                    KillTimer(self.h, 8);
                    let expected = GetSystemMetrics(SM_CMONITORS).max(1) as usize;
                    let missing = self.screens.len() < expected
                        || (self.screens.iter().all(|s| s.internal)
                            && (self.retries == 0
                                || self.prefs.screens.len() > self.screens.len()))
                        || self.screens.len() < self.seen.len();
                    if !self.demo && missing && self.retries < 3 {
                        SetTimer(self.h, 8, [2000, 4500, 8500][self.retries], None);
                        self.retries += 1;
                    }
                    if !self.screens.is_empty() {
                        let mut v: Vec<u32> = self
                            .screens
                            .iter()
                            .map(|s| {
                                if !self.seen.contains(&s.id)
                                    && self.prefs.restore
                                    && !self.schedule
                                {
                                    self.prefs.screens[&s.id].remembered.unwrap_or(s.level)
                                } else {
                                    s.level
                                }
                            })
                            .collect();

                        if self.schedule {
                            if let Some(period) = self.last {
                                for (i, screen) in self.screens.iter().enumerate() {
                                    if !self.seen.contains(&screen.id) {
                                        v[i] = self.levels[period]
                                    }
                                }
                            }
                        }
                        self.seen.extend(self.screens.iter().map(|s| s.id.clone()));
                        self.update(v);
                    }
                    if previous
                        .iter()
                        .map(|s| &s.id)
                        .eq(self.screens.iter().map(|s| &s.id))
                    {
                        self.refresh_overlay()
                    } else {
                        self.dismiss()
                    }
                    self.tray(NIM_MODIFY);
                    if IsWindowVisible(self.h) != 0 {
                        self.layout(false)
                    }
                    if self.rescan {
                        self.rescan = false;
                        self.scan()
                    } else {
                        self.clock()
                    }
                }
                Reply::Failed(slot, attempted, old) => {
                    let Some(i) = self.screens.iter().position(|s| s.slot == slot) else {
                        continue;
                    };
                    if self.screens.get(i).map(|s| s.level) != Some(attempted) {
                        continue;
                    }
                    self.error = format!("Display {} didn't respond", i + 1);
                    if let Some(s) = self.screens.get_mut(i) {
                        s.level = old;
                    }
                    self.refresh_overlay();
                    self.tray(NIM_MODIFY);
                }
            }
        }
        self.redraw();
    }
    unsafe fn click(&mut self, x: i32, y: i32) {
        if self.menu.is_some() {
            self.menu_click(x, y);
            return;
        }
        if y < 58 {
            if x > 304 {
                self.cancel();
                if self.tab == 4 {
                    self.tab = 0;
                }
                self.settings = !self.settings;
                self.error.clear();
                self.layout(false)
            } else if x > 257 && !self.settings {
                self.scan()
            }
            return;
        }
        if self.settings {
            self.option(x, y);
            return;
        }
        if y >= self.height() - 56 {
            if x > 214 && self.screens.len() > self.capacity {
                self.offset = if x < 280 {
                    self.offset.saturating_sub(1)
                } else {
                    (self.offset + 1).min(self.screens.len() - self.capacity)
                };
            } else if x < 194 && self.screens.len() > 1 {
                self.linked = !self.linked;
                self.save()
            }
            self.redraw();
            return;
        }
        let i = self.offset + ((y - 58) / 86) as usize;
        if i < self.screens.len() && !self.scanning {
            self.focus = i;
            self.redraw();
            if (y - 58) % 86 >= 38 {
                self.drag = Some(i);
                SetCapture(self.h);
                self.slider(i, x);
            }
        }
    }
}
unsafe fn theme() -> bool {
    let mut v: u32 = 0;
    let mut size = 4;
    RegGetValueW(
        HKEY_CURRENT_USER,
        w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
        w!("AppsUseLightTheme"),
        RRF_RT_REG_DWORD,
        null_mut(),
        (&mut v as *mut u32).cast(),
        &mut size,
    );
    v != 0
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    let handled = APP.with(|cell| {
        let Ok(mut borrow) = cell.try_borrow_mut() else {
            return false;
        };
        let Some(a) = borrow.as_mut() else {
            return false;
        };
        let x = ((lp as i16) as f32 / a.scale) as i32;
        let y = ((lp >> 16) as i16 as f32 / a.scale) as i32;
        match msg {
            WM_PAINT => paint::draw(a),
            WM_ERASEBKGND => {}
            WM_ACTIVATE if wp & 65535 == 0 => {
                a.cancel();
                ShowWindow(h, SW_HIDE);
            }
            WM_CLOSE => {
                ShowWindow(h, SW_HIDE);
            }
            WM_ACTIVATE if a.settings => {
                a.refresh_login();
                a.redraw();
                return false;
            }
            WM_SETTINGCHANGE => {
                if a.settings {
                    a.refresh_login();
                }
                a.light = a.prefs.light(theme());
                a.apply_theme()
            }
            WM_DISPLAYCHANGE | WM_POWERBROADCAST
                if msg == WM_DISPLAYCHANGE || wp == 18 || wp == 7 =>
            {
                a.retries = 0;
                KillTimer(h, 8);
                SetTimer(h, 2, 1400, None);
            }
            WM_TIMECHANGE => a.clock(),
            WM_TIMER => match wp {
                8 => {
                    KillTimer(h, 8);
                    if a.fade.is_some()
                        || a.drag.is_some()
                        || a.setting_drag.is_some()
                        || a.menu.is_some()
                        || a.edit.is_some()
                        || a.capture.is_some()
                    {
                        SetTimer(h, 8, 1200, None);
                    } else {
                        a.scan()
                    }
                }
                #[cfg(feature = "store")]
                store_login::PENDING => {
                    KillTimer(h, store_login::PENDING);
                    if a.settings && IsWindowVisible(h) != 0 {
                        a.refresh_login();
                        a.redraw();
                    }
                }
                9 => {
                    if IsWindowVisible(h) == 0 || !a.settings {
                        KillTimer(h, 9);
                    } else if a.tab == 0 {
                        let old = a.login;
                        a.refresh_login();
                        if old != a.login {
                            a.redraw();
                        }
                    }
                }
                7 => {
                    KillTimer(h, 7);
                    a.tray(NIM_ADD)
                }
                1 => a.clock(),
                2 => {
                    KillTimer(h, 2);
                    a.scan()
                }
                3 => {
                    KillTimer(h, 3);
                    a.tray(NIM_MODIFY);
                    if a.prefs.restore {
                        a.save()
                    }
                }
                4 => a.tick(),
                5 => a.hide_tick(),
                6 => a.unhook(false),
                _ => {}
            },
            hardware::MESSAGE => a.replies(),
            WM_HOTKEY => {
                if let Some(&(target, d)) = a.actions.get(wp.wrapping_sub(1)) {
                    a.shortcut(target, d)
                }
            }
            feedback::WHEEL => {
                let steps = crate::wheel_steps(&mut a.wheel_remainder, (wp >> 16) as i16);
                if steps != 0 {
                    a.shortcut(None, steps * a.prefs.step)
                }
            }
            TRAY => match lp as u32 {
                WM_MOUSEMOVE => a.hover(),
                WM_LBUTTONUP => {
                    a.cancel();
                    a.settings = false;
                    if a.tab == 4 {
                        a.tab = 0;
                    }
                    a.layout(true)
                }
                WM_RBUTTONUP => {
                    let menu = CreatePopupMenu();
                    for (i, label) in [
                        "Brightness",
                        "Settings",
                        "Refresh displays",
                        "Turn off displays",
                        "Quit Hikari",
                    ]
                    .iter()
                    .enumerate()
                    {
                        AppendMenuW(menu, MF_STRING, i + 1, wide(label).as_ptr());
                    }
                    let mut p = zeroed();
                    GetCursorPos(&mut p);
                    SetForegroundWindow(h);
                    let id = TrackPopupMenu(
                        menu,
                        TPM_RETURNCMD | TPM_RIGHTBUTTON,
                        p.x,
                        p.y,
                        0,
                        h,
                        null(),
                    );
                    DestroyMenu(menu);
                    a.replies();
                    PostMessageW(h, WM_NULL, 0, 0);
                    match id {
                        1 | 2 => {
                            a.cancel();
                            a.settings = id == 2;
                            a.layout(true)
                        }
                        3 => a.scan(),
                        4 => {
                            ShowWindow(h, SW_HIDE);
                            PostMessageW(h, WM_SYSCOMMAND, SC_MONITORPOWER as usize, 2);
                        }
                        5 => PostQuitMessage(0),
                        _ => {}
                    }
                }
                _ => {}
            },
            WM_LBUTTONDOWN => a.click(x, y),
            WM_MOUSEMOVE => {
                if let Some(row) = a.setting_drag {
                    a.preview(row, x)
                } else if let Some(i) = a.drag {
                    a.slider(i, x)
                }
            }
            WM_LBUTTONUP | WM_CAPTURECHANGED => {
                let setting = a.setting_drag.take().is_some();
                if setting {
                    a.commit_level()
                }
                if a.drag.take().is_some() || setting {
                    ReleaseCapture();
                    if a.rescan {
                        a.rescan = false;
                        a.scan()
                    }
                }
            }
            WM_MOUSEWHEEL if a.settings && a.edit.is_none() && a.capture.is_none() => {
                let mut pt = POINT {
                    x: lp as i16 as i32,
                    y: (lp >> 16) as i16 as i32,
                };
                ScreenToClient(h, &mut pt);
                let y = (pt.y as f32 / a.scale) as i32;
                a.scroll_option(y, ((wp >> 16) as i16).signum() as i32);
            }
            WM_KEYDOWN if a.menu.is_some() => a.menu_key(wp as u16),
            WM_MOUSEWHEEL if !a.settings => {
                let mut pt = POINT {
                    x: lp as i16 as i32,
                    y: (lp >> 16) as i16 as i32,
                };
                ScreenToClient(h, &mut pt);
                let row = (pt.y as f32 / a.scale) as i32 - 58;
                if row >= 0 && row < a.height() - 114 {
                    a.change(
                        a.offset + (row / 86) as usize,
                        ((wp >> 16) as i16).signum() as i32 * a.prefs.step,
                        a.linked,
                    )
                }
            }
            WM_KEYDOWN | WM_SYSKEYDOWN if a.capture.is_some() => a.record(wp as u32),
            WM_CHAR if a.edit.is_some() => a.rename(wp as u32),
            WM_KEYDOWN if a.edit.is_some() => {
                if wp == VK_ESCAPE as usize {
                    a.cancel()
                }
            }
            WM_KEYDOWN => match wp as u16 {
                VK_ESCAPE if a.settings && a.tab == 4 => a.back_to_general(),
                VK_ESCAPE => {
                    if a.settings {
                        a.cancel();
                        a.settings = false;
                        if a.tab == 4 {
                            a.tab = 0;
                        }
                        a.layout(false)
                    } else {
                        ShowWindow(h, SW_HIDE);
                    }
                }
                VK_TAB if !a.screens.is_empty() && !a.settings => {
                    a.focus = (a.focus + 1) % a.screens.len();
                    a.offset = a
                        .offset
                        .min(a.focus)
                        .max((a.focus + 1).saturating_sub(a.capacity));
                    a.redraw();
                }
                VK_LEFT | VK_DOWN if !a.settings => a.change(a.focus, -a.prefs.step, a.linked),
                VK_RIGHT | VK_UP if !a.settings => a.change(a.focus, a.prefs.step, a.linked),
                _ => {}
            },
            _ if msg == a.restart => {
                a.tray_attempts.set(0);
                a.tray(NIM_ADD)
            }
            _ => return false,
        }
        true
    });
    if handled {
        0
    } else {
        DefWindowProcW(h, msg, wp, lp)
    }
}
pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let demo = std::env::args().any(|s| s == "--demo");
        let background = std::env::args().any(|s| s == "--background");
        let class = if demo {
            w!("HikariPreview")
        } else {
            w!("HikariTray")
        };
        let lock = CreateMutexW(null(), 0, class);
        if !lock.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            let h = FindWindowW(class, null());
            if !background && !h.is_null() {
                PostMessageW(h, TRAY, 1, WM_LBUTTONUP as isize);
            }
            return;
        }
        #[cfg(feature = "store")]
        let _runtime = store_login::Runtime::init();
        let instance = GetModuleHandleW(null());
        let icon = paint::icon(instance);
        let wc = WNDCLASSW {
            hInstance: instance,
            lpszClassName: class,
            lpfnWndProc: Some(proc),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: icon,
            ..zeroed()
        };
        RegisterClassW(&wc);
        let h = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class,
            w!("Hikari"),
            WS_POPUP,
            0,
            0,
            WIDTH,
            202,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if h.is_null() {
            return;
        }
        let corner = 2u32;
        DwmSetWindowAttribute(h, 33, (&corner as *const u32).cast(), 4);
        let (tx, rx, worker) = hardware::start(h, demo);
        let ow = WNDCLASSW {
            hInstance: instance,
            lpszClassName: w!("HikariOsd"),
            lpfnWndProc: Some(feedback::popup),
            ..zeroed()
        };
        RegisterClassW(&ow);
        let osd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT,
            ow.lpszClassName,
            w!("Brightness"),
            WS_POPUP,
            0,
            0,
            292,
            68,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        DwmSetWindowAttribute(osd, 33, (&corner as *const u32).cast(), 4);
        let mut prefs = if demo {
            Prefs::default()
        } else {
            std::fs::read(file())
                .ok()
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default()
        };
        prefs.validate();
        let light = prefs.light(theme());
        let mut a = App {
            menu: None,
            setting_drag: None,
            tab: 0,
            selected: 0,
            capture: None,
            edit: None,
            actions: vec![],
            seen: Default::default(),
            retries: 0,
            accent: 0xffbc67,

            fade: None,
            osd,

            hook: null_mut(),
            wheel_remainder: 0,
            overlay_until: None,
            h,
            icon,
            restart: RegisterWindowMessageW(w!("TaskbarCreated")),
            scale: 1.,
            work: zeroed(),
            light,
            demo,
            tx: tx.clone(),
            rx,
            screens: vec![],
            scanning: false,
            rescan: false,
            settings: false,
            drag: None,
            focus: 0,
            offset: 0,
            capacity: 6,
            linked: prefs.linked,
            hotkeys: prefs.hotkeys,
            login: State::Off,
            #[cfg(feature = "store")]
            startup_task: store_login::Task::default(),
            tray_attempts: std::cell::Cell::new(0),
            schedule: prefs.schedule,
            times: prefs.times,
            levels: prefs.levels,
            prefs,
            last: None,
            error: String::new(),
        };
        a.apply_theme();
        a.tray(NIM_ADD);
        a.scan();
        if !background {
            a.layout(true)
        }
        APP.with(|c| *c.borrow_mut() = Some(a));
        let mut msg = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        APP.with(|c| {
            if let Some(mut a) = c.borrow_mut().take() {
                a.save();
                a.unhook(true);
                DestroyWindow(a.osd);
                a.tray(NIM_DELETE);
            }
        });
        let _ = tx.send(Request::Stop);
        DestroyWindow(h);
        DestroyIcon(icon);
        let _ = worker.join();
        CloseHandle(lock);
    }
}
