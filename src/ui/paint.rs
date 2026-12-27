use super::*;
pub(super) unsafe fn icon(instance: HINSTANCE) -> HICON {
    // Win32 MAKEINTRESOURCEW(1) refers to the icon group in build.rs.
    LoadImageW(
        instance,
        std::ptr::without_provenance(1),
        IMAGE_ICON,
        GetSystemMetrics(SM_CXSMICON),
        GetSystemMetrics(SM_CYSMICON),
        0,
    )
}
unsafe fn github(canvas: &Canvas, fg: u32, bg: u32) {
    let mut pixels = [0u32; 4096];
    for (pixel, &v) in pixels.iter_mut().zip(include_bytes!("github.gray")) {
        for bit in [0, 8, 16] {
            let blend =
                (((fg >> bit) & 255) * (255 - v as u32) + ((bg >> bit) & 255) * v as u32) / 255;
            *pixel |= blend << bit;
        }
    }
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: 64,
        biHeight: -64,
        biPlanes: 1,
        biBitCount: 32,
        ..zeroed()
    };
    StretchDIBits(
        canvas.dc,
        canvas.s(28),
        canvas.s(259),
        canvas.s(22),
        canvas.s(22),
        0,
        0,
        64,
        64,
        pixels.as_ptr().cast(),
        &info,
        DIB_RGB_COLORS,
        SRCCOPY,
    );
}
fn rgb(c: u32) -> u32 {
    (c & 255) << 16 | (c & 0xff00) | (c >> 16)
}
struct Canvas {
    dc: HDC,
    k: f32,
}
impl Canvas {
    fn s(&self, n: i32) -> i32 {
        (n as f32 * self.k).round() as i32
    }
    unsafe fn rect(&self, x: i32, y: i32, w: i32, h: i32, r: i32, c: u32) {
        if w <= 0 {
            return;
        }
        let b = CreateSolidBrush(rgb(c));
        let prev = SelectObject(self.dc, b);
        let pen = SelectObject(self.dc, GetStockObject(NULL_PEN));
        RoundRect(
            self.dc,
            self.s(x),
            self.s(y),
            self.s(x + w) + 1,
            self.s(y + h) + 1,
            self.s(r * 2),
            self.s(r * 2),
        );
        SelectObject(self.dc, pen);
        SelectObject(self.dc, prev);
        DeleteObject(b);
    }
    unsafe fn line(&self, x: i32, y: i32, u: i32, v: i32, c: u32) {
        let pen = CreatePen(PS_SOLID, self.s(2), rgb(c));
        let prev = SelectObject(self.dc, pen);
        MoveToEx(self.dc, self.s(x), self.s(y), null_mut());
        LineTo(self.dc, self.s(u), self.s(v));
        SelectObject(self.dc, prev);
        DeleteObject(pen);
    }
    #[allow(clippy::too_many_arguments)] // GDI text position and style parameters
    unsafe fn text(
        &self,
        x: i32,
        y: i32,
        w: i32,
        size: i32,
        bold: bool,
        right: bool,
        c: u32,
        s: &str,
    ) {
        self.aligned(
            x,
            y,
            w,
            size,
            bold,
            if right { DT_RIGHT } else { DT_LEFT },
            c,
            s,
        );
    }
    #[allow(clippy::too_many_arguments)] // GDI text position and style parameters
    unsafe fn aligned(
        &self,
        x: i32,
        y: i32,
        w: i32,
        size: i32,
        bold: bool,
        align: u32,
        c: u32,
        s: &str,
    ) {
        let font = CreateFontW(
            -self.s(size),
            0,
            0,
            0,
            if bold { 600 } else { 400 },
            0,
            0,
            0,
            1,
            0,
            0,
            4,
            0,
            w!("Segoe UI"),
        );
        let prev = SelectObject(self.dc, font);
        SetBkMode(self.dc, TRANSPARENT as i32);
        SetTextColor(self.dc, rgb(c));
        let mut rect = RECT {
            left: self.s(x),
            top: self.s(y - 14),
            right: self.s(x + w),
            bottom: self.s(y + 14),
        };
        DrawTextW(
            self.dc,
            wide(s).as_ptr(),
            -1,
            &mut rect,
            DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS | align,
        );
        SelectObject(self.dc, prev);
        DeleteObject(font);
    }
    unsafe fn sun(&self, x: i32, y: i32, c: u32) {
        self.rect(x - 6, y - 6, 12, 12, 6, c);
        for (dx, dy) in [
            (0, 1),
            (1, 1),
            (1, 0),
            (1, -1),
            (0, -1),
            (-1, -1),
            (-1, 0),
            (-1, 1),
        ] {
            let r = if dx * dy == 0 { 9 } else { 6 };
            self.line(
                x + dx * r,
                y + dy * r,
                x + dx * (r + 3),
                y + dy * (r + 3),
                c,
            );
        }
    }
}
pub(super) unsafe fn draw(a: &App) {
    let mut ps = zeroed();
    let dc = BeginPaint(a.h, &mut ps);
    let (bg, card, fg, muted, track, accent) = if a.light {
        (0xf4f3ef, 0xffffff, 0x222329, 0x575961, 0xd9d9de, a.accent)
    } else {
        (0x191a1e, 0x24262b, 0xf5f5f6, 0xb2b5bf, 0x484a52, a.accent)
    };
    let h = a.height();
    let g = Canvas {
        dc: CreateCompatibleDC(dc),
        k: a.scale * 3.,
    };
    let bitmap = CreateCompatibleBitmap(dc, g.s(WIDTH), g.s(h));
    let prev = SelectObject(g.dc, bitmap);
    g.rect(0, 0, WIDTH, h, 0, bg);
    g.sun(31, 30, accent);
    let toggle = |x: i32, y: i32, on: bool| {
        g.rect(x, y - 10, 38, 20, 10, if on { accent } else { track });
        g.rect(
            x + if on { 21 } else { 3 },
            y - 7,
            14,
            14,
            7,
            if on { bg } else { fg },
        );
    };
    if a.settings {
        g.line(322, 24, 334, 36, muted);
        g.line(334, 24, 322, 36, muted);

        if a.tab != 4 {
            g.rect(12, 58, 340, 36, 9, card);
            g.rect(15 + 84 * a.tab as i32, 61, 82, 30, 7, track);
            g.rect(44 + 84 * a.tab as i32, 89, 24, 2, 1, accent);
            if a.tab == 0 {
                g.line(71, 411, 76, 416, accent);
                g.line(76, 416, 71, 421, accent);
            }
        } else {
            g.line(28, 71, 22, 77, accent);
            g.line(22, 77, 28, 83, accent);
            g.line(22, 77, 36, 77, accent);
        }
        if a.tab == 4 {
            g.rect(12, 104, 340, 132, 10, card);
            g.sun(182, 133, accent);
            g.rect(12, 246, 340, 48, 9, card);
            github(&g, fg, card);
            g.line(317, 275, 327, 265, accent);
            g.line(317, 265, 327, 265, accent);
            g.line(327, 265, 327, 275, accent);
            g.rect(12, 304, 340, 84, 9, card);
        }
        for (i, row) in a.rows().iter().enumerate() {
            let y = a.row_y(i);
            g.rect(12, y - 22, 340, 44, 8, card);
            match row {
                options::Row::Switch(_, on) => toggle(295, y, *on),
                options::Row::Value(_, _) if a.tab == 0 && i == 4 => {
                    for (cx, enabled) in [(217, a.prefs.step > 1), (317, a.prefs.step < 25)] {
                        let color = if enabled { fg } else { muted };
                        g.rect(
                            cx - 15,
                            y - 15,
                            30,
                            30,
                            6,
                            if a.light { 0xf0f1f4 } else { 0x34363e },
                        );
                        g.line(cx - 5, y, cx + 5, y, color);
                        if cx == 317 {
                            g.line(cx, y - 5, cx, y + 5, color);
                        }
                    }
                }
                options::Row::Value(_, _) => {
                    let field = |x, w| {
                        g.rect(
                            x,
                            y - 15,
                            w,
                            30,
                            6,
                            if a.light { 0xf0f1f4 } else { 0x34363e },
                        );
                        let cx = x + w - 14;
                        g.line(cx - 4, y - 2, cx, y + 2, muted);
                        g.line(cx, y + 2, cx + 4, y - 2, muted);
                    };
                    if a.tab == 3 {
                        field(184, 63);
                        field(269, 63)
                    } else if a.tab == 0 || i == 2 && a.tab == 2 {
                        field(201, 131)
                    } else {
                        field(112, 220)
                    }
                }
                options::Row::Level(_, v) => {
                    let width = (*v as i32 * 160 + 50) / 100;
                    g.rect(125, y - 2, 160, 4, 2, track);
                    g.rect(125, y - 2, width, 4, 2, accent);
                    g.rect(117 + width, y - 8, 16, 16, 8, fg);
                    g.rect(120 + width, y - 5, 10, 10, 5, accent);
                }
                options::Row::Action(_, _) => {}
            }
        }
    } else {
        for (y, x) in [(24, 330), (30, 322), (36, 332)] {
            g.line(318, y, 337, y, muted);
            g.rect(x - 2, y - 2, 5, 5, 2, fg);
        }
        let mut prev = (290, 30);
        for i in 1..=27 {
            let t = i as f32 * 0.2;
            let next = (
                282 + (8. * t.cos()).round() as i32,
                30 + (8. * t.sin()).round() as i32,
            );
            g.line(prev.0, prev.1, next.0, next.1, muted);
            prev = next;
        }
        g.line(288, 18, 288, 24, muted);
        g.line(282, 24, 288, 24, muted);
        for (i, s) in a.screens.iter().skip(a.offset).take(a.capacity).enumerate() {
            let y = 60 + i as i32 * 86;
            g.rect(12, y, 340, 80, 10, card);
            let c = if i + a.offset == a.focus {
                accent
            } else {
                muted
            };
            g.rect(26, y + 17, 19, 13, 3, c);
            g.rect(28, y + 19, 15, 9, 1, card);
            if s.internal {
                g.rect(24, y + 31, 23, 2, 1, c)
            } else {
                g.rect(34, y + 29, 3, 4, 1, c);
                g.rect(30, y + 33, 11, 2, 1, c)
            }
            let pos = 26 + (s.level as i32 * 312 + 50) / 100;
            g.rect(26, y + 54, 312, 5, 3, track);
            g.rect(26, y + 54, pos - 26, 5, 3, accent);
            g.rect(pos - 10, y + 46, 20, 20, 10, bg);
            g.rect(pos - 8, y + 48, 16, 16, 8, fg);
            g.rect(pos - 5, y + 51, 10, 10, 5, accent);
        }
        if a.screens.len() > 1 {
            toggle(18, h - 28, a.linked)
        }
    }
    let out = Canvas {
        dc: CreateCompatibleDC(dc),
        k: a.scale,
    };
    let buffer = CreateCompatibleBitmap(dc, out.s(WIDTH), out.s(h));
    let old = SelectObject(out.dc, buffer);
    SetStretchBltMode(out.dc, HALFTONE);
    SetBrushOrgEx(out.dc, 0, 0, null_mut());
    StretchBlt(
        out.dc,
        0,
        0,
        out.s(WIDTH),
        out.s(h),
        g.dc,
        0,
        0,
        g.s(WIDTH),
        g.s(h),
        SRCCOPY,
    );
    let t = |x, y, w, size, bold, c, s: &str| out.text(x, y, w, size, bold, false, c, s);
    t(
        54,
        29,
        198,
        19,
        true,
        fg,
        if a.settings && a.tab == 4 {
            "About"
        } else if a.settings {
            "Settings"
        } else {
            "Hikari"
        },
    );
    if a.demo {
        t(151, 30, 92, 12, true, accent, "PREVIEW")
    }
    if a.settings {
        if a.tab == 4 {
            t(45, 77, 182, 14, true, accent, "Back to settings");
        } else {
            for (i, name) in ["General", "Keys", "Displays", "Schedule"]
                .iter()
                .enumerate()
            {
                out.aligned(
                    14 + i as i32 * 84,
                    75,
                    84,
                    13,
                    true,
                    DT_CENTER,
                    if a.tab == i { fg } else { muted },
                    name,
                );
            }
        }
        if a.tab == 4 {
            let center = |y, size, bold, color, text: &str| {
                out.aligned(16, y, 332, size, bold, DT_CENTER, color, text)
            };
            center(165, 22, true, fg, "Hikari");
            center(190, 13, false, muted, "Brightness control for Windows");
            center(
                213,
                13,
                true,
                accent,
                concat!("Version ", env!("CARGO_PKG_VERSION"), "   /   x64"),
            );
            t(62, 270, 245, 14, true, fg, "HumanTrash69/Hikari");
            t(26, 325, 305, 14, true, fg, "How it works");
            t(
                26,
                347,
                311,
                13,
                false,
                muted,
                "WMI for laptop screens, DDC/CI for monitors",
            );
            t(
                26,
                368,
                310,
                13,
                false,
                muted,
                "Built with Rust and the Windows API",
            );
        }
        for (i, row) in a.rows().iter().enumerate() {
            let y = a.row_y(i);
            match row {
                options::Row::Switch(name, _)
                    if a.tab == 0 && i == 0 && a.login_hint().is_some() =>
                {
                    t(25, y - 8, 250, 14, true, fg, name);
                    t(
                        25,
                        y + 9,
                        263,
                        12,
                        false,
                        accent,
                        a.login_hint().unwrap_or_default(),
                    );
                }
                options::Row::Switch(name, _) if a.tab == 0 && i == 1 => {
                    t(25, y - 8, 260, 14, true, fg, name);
                    t(
                        25,
                        y + 8,
                        265,
                        12,
                        false,
                        muted,
                        "Use the wheel to adjust all displays",
                    );
                }
                options::Row::Switch(name, _) if a.tab == 0 && i == 3 => {
                    t(25, y - 8, 250, 14, true, fg, name);
                    t(
                        25,
                        y + 9,
                        260,
                        12,
                        false,
                        muted,
                        if a.schedule {
                            "Daily schedule takes priority"
                        } else {
                            "Reapply last levels when Hikari starts"
                        },
                    );
                }
                options::Row::Switch(name, _) => t(25, y, 250, 14, true, fg, name),
                options::Row::Value(name, v) if a.tab == 0 && i == 4 => {
                    t(25, y, 164, 14, true, fg, name);
                    out.aligned(232, y, 70, 14, true, DT_CENTER, accent, v);
                }
                options::Row::Value(name, v) => {
                    t(
                        25,
                        y,
                        if a.tab == 0 { 164 } else { 135 },
                        14,
                        true,
                        fg,
                        name,
                    );
                    if a.tab == 3 {
                        t(199, y, 30, 14, true, accent, &v[..2]);
                        t(256, y, 12, 14, true, muted, ":");
                        t(284, y, 30, 14, true, accent, &v[3..]);
                    } else if a.tab == 0 || i == 2 && a.tab == 2 {
                        t(214, y, 88, 14, true, accent, v)
                    } else {
                        t(122, y, 182, 13, true, accent, v)
                    }
                }
                options::Row::Level(name, v) => {
                    t(25, y, 98, 14, true, fg, name);
                    out.text(293, y, 43, 13, true, true, accent, &format!("{v}%"))
                }
                options::Row::Action(name, v) => {
                    t(25, y, 105, 14, true, fg, name);
                    out.text(132, y, 202, 14, true, true, accent, v)
                }
            }
        }
        let hint = if !a.error.is_empty() {
            &a.error
        } else if a.capture.is_some() {
            "Esc cancels   /   Backspace clears"
        } else if a.edit.is_some() {
            "Type a name and press Enter. Blank resets."
        } else {
            [
                "",
                "Click Brighter or Dimmer to assign keys",
                "Drag a slider or scroll for 1% adjustments",
                "24-hour local time   /   All displays",
                "",
            ][a.tab]
        };
        if a.tab == 0 {
            t(22, 416, 48, 14, true, accent, "About");
        }
        t(
            if a.tab == 0 { 94 } else { 20 },
            415,
            if a.tab == 0 { 256 } else { 330 },
            13,
            false,
            if a.error.is_empty() { muted } else { accent },
            hint,
        );
    } else {
        if a.screens.is_empty() {
            t(
                22,
                89,
                320,
                15,
                true,
                fg,
                if a.scanning {
                    "Finding displays…"
                } else {
                    "No controllable displays"
                },
            );
            t(
                22,
                117,
                326,
                13,
                false,
                muted,
                if a.scanning {
                    "Checking brightness support"
                } else {
                    "Enable DDC/CI on your monitor, then refresh."
                },
            );
        }
        for (i, s) in a.screens.iter().skip(a.offset).take(a.capacity).enumerate() {
            let y = 85 + i as i32 * 86;
            t(56, y, 216, 15, true, fg, &s.name);
            out.text(271, y, 67, 16, true, true, accent, &format!("{}%", s.level));
        }
        if a.screens.len() > 1 {
            t(66, h - 28, 136, 14, false, fg, "Link displays")
        }
        let status = if !a.error.is_empty() {
            a.error.clone()
        } else if a.scanning {
            "Refreshing…".into()
        } else if a.screens.len() > a.capacity {
            "▲ Prev       Next ▼".into()
        } else if a.schedule {
            "Schedule on".into()
        } else {
            format!(
                "{} display{}",
                a.screens.len(),
                if a.screens.len() == 1 { "" } else { "s" }
            )
        };
        out.text(
            166,
            h - 28,
            178,
            12,
            false,
            true,
            if a.error.is_empty() { muted } else { accent },
            &status,
        );
    }

    if let Some(m) = &a.menu {
        let x = m.left();
        let y = m.top;
        let w = m.width;
        let h = m.height();
        let cell = w / m.cols;
        out.rect(x - 3, y - 2, w + 6, h + 6, 10, bg);
        out.rect(x - 1, y - 1, w + 2, h + 2, 9, track);
        out.rect(x, y, w, h, 8, if a.light { 0xffffff } else { 0x2e3038 });
        for (i, item) in m
            .items
            .iter()
            .enumerate()
            .skip(m.offset)
            .take(6 * m.cols as usize)
        {
            let n = (i - m.offset) as i32;
            let cx = x + n % m.cols * cell;
            let cy = y + 21 + n / m.cols * 32;
            let selected = i == m.current;
            let span = cell - if m.scrolls() { 27 } else { 0 };
            if selected {
                out.rect(
                    cx + 4,
                    cy - 15,
                    span - 8,
                    30,
                    6,
                    if a.light { 0xffebd5 } else { 0x534335 },
                );
            }
            if m.cols == 1 {
                t(
                    cx + 14,
                    cy,
                    span - 41,
                    14,
                    selected,
                    if selected { accent } else { fg },
                    item,
                );
                if selected {
                    out.line(cx + span - 24, cy, cx + span - 21, cy + 3, accent);
                    out.line(cx + span - 21, cy + 3, cx + span - 15, cy - 4, accent);
                }
            } else {
                let width = item.len() as i32 * 8;
                t(
                    cx + (cell - width) / 2,
                    cy,
                    cell - 8,
                    13,
                    selected,
                    if selected { accent } else { fg },
                    item,
                );
            }
        }
        if m.scrolls() {
            for (yy, d) in [(y + 22, -1), (y + h - 22, 1)] {
                out.line(x + w - 19, yy, x + w - 15, yy + d * 4, muted);
                out.line(x + w - 15, yy + d * 4, x + w - 11, yy, muted);
            }
        }
    }
    BitBlt(dc, 0, 0, out.s(WIDTH), out.s(h), out.dc, 0, 0, SRCCOPY);
    for (canvas, original, bmp) in [(g, prev, bitmap), (out, old, buffer)] {
        SelectObject(canvas.dc, original);
        DeleteObject(bmp);
        DeleteDC(canvas.dc);
    }
    EndPaint(a.h, &ps);
}
pub(super) unsafe fn overlay(a: &feedback::Frame, dc: HDC) {
    let g = Canvas {
        dc: CreateCompatibleDC(dc),
        k: a.oscale,
    };
    let height = 12 + 24 * a.rows.len() as i32;
    let bmp = CreateCompatibleBitmap(dc, g.s(252), g.s(height));
    let old = SelectObject(g.dc, bmp);
    let (bg, fg, accent, track, muted) = if a.light {
        (0xffffff, 0x222329, a.accent, 0xd9d9de, 0x666970)
    } else {
        (0x24262b, 0xffffff, a.accent, 0x484a52, 0xb3b5bc)
    };
    g.rect(0, 0, 252, height, 0, bg);
    for (i, (name, level, active)) in a.rows.iter().enumerate() {
        let y = 18 + 24 * i as i32;
        let color = if *active { accent } else { muted };
        g.text(
            12,
            y,
            101,
            12,
            false,
            false,
            if *active { fg } else { muted },
            name,
        );
        g.rect(119, y - 2, 78, 4, 2, track);
        g.rect(119, y - 2, (78 * (*level as i32) + 50) / 100, 4, 2, color);
        g.text(198, y, 42, 13, true, true, color, &format!("{level}%"));
    }
    BitBlt(dc, 0, 0, g.s(252), g.s(height), g.dc, 0, 0, SRCCOPY);
    SelectObject(g.dc, old);
    DeleteObject(bmp);
    DeleteDC(g.dc);
}
