#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum State {
    Off,
    Enabled,
    Disabled,
    OtherCopy,
    Registered,
    Unknown,
}

pub fn command(path: &str) -> String {
    format!("\"{path}\" --background")
}

impl State {
    pub fn checked(self) -> bool {
        matches!(self, Self::Enabled | Self::Registered)
    }
}

// Explorer owns StartupApproved. Unknown or unreadable flags do not erase a
// verified Run entry. Never modify the user's Windows approval decision.
pub fn status(path: &str, run: Option<&str>, approval: Option<&[u8]>) -> State {
    let Some(value) = run else { return State::Off };
    let value = value.trim();
    let Some(exe) = value.strip_suffix("--background").map(str::trim_end) else {
        return State::Unknown;
    };
    let exe = exe
        .strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .unwrap_or(exe);
    if exe.is_empty() || exe.contains('"') {
        return State::Unknown;
    }
    if !exe.eq_ignore_ascii_case(path) {
        return if exe
            .rsplit(['\\', '/'])
            .next()
            .is_some_and(|n| n.eq_ignore_ascii_case("Hikari.exe"))
        {
            State::OtherCopy
        } else {
            State::Unknown
        };
    }
    match approval {
        None | Some([2 | 6, 0, 0, 0, ..]) => State::Enabled,
        Some([1 | 3 | 5 | 7, 0, 0, 0, ..]) => State::Disabled,
        _ => State::Registered,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registration_and_approval() {
        let path = r"C:\My Apps\Hikari.exe";
        let cmd = command(path);
        assert_eq!(cmd, r#""C:\My Apps\Hikari.exe" --background"#);
        assert_eq!(status(path, None, None), State::Off);
        assert_eq!(status(path, Some(&cmd), None), State::Enabled);
        for flag in [2, 6] {
            assert_eq!(
                status(path, Some(&cmd), Some(&[flag, 0, 0, 0])),
                State::Enabled
            )
        }
        for flag in [1, 3, 5, 7] {
            assert_eq!(
                status(path, Some(&cmd), Some(&[flag, 0, 0, 0, 1, 2])),
                State::Disabled
            )
        }
        assert_eq!(status(path, Some(&cmd), Some(&[99])), State::Registered);
    }
    #[test]
    fn moved_executable() {
        let cmd = command(r"C:\Apps\Hikari.exe");
        assert_eq!(
            status(r"c:\apps\hikari.exe", Some(&cmd), None),
            State::Enabled
        );
        assert_eq!(
            status(r"D:\Apps\Hikari.exe", Some(&cmd), None),
            State::OtherCopy
        );
        assert_eq!(
            status("Hikari.exe", Some("another app"), None),
            State::Unknown
        );
    }
}

#[test]
fn unknown_approval_keeps_switch_operable() {
    let path = "Hikari.exe";
    let cmd = command(path);
    for data in [&[][..], &[0; 12], &[99; 12]] {
        let state = status(path, Some(&cmd), Some(data));
        assert_eq!(state, State::Registered);
        assert!(state.checked());
        assert!(!status(path, None, Some(data)).checked());
    }
    assert!(!status(path, Some(&cmd), Some(&[3, 0, 0, 0])).checked());
    assert!(status(path, Some("  Hikari.exe   --background  "), None).checked());
}
