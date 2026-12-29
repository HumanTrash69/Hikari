use super::*;
pub(super) enum Row {
    Switch(&'static str, bool),
    Value(&'static str, String),
    Level(&'static str, u32),
    Action(&'static str, String),
}
pub(super) fn label(k: Key) -> String {
    if k.1 == 0 {
        return "Set shortcut".into();
    }
    let mut s = String::new();
    for (bit, name) in [(2, "Ctrl + "), (1, "Alt + "), (4, "Shift + ")] {
        if k.0 & bit != 0 {
            s.push_str(name)
        }
    }
    s.push_str(&match k.1 {
        38 => "Up".into(),
        40 => "Down".into(),
        37 => "Left".into(),
        39 => "Right".into(),
        112..=123 => format!("F{}", k.1 - 111),
        _ => char::from_u32(k.1).unwrap_or('?').into(),
    });
    s
}
impl App {
    pub(super) unsafe fn back_to_general(&mut self) {
        self.tab = 0;
        self.error.clear();
        self.refresh_login();
        self.redraw();
    }
    pub(super) fn row_y(&self, i: usize) -> i32 {
        126 + 48 * i as i32
    }
    pub(super) fn rows(&self) -> Vec<Row> {
        use Row::*;
        let p = &self.prefs;
        let sel = self.screens.get(self.selected);
        let device = || Value("Display", sel.map_or("None".into(), |s| s.name.clone()));
        match self.tab {
            0 => vec![
                Switch("Launch at start-up", self.login.checked()),
                Switch("Scroll over tray icon", p.wheel),
                Switch("Brightness overlay", p.osd),
                Switch("Restore saved brightness", p.restore),
                Value("Brightness step", format!("{}%", p.step)),
                Value("Theme", THEMES[p.theme].into()),
            ],
            1 => {
                let mut r = vec![
                    Switch("Enable shortcuts", self.hotkeys),
                    Switch("Per-display shortcuts", p.separate),
                ];
                let keys = if p.separate {
                    r.push(device());
                    let Some(s) = sel else { return r };
                    p.screens[&s.id].keys
                } else {
                    r.push(Action("Target", "All displays".into()));
                    p.global
                };
                for (i, key) in keys.into_iter().enumerate() {
                    r.push(Action(
                        ["Brighter", "Dimmer"][i],
                        if self.capture == Some(i) {
                            "Press keys…".into()
                        } else {
                            label(key)
                        },
                    ))
                }
                r
            }
            2 => {
                let mut r = vec![device()];
                if let Some(s) = sel {
                    let d = &p.screens[&s.id];
                    r.extend([
                        Action(
                            "Rename",
                            self.edit
                                .as_ref()
                                .map_or(s.name.clone(), |s| format!("{s}|")),
                        ),
                        Value(
                            "Position",
                            format!("{} of {}", self.selected + 1, self.screens.len()),
                        ),
                        Level("Minimum", d.low),
                        Level("Maximum", d.high),
                    ]);
                }
                r
            }
            4 => Vec::new(),
            _ => {
                let mut r = vec![
                    Switch("Daily schedule", self.schedule),
                    Switch("Smooth transitions", p.fade),
                ];
                for i in 0..2 {
                    let t = self.times[i];
                    r.push(Value(
                        ["Day starts", "Night starts"][i],
                        format!("{:02}:{:02}", t / 60, t % 60),
                    ));
                    r.push(Level(["Day level", "Night level"][i], self.levels[i]));
                }
                r
            }
        }
    }
    pub(super) unsafe fn keys(&mut self, on: bool) -> bool {
        for i in 0..self.actions.len() {
            UnregisterHotKey(self.h, i as i32 + 1);
        }
        self.actions.clear();
        self.hotkeys = on;
        if !on || self.capture.is_some() {
            return true;
        }
        let ids = self
            .screens
            .iter()
            .map(|s| s.id.clone())
            .collect::<Vec<_>>();
        let mut ok = true;
        for (key, target, delta) in self.prefs.bindings(&ids) {
            let id = self.actions.len() as i32 + 1;
            if RegisterHotKey(self.h, id, key.0, key.1) == 0 {
                ok = false;
                self.error = format!("{} is already in use", label(key));
            } else {
                self.actions.push((target, delta));
            }
        }
        ok
    }
    pub(super) unsafe fn cancel(&mut self) {
        self.menu = None;
        self.edit = None;
        if self.capture.take().is_some() {
            self.keys(self.hotkeys);
        }
        self.redraw();
    }
    pub(super) unsafe fn record(&mut self, vk: u32) {
        if vk == 27 {
            self.cancel();
            return;
        }
        if matches!(vk, 16..=18) {
            return;
        }
        let mut key = Key(0, 0);
        if vk != 8 {
            let mut mods = 0;
            for (v, b) in [(VK_CONTROL, 2), (VK_MENU, 1), (VK_SHIFT, 4)] {
                if GetKeyState(v as i32) < 0 {
                    mods |= b
                }
            }
            if mods & 3 == 0 || !matches!(vk,37..=40|48..=57|65..=90|112..=123) {
                self.error = "Use Ctrl or Alt with a letter, digit, arrow or F-key".into();
                self.redraw();
                return;
            }
            key = Key(mods, vk);
        }
        let i = self.capture.take().unwrap();
        let old = self.prefs.clone();
        if self.prefs.separate {
            let id = &self.screens[self.selected].id;
            self.prefs.screens.get_mut(id).unwrap().keys[i] = key;
        } else {
            self.prefs.global[i] = key;
        }
        let mut all = if self.prefs.separate {
            self.prefs
                .screens
                .values()
                .flat_map(|s| s.keys)
                .collect::<Vec<_>>()
        } else {
            self.prefs.global.to_vec()
        };
        all.retain(|k| k.1 != 0);
        self.error.clear();
        let enabled = self.hotkeys;
        if key.1 != 0 && all.iter().filter(|k| **k == key).count() > 1 {
            self.error = "That shortcut is already assigned".into();
            self.prefs = old;
            self.keys(enabled);
        } else if !self.keys(true) {
            self.prefs = old;
            self.keys(enabled);
        } else {
            self.save();
        }
        self.redraw();
    }
    pub(super) unsafe fn rename(&mut self, c: u32) {
        if c == 13 {
            let name = self.edit.take().unwrap().trim().to_string();
            let s = &mut self.screens[self.selected];
            self.prefs.screens.get_mut(&s.id).unwrap().alias = name.clone();
            s.name = if name.is_empty() {
                s.original.clone()
            } else {
                name
            };
            self.save();
        } else if let Some(t) = self.edit.as_mut() {
            if c == 8 {
                t.pop();
            } else if let Some(c) = char::from_u32(c) {
                if !c.is_control() && t.chars().count() < 32 {
                    t.push(c)
                }
            }
        }
        self.redraw();
    }
    pub(super) unsafe fn option(&mut self, x: i32, y: i32) {
        self.cancel();
        self.error.clear();
        if y < 102 {
            if self.tab == 4 {
                if x < 181 {
                    self.back_to_general()
                }
                return;
            }
            self.tab = ((x - 12) / 85).clamp(0, 3) as usize;
            if self.tab == 0 {
                self.refresh_login();
            }
            // The Store startup query can dispatch a paint while the click is
            // still being handled. Request a fresh paint after it returns.
            self.redraw();
            return;
        }
        if self.tab == 0 && (397..436).contains(&y) && (12..112).contains(&x) {
            self.tab = 4;
            self.redraw();
            return;
        }
        let row = ((y - 102) / 48) as usize;

        match self.rows().get(row) {
            Some(Row::Value(..)) if self.tab == 0 && row == 4 => {
                match x {
                    198..=236 => self.adjust_step(-1),
                    298..=336 => self.adjust_step(1),
                    _ => {}
                }
                return;
            }
            Some(Row::Value(..)) => {
                self.open_menu(row, x);
                self.redraw();
                return;
            }
            Some(Row::Level(..)) => {
                if (117..=293).contains(&x) {
                    self.setting_drag = Some(row);
                    SetCapture(self.h);
                    self.preview(row, x);
                }
                return;
            }
            _ => {}
        }
        let p = &mut self.prefs;
        match (self.tab, row) {
            (0, 0) => self.toggle_login(),
            (4, 3) if (18..345).contains(&x) => {
                if ShellExecuteW(
                    self.h,
                    w!("open"),
                    wide(env!("CARGO_PKG_REPOSITORY")).as_ptr(),
                    null(),
                    null(),
                    SW_SHOWNORMAL,
                ) as isize
                    <= 32
                {
                    self.error = "Could not open GitHub".into()
                }
            }
            (0, 1) => p.wheel = !p.wheel,
            (0, 2) => p.osd = !p.osd,
            (0, 3) => p.restore = !p.restore,
            (1, 0) => {
                self.keys(!self.hotkeys);
            }
            (1, 1) => {
                p.separate = !p.separate;
                self.keys(self.hotkeys);
            }
            (1, 3..=4) if !p.separate || !self.screens.is_empty() => {
                self.capture = Some(row - 3);
                self.keys(self.hotkeys);
            }
            (2, 1) if !self.screens.is_empty() => self.edit = Some(String::new()),
            (3, 0) => {
                self.schedule = !self.schedule;
                self.last = None;
                self.stop_fade();
                self.clock()
            }
            (3, 1) => p.fade = !p.fade,
            _ => {}
        }
        self.save();
        self.redraw();
    }
    pub(super) unsafe fn preview(&mut self, row: usize, x: i32) {
        let v = (((x - 125).clamp(0, 160) * 100 + 80) / 160) as u32;
        self.set_level(row, v);
    }
    unsafe fn set_level(&mut self, row: usize, v: u32) {
        if self.tab == 2 {
            if let Some(s) = self.screens.get(self.selected) {
                let d = self.prefs.screens.get_mut(&s.id).unwrap();
                if row == 3 {
                    d.low = v.min(d.high - 1)
                } else {
                    d.high = v.max(d.low + 1)
                }
            }
        } else if self.tab == 3 {
            self.levels[(row - 3) / 2] = v
        }
        self.redraw();
    }
    pub(super) unsafe fn commit_level(&mut self) {
        if self.tab == 2 {
            self.change(self.selected, 0, false)
        } else if self.tab == 3 {
            self.last = None;
            self.clock()
        }
        self.save();
    }
    unsafe fn adjust_step(&mut self, delta: i32) {
        let next = (self.prefs.step + delta).clamp(1, 25);
        if next != self.prefs.step {
            self.prefs.step = next;
            self.keys(self.hotkeys);
            self.save();
            self.redraw();
        }
    }
    fn open_menu(&mut self, row: usize, x: i32) {
        let (items, current, cols, width) = match (self.tab, row) {
            (0, 5) => (
                THEMES.iter().map(|s| s.to_string()).collect(),
                self.prefs.theme,
                1,
                164,
            ),
            (1, 2) | (2, 0) => (
                self.screens
                    .iter()
                    .map(|s| s.name.clone())
                    .collect::<Vec<_>>(),
                self.selected,
                1,
                296,
            ),
            (2, 2) => (
                (1..=self.screens.len())
                    .map(|n| format!("Position {n}"))
                    .collect(),
                self.selected,
                1,
                164,
            ),
            (3, 2 | 4) => {
                let t = self.times[(row - 2) / 2] as usize;
                if x < 254 {
                    ((0..24).map(|v| format!("{v:02}")).collect(), t / 60, 6, 252)
                } else {
                    (
                        (0..4).map(|v| format!("{:02}", v * 15)).collect(),
                        t % 60 / 15,
                        1,
                        96,
                    )
                }
            }
            _ => return,
        };
        if items.is_empty() {
            return;
        }
        let mut m = Menu {
            row,
            items,
            current,
            cols,
            width,
            top: 0,
            offset: 0,
        };
        let center = self.row_y(row);
        m.top = if center + 22 + m.height() <= 437 {
            center + 22
        } else {
            center - 22 - m.height()
        };
        m.reveal();
        self.menu = Some(m);
    }
    pub(super) unsafe fn menu_click(&mut self, x: i32, y: i32) {
        let m = self.menu.as_mut().unwrap();
        let dx = x - m.left();
        let dy = y - m.top - 5;
        if dx < 0 || dx >= m.width || dy < 0 || dy >= m.height() - 10 {
            if (12..352).contains(&x) && (58..94).contains(&y) {
                // A click on a visible tab also dismisses the dropdown.
                self.option(x, y);
            } else {
                self.cancel();
            }
            return;
        }
        let index = (dy / 32 * m.cols + dx / (m.width / m.cols)) as usize + m.offset;
        if m.scrolls() && dx > m.width - 26 {
            m.move_by(if dy < 96 { -1 } else { 1 });
            self.redraw();
            return;
        }
        if index < m.items.len() {
            self.choose(index)
        }
    }
    pub(super) unsafe fn menu_key(&mut self, k: u16) {
        let m = self.menu.as_mut().unwrap();
        match k {
            VK_ESCAPE => self.cancel(),
            VK_RETURN | VK_SPACE => {
                let i = m.current;
                self.choose(i)
            }
            VK_UP => m.move_by(-m.cols),
            VK_DOWN => m.move_by(m.cols),
            VK_LEFT => m.move_by(-1),
            VK_RIGHT => m.move_by(1),
            _ => {}
        }
        self.redraw();
    }
    pub(super) unsafe fn scroll_option(&mut self, y: i32, dir: i32) {
        if let Some(m) = self.menu.as_mut() {
            m.move_by(-dir);
            self.redraw();
            return;
        }
        if y < 102 {
            return;
        }
        let row = ((y - 102) / 48) as usize;
        if self.tab == 0 && row == 4 {
            self.adjust_step(dir);
            return;
        }
        if let Some(Row::Level(_, v)) = self.rows().get(row) {
            self.set_level(row, (*v as i32 + dir).clamp(0, 100) as u32);
            self.commit_level();
        }
    }
    unsafe fn choose(&mut self, index: usize) {
        let m = self.menu.take().unwrap();
        match (self.tab, m.row) {
            (0, 5) => {
                self.prefs.theme = index;
                self.light = self.prefs.light(theme());
                self.apply_theme();
                InvalidateRect(self.osd, null(), 0);
            }
            (1, 2) | (2, 0) => self.selected = index,
            (2, 2) => {
                let i = self.selected;
                let screen = self.screens.remove(i);
                self.screens.insert(index, screen);
                let mut order = self.screens.iter().map(|s| s.id.clone());
                for id in &mut self.prefs.order {
                    if self.screens.iter().any(|s| s.id == *id) {
                        if let Some(next) = order.next() {
                            *id = next
                        }
                    }
                }
                self.selected = index;
                self.stop_fade();
                self.keys(self.hotkeys);
                self.tray(NIM_MODIFY);
            }
            (3, 2 | 4) => {
                let i = (m.row - 2) / 2;
                let old = self.times[i];
                let t = if m.cols == 6 {
                    index as u32 * 60 + old % 60
                } else {
                    old / 60 * 60 + index as u32 * 15
                };
                if t == self.times[1 - i] {
                    self.error = "Day and night must start at different times".into()
                } else {
                    self.times[i] = t;
                    self.last = None;
                    self.clock()
                }
            }
            _ => {}
        }
        self.save();
        self.redraw();
    }
}
const THEMES: [&str; 3] = ["System", "Light", "Dark"];
pub(super) struct Menu {
    pub row: usize,
    pub items: Vec<String>,
    pub current: usize,
    pub cols: i32,
    pub width: i32,
    pub top: i32,
    pub offset: usize,
}
impl Menu {
    pub fn left(&self) -> i32 {
        338 - self.width
    }
    pub fn height(&self) -> i32 {
        10 + 32 * (self.items.len() as i32 / self.cols).min(6)
    }
    pub fn scrolls(&self) -> bool {
        self.items.len() > 6 && self.cols == 1
    }
    fn reveal(&mut self) {
        if self.scrolls() {
            self.offset = self
                .offset
                .min(self.current)
                .max(self.current.saturating_sub(5));
        }
    }
    fn move_by(&mut self, d: i32) {
        self.current = (self.current as i32 + d).clamp(0, self.items.len() as i32 - 1) as usize;
        self.reveal();
    }
}
