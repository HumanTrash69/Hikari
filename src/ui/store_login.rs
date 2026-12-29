// Packaged Windows apps use the startup task declared in AppxManifest.xml.
// Never write a Run entry pointing into a versioned WindowsApps directory.
use super::*;
use windows::{
    core::{h, Result},
    ApplicationModel::{StartupTask, StartupTaskState as Status},
    Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_SINGLETHREADED},
};
use windows_future::{AsyncStatus, IAsyncOperation};

pub(super) const PENDING: usize = 10;
pub(super) struct Runtime;

impl Runtime {
    pub(super) fn init() -> Option<Self> {
        unsafe { RoInitialize(RO_INIT_SINGLETHREADED) }
            .ok()
            .map(|_| Self)
    }
}

impl Drop for Runtime {
    fn drop(&mut self) {
        unsafe { RoUninitialize() }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum State {
    Off,
    Pending,
    Known(Status),
    Unknown,
}

impl State {
    pub(super) fn checked(self) -> bool {
        matches!(self, Self::Known(Status::Enabled | Status::EnabledByPolicy))
    }
}

#[derive(Default)]
pub(super) struct Task {
    opening: Option<IAsyncOperation<StartupTask>>,
    task: Option<StartupTask>,
    enabling: Option<IAsyncOperation<Status>>,
}

impl Task {
    // Poll only in Settings. Waiting synchronously on the UI thread may deadlock
    // while Windows is processing a request for startup permission.
    fn poll(&mut self) -> Result<State> {
        if self.task.is_none() {
            let op = match self.opening.take() {
                Some(op) => op,
                None => StartupTask::GetAsync(h!("HikariStartup"))?,
            };
            if op.Status()? == AsyncStatus::Started {
                self.opening = Some(op);
                return Ok(State::Pending);
            }
            self.task = Some(op.GetResults()?);
        }
        if let Some(op) = self.enabling.take() {
            if op.Status()? == AsyncStatus::Started {
                self.enabling = Some(op);
                return Ok(State::Pending);
            }
            op.GetResults()?;
        }
        self.task.as_ref().unwrap().State().map(State::Known)
    }
}

impl App {
    pub(super) unsafe fn refresh_login(&mut self) {
        if self.demo {
            return;
        }
        self.login = self.startup_task.poll().unwrap_or_else(|_| {
            self.startup_task = Task::default();
            State::Unknown
        });
        if self.login == State::Pending {
            SetTimer(self.h, PENDING, 100, None);
        }
    }

    pub(super) fn login_hint(&self) -> Option<&'static str> {
        match self.login {
            State::Known(Status::DisabledByUser) => Some("Off in Windows • Open Startup Apps"),
            State::Known(Status::DisabledByPolicy | Status::EnabledByPolicy) => {
                Some("Managed by your organization")
            }
            State::Pending => Some("Checking Windows startup settings…"),
            State::Unknown => Some("Check Windows Startup Apps"),
            _ => None,
        }
    }

    pub(super) unsafe fn toggle_login(&mut self) {
        if self.demo {
            self.error = "Unavailable in preview mode".into();
            return;
        }
        self.refresh_login();
        let result = match (self.login, &self.startup_task.task) {
            (State::Known(Status::Enabled), Some(task)) => task.Disable(),
            (State::Known(Status::Disabled), Some(task)) => task
                .RequestEnableAsync()
                .map(|op| self.startup_task.enabling = Some(op)),
            (State::Known(Status::DisabledByUser) | State::Unknown, _) => {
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
                }
                return;
            }
            _ => return,
        };
        if result.is_err() {
            self.error = "Unable to update startup settings".into();
        }
        self.refresh_login();
    }
}
