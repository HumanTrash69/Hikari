use super::*;
use crate::startup::{command, status, State};
const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const APPROVAL: *const u16 =
    w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");

unsafe fn read(key: *const u16, flags: u32) -> Result<Option<Vec<u8>>, ()> {
    let mut data = vec![0u8; 4096];
    let mut len = data.len() as u32;
    match RegGetValueW(
        HKEY_CURRENT_USER,
        key,
        w!("Hikari"),
        flags,
        null_mut(),
        data.as_mut_ptr().cast(),
        &mut len,
    ) {
        ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(None),
        ERROR_SUCCESS => {
            data.truncate(len as usize);
            Ok(Some(data))
        }
        _ => Err(()),
    }
}
unsafe fn inspect() -> Result<State, ()> {
    let path = std::env::current_exe().map_err(|_| ())?;
    let Some(bytes) = read(RUN, RRF_RT_REG_SZ)? else {
        return Ok(State::Off);
    };
    let units: Vec<_> = bytes
        .chunks_exact(2)
        .map(|v| u16::from_le_bytes([v[0], v[1]]))
        .collect();
    let value = String::from_utf16(&units).map_err(|_| ())?;
    // Query the approval bytes directly. Some Windows builds return a
    // different registry type, so a binary-only RegGetValue filter can fail.
    let approval = read(APPROVAL, RRF_RT_ANY | RRF_NOEXPAND).unwrap_or_else(|_| Some(Vec::new()));
    Ok(status(
        path.to_str().ok_or(())?,
        Some(value.trim_end_matches('\0')),
        approval.as_deref(),
    ))
}
impl App {
    pub(super) unsafe fn refresh_login(&mut self) {
        if !self.demo {
            self.login = inspect().unwrap_or(State::Unknown);
        }
    }
    pub(super) fn login_hint(&self) -> Option<&'static str> {
        match self.login {
            State::Disabled => Some("Off in Windows • Open Startup Apps"),
            State::Registered => Some("Registered • Check Windows for permission"),
            State::OtherCopy => Some("Different copy registered • Click to update"),
            State::Unknown => Some("Could not verify the startup command"),
            _ => None,
        }
    }
    pub(super) unsafe fn toggle_login(&mut self) {
        if self.demo {
            self.error = "Unavailable in preview mode".into();
            return;
        }
        self.refresh_login();
        let ok = match self.login {
            State::Enabled | State::Registered => {
                RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("Hikari")) == ERROR_SUCCESS
            }
            State::Disabled => true,
            State::Unknown => {
                self.error = "Check the Hikari entry in Startup Apps".into();
                return;
            }
            State::Off | State::OtherCopy => {
                let Ok(path) = std::env::current_exe() else {
                    self.error = "Could not locate Hikari.exe".into();
                    return;
                };
                let Some(path) = path.to_str() else {
                    self.error = "Unsupported path".into();
                    return;
                };
                let cmd = wide(&command(path));
                if cmd.len() > 260 {
                    self.error = "Move Hikari.exe to a shorter path".into();
                    return;
                }
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    RUN,
                    w!("Hikari"),
                    REG_SZ,
                    cmd.as_ptr().cast(),
                    (cmd.len() * 2) as u32,
                ) == ERROR_SUCCESS
            }
        };
        self.refresh_login();
        if !ok {
            self.error = "Unable to update sign-in settings".into();
            return;
        }
        if self.login == State::Disabled {
            ShowWindow(self.h, SW_HIDE);
            if ShellExecuteW(
                self.h,
                w!("open"),
                w!("ms-settings:startupapps"),
                null(),
                null(),
                SW_SHOWNORMAL,
            ) as isize
                <= 32
            {
                self.error = "Open Settings > Apps > Startup".into();
                self.layout(true);
            }
        }
    }
}
