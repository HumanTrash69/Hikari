use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Key(pub u32, pub u32);
#[derive(Serialize, Deserialize, Clone)]
pub struct Display {
    pub alias: String,
    pub low: u32,
    pub high: u32,
    pub remembered: Option<u32>,
    pub keys: [Key; 2],
}
impl Default for Display {
    fn default() -> Self {
        Self {
            alias: String::new(),
            low: 0,
            high: 100,
            remembered: None,
            keys: [Key::default(); 2],
        }
    }
}
impl Display {
    pub fn limit(&self, v: u32) -> u32 {
        v.clamp(
            self.low.min(99),
            self.high.clamp(1, 100).max(self.low.min(99) + 1),
        )
    }
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Prefs {
    pub linked: bool,
    pub hotkeys: bool,
    pub schedule: bool,
    pub times: [u32; 2],
    pub levels: [u32; 2],
    pub theme: usize,
    pub order: Vec<String>,
    pub screens: BTreeMap<String, Display>,
    pub global: [Key; 2],
    pub separate: bool,
    pub restore: bool,
    pub wheel: bool,
    pub osd: bool,
    pub fade: bool,
    pub step: i32,
}
impl Default for Prefs {
    fn default() -> Self {
        Self {
            linked: false,
            hotkeys: true,
            schedule: false,
            times: [420, 1200],
            levels: [75, 30],
            theme: 0,
            order: vec![],
            screens: BTreeMap::new(),
            global: [Key(3, 38), Key(3, 40)],
            separate: false,
            restore: false,
            wheel: true,
            osd: true,
            fade: true,
            step: 5,
        }
    }
}
impl Prefs {
    pub fn validate(&mut self) {
        self.step = self.step.clamp(1, 25);
        if self.theme > 2 {
            self.theme = 0;
        }
        if self.times[0] == self.times[1] || self.times.iter().any(|&t| t >= 1440) {
            self.times = Self::default().times;
            self.schedule = false;
        }
        self.levels = self.levels.map(|v| v.min(100));
    }

    pub fn light(&self, system: bool) -> bool {
        match self.theme {
            1 => true,
            2 => false,
            _ => system,
        }
    }

    pub fn add(&mut self, id: &str) {
        if !self.order.iter().any(|s| s == id) {
            self.order.push(id.into());
        }
        let d = self.screens.entry(id.into()).or_default();
        d.low = d.low.min(99);
        d.high = d.high.clamp(d.low + 1, 100);
        self.step = self.step.clamp(1, 25);
    }
    pub fn rank(&self, id: &str) -> usize {
        self.order
            .iter()
            .position(|s| s == id)
            .unwrap_or(usize::MAX)
    }
    pub fn bindings(&self, ids: &[String]) -> Vec<(Key, Option<usize>, i32)> {
        let mut out = vec![];
        let mut push = |pair: [Key; 2], target| {
            for (key, delta) in pair.into_iter().zip([self.step, -self.step]) {
                if key.0 & 3 != 0 && key.1 > 0 {
                    out.push((key, target, delta));
                }
            }
        };
        if self.separate {
            for (i, id) in ids.iter().enumerate() {
                push(self.screens[id].keys, Some(i));
            }
        } else {
            push(self.global, None);
        }
        out
    }
}
pub fn fade_step(start: u32, end: u32, tick: u32) -> u32 {
    (start * (20 - tick) + end * tick + 10) / 20
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shortcuts_default_to_shared_controls_and_respect_opt_out() {
        let fresh = Prefs::default();
        assert!(fresh.hotkeys);
        assert_eq!(
            fresh.bindings(&[]),
            [(Key(3, 38), None, 5), (Key(3, 40), None, -5)]
        );
        let missing: Prefs = serde_json::from_str("{}").unwrap();
        assert!(missing.hotkeys);
        let saved: Prefs = serde_json::from_str(r#"{"hotkeys":false}"#).unwrap();
        assert!(!saved.hotkeys);
    }

    #[test]
    fn targets_follow_device() {
        let mut p = Prefs::default();
        p.add("laptop");
        p.add("desk");
        let mut ids = p.order.clone();
        assert_eq!(p.rank("desk"), 1);
        assert_eq!(p.bindings(&ids)[0], (Key(3, 38), None, 5));
        p.separate = true;
        p.screens.get_mut("desk").unwrap().keys[0] = Key(3, 38);
        assert_eq!(p.bindings(&ids), [(Key(3, 38), Some(1), 5)]);
        ids.reverse();
        assert_eq!(p.bindings(&ids)[0].1, Some(0));
        assert!(p.bindings(&ids[1..]).is_empty());
    }
    #[test]
    fn preferences_roundtrip() {
        let mut p = Prefs::default();
        p.add("desk");
        let d = p.screens.get_mut("desk").unwrap();
        d.low = 18;
        d.high = 85;
        d.remembered = Some(91);
        let q: Prefs = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        let d = &q.screens["desk"];
        assert_eq!(d.limit(d.remembered.unwrap()), 85);
        assert_eq!(d.limit(0), 18);
    }
    #[test]
    fn fade() {
        assert_eq!(fade_step(90, 30, 10), 60);
        assert_eq!(fade_step(0, 91, 20), 91);
        assert_eq!(fade_step(71, 0, 20), 0);
    }
}

#[test]
fn themes_and_migration() {
    let mut p: Prefs = serde_json::from_str(r#"{"step":8}"#).unwrap();
    assert_eq!(p.step, 8);
    assert!(p.light(true));
    assert!(!p.light(false));
    p.theme = 1;
    assert!(p.light(false));
    p.theme = 2;
    assert!(!p.light(true));
    let data = serde_json::to_string(&p).unwrap();
    assert_eq!(serde_json::from_str::<Prefs>(&data).unwrap().theme, 2);
}

#[test]
fn invalid_schedule_is_disabled() {
    let mut p: Prefs = serde_json::from_str(
        r#"{"schedule":true,"times":[1500,30],"levels":[999,30],"step":0,"theme":6}"#,
    )
    .unwrap();
    p.validate();
    assert!(!p.schedule);
    assert_eq!(p.times, [420, 1200]);
    assert_eq!(p.levels, [100, 30]);
    assert_eq!((p.step, p.theme), (1, 0));
}

#[test]
fn preferences_keep_schedule_and_shortcut_mode() {
    let p = Prefs {
        schedule: true,
        times: [90, 1000],
        levels: [20, 90],
        linked: true,
        hotkeys: true,
        ..Prefs::default()
    };
    let mut q: Prefs = serde_json::from_slice(&serde_json::to_vec(&p).unwrap()).unwrap();
    q.validate();
    assert!(q.schedule && q.hotkeys && q.linked);
    assert_eq!((q.times, q.levels), (p.times, p.levels));
}
