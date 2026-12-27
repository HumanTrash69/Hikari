use super::*;
const OVERLAY_HOLD: std::time::Duration = std::time::Duration::from_secs(2);
pub(super) const WHEEL: u32 = WM_APP + 4;
// Explorer sends hover notifications but no wheel events. Listen only while
// the pointer is over our icon, and pass every unrelated event through.
thread_local! {static HOVER:std::cell::Cell<Option<(HWND,RECT)>>=const{std::cell::Cell::new(None)};}
unsafe extern "system" fn wheel(code: i32, wp: usize, lp: isize) -> isize {
    if code == 0 && wp as u32 == WM_MOUSEWHEEL {
        let mouse = &*(lp as *const MSLLHOOKSTRUCT);
        if let Some((h, r)) = HOVER.get() {
            if PtInRect(&r, mouse.pt) != 0
                && PostMessageW(h, WHEEL, mouse.mouseData as usize, 0) != 0
            {
                return 1;
            }
        }
    }
    CallNextHookEx(null_mut(), code, wp, lp)
}
// Showing the window can synchronously trigger WM_PAINT while App is borrowed.
// Give the overlay a self-contained snapshot before making it visible.
#[derive(Default)]
pub(super) struct Frame {
    pub oscale: f32,
    pub light: bool,
    pub accent: u32,
    pub rows: Vec<(String, u32, bool)>,
}
thread_local! {static FRAME:RefCell<Frame>=RefCell::new(Frame::default());}
pub(super) unsafe extern "system" fn popup(h: HWND, m: u32, w: usize, l: isize) -> isize {
    if m == WM_NCHITTEST {
        return HTTRANSPARENT as isize;
    }
    if m == WM_PAINT {
        let mut ps = zeroed();
        let dc = BeginPaint(h, &mut ps);
        FRAME.with(|frame| paint::overlay(&frame.borrow(), dc));
        EndPaint(h, &ps);
        return 0;
    }
    DefWindowProcW(h, m, w, l)
}
impl App {
    pub(super) unsafe fn hover(&mut self) {
        if !self.prefs.wheel || !self.hook.is_null() {
            return;
        }
        let id = NOTIFYICONIDENTIFIER {
            cbSize: size_of::<NOTIFYICONIDENTIFIER>() as u32,
            hWnd: self.h,
            uID: 1,
            ..zeroed()
        };
        let mut r = zeroed();
        let mut pt = zeroed();
        GetCursorPos(&mut pt);
        if Shell_NotifyIconGetRect(&id, &mut r) < 0 || PtInRect(&r, pt) == 0 {
            return;
        }
        self.hook = SetWindowsHookExW(WH_MOUSE_LL, Some(wheel), GetModuleHandleW(null()), 0);
        if !self.hook.is_null() {
            HOVER.set(Some((self.h, r)));
            SetTimer(self.h, 6, 200, None);
        }
    }
    pub(super) unsafe fn unhook(&mut self, force: bool) {
        let mut pt = zeroed();
        GetCursorPos(&mut pt);
        if force || !self.prefs.wheel || HOVER.get().is_some_and(|(_, r)| PtInRect(&r, pt) == 0) {
            KillTimer(self.h, 6);
            HOVER.set(None);
            self.wheel_remainder = 0;
            if !self.hook.is_null() {
                UnhookWindowsHookEx(self.hook);
                self.hook = null_mut();
            }
        }
    }
    pub(super) unsafe fn shortcut(&mut self, target: Option<usize>, delta: i32) {
        if self.scanning || self.screens.is_empty() {
            return;
        }
        self.change(target.unwrap_or(0), delta, target.is_none());
        if !self.prefs.osd {
            return;
        }
        let rows = self
            .screens
            .iter()
            .enumerate()
            .map(|(i, s)| {
                (
                    s.name.clone(),
                    s.level,
                    target.is_none() || target == Some(i),
                )
            })
            .collect();
        let mut pt = zeroed();
        GetCursorPos(&mut pt);
        let m = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = zeroed();
        mi.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(m, &mut mi);
        let r = mi.rcWork;
        let (mut x, mut y) = (96, 96);
        GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
        let oscale = x.max(96) as f32 / 96.;
        FRAME.with(|f| {
            *f.borrow_mut() = Frame {
                oscale,
                light: self.light,
                accent: self.accent,
                rows,
            }
        });
        let w = (252. * oscale).round() as i32;
        let h = ((12 + 24 * self.screens.len()) as f32 * oscale).round() as i32;
        SetLayeredWindowAttributes(self.osd, 0, 255, LWA_ALPHA);
        SetWindowPos(
            self.osd,
            HWND_TOPMOST,
            (r.left + r.right - w) / 2,
            r.bottom - h - 46,
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        InvalidateRect(self.osd, null(), 0);
        UpdateWindow(self.osd);
        self.overlay_until = Some(std::time::Instant::now() + OVERLAY_HOLD);
        SetTimer(self.h, 5, OVERLAY_HOLD.as_millis() as u32, None);
    }
    // A scan or failed write can change the reported levels during the hold.
    // Keep the original deadline and highlight when the display list is stable.
    pub(super) unsafe fn refresh_overlay(&self) {
        if self.overlay_until.is_none() {
            return;
        }
        FRAME.with(|frame| {
            for (row, screen) in frame.borrow_mut().rows.iter_mut().zip(&self.screens) {
                row.1 = screen.level;
            }
        });
        InvalidateRect(self.osd, null(), 0);
    }
    pub(super) unsafe fn dismiss(&mut self) {
        KillTimer(self.h, 5);
        self.overlay_until = None;
        ShowWindow(self.osd, SW_HIDE);
    }
    pub(super) unsafe fn hide_tick(&mut self) {
        let Some(until) = self.overlay_until else {
            return;
        };
        let now = std::time::Instant::now();
        if now < until {
            SetTimer(self.h, 5, (until - now).as_millis().max(10) as u32, None);
            return;
        }
        let elapsed = (now - until).as_millis();
        if elapsed >= 200 {
            self.dismiss();
            return;
        }
        SetLayeredWindowAttributes(self.osd, 0, (255 * (200 - elapsed) / 200) as u8, LWA_ALPHA);
        SetTimer(self.h, 5, 16, None);
    }
    pub(super) unsafe fn stop_fade(&mut self) {
        self.fade = None;
        KillTimer(self.h, 4);
    }
    pub(super) unsafe fn tick(&mut self) {
        if let Some((levels, end, tick)) = &mut self.fade {
            *tick += 1;
            let t = *tick;
            let values = levels
                .iter()
                .map(|v| crate::prefs::fade_step(*v, *end, t))
                .collect();
            self.update(values);
            if t == 20 {
                self.stop_fade();
            }
        }
    }
}
