#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod hardware;
mod prefs;
#[cfg(any(test, not(feature = "store")))]
mod startup;
#[cfg(windows)]
mod ui;

fn main() {
    #[cfg(windows)]
    ui::run();
}

fn hardware_value(p: u32, lo: u32, hi: u32) -> u32 {
    lo + (((hi - lo) as u64 * p.min(100) as u64 + 50) / 100) as u32
}
fn percent(value: u32, lo: u32, hi: u32) -> u32 {
    let span = (hi - lo) as u64;
    (((value.clamp(lo, hi) - lo) as u64 * 100 + span / 2) / span) as u32
}
fn adjust(levels: &mut [u32], index: usize, linked: bool, delta: i32) {
    for (i, v) in levels.iter_mut().enumerate() {
        if linked || i == index {
            *v = (*v as i32 + delta).clamp(0, 100) as u32
        }
    }
}
fn period(now: u32, day: u32, night: u32) -> usize {
    if (now + 1440 - day) % 1440 < (night + 1440 - day) % 1440 {
        0
    } else {
        1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranges() {
        for p in 0..=100 {
            assert_eq!(percent(hardware_value(p, 20, 270), 20, 270), p)
        }
        assert_eq!(percent(0, 10, 20), 0);
        assert_eq!(hardware_value(100, 1, u32::MAX), u32::MAX);
    }
    #[test]
    fn wheel() {
        let mut l = [99, 15];
        adjust(&mut l, 1, false, -20);
        assert_eq!(l, [99, 0]);
        adjust(&mut l, 0, true, 5);
        assert_eq!(l, [100, 5]);
    }
    #[test]
    fn schedule() {
        for (time, p) in [(0, 1), (419, 1), (420, 0), (1199, 0), (1200, 1), (1439, 1)] {
            assert_eq!(period(time, 420, 1200), p)
        }
        assert_eq!(period(10, 1200, 420), 0);
    }
}

// Windows can split one wheel notch across several messages or combine notches.
fn wheel_steps(remainder: &mut i32, delta: i16) -> i32 {
    let total = *remainder + i32::from(delta);
    *remainder = total % 120;
    total / 120
}
fn display_name(description: String, position: usize) -> String {
    if description.is_empty() || description.starts_with("Generic") {
        format!("Display {position}")
    } else {
        description
    }
}
#[test]
fn high_resolution_scroll() {
    let mut r = 0;
    assert_eq!(
        [30, 30, 30, 30, 240, -360].map(|v| wheel_steps(&mut r, v)),
        [0, 0, 0, 1, 2, -3]
    );
    assert_eq!(
        [-60, 60, -60, -60].map(|v| wheel_steps(&mut r, v)),
        [0, 0, 0, -1]
    );
}
#[test]
fn fallback_numbering() {
    assert_eq!(display_name("Generic PnP Monitor".into(), 3), "Display 3");
    assert_eq!(display_name("MSI MP223 E2".into(), 3), "MSI MP223 E2");
}
