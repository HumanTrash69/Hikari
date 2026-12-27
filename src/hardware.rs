use super::{hardware_value, percent};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    sync::mpsc::{self, Receiver, Sender},
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Devices::Display::*, Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*,
};
use wmi::{COMLibrary, WMIConnection};

pub const MESSAGE: u32 = WM_APP + 2;
#[derive(Clone)]
pub struct Screen {
    pub name: String,
    pub id: String,
    pub slot: usize,
    pub original: String,
    pub level: u32,
    pub internal: bool,
}
pub enum Request {
    Scan,
    Set(usize, u32),
    Stop,
}
pub enum Reply {
    Found(Vec<Screen>),
    Failed(usize, u32, u32),
}
enum Driver {
    Panel(String),
    External(HANDLE, u32, u32),
    Demo,
}
impl Drop for Driver {
    fn drop(&mut self) {
        if let Self::External(h, ..) = self {
            unsafe {
                DestroyPhysicalMonitor(*h);
            }
        }
    }
}
type Devices = Vec<(Screen, Driver)>;

// All physical handles belong to the worker. The callback runs synchronously.
unsafe extern "system" fn collect(m: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    let devices = &mut *(data as *mut Devices);
    let mut count = 0;
    if GetNumberOfPhysicalMonitorsFromHMONITOR(m, &mut count) == 0 || count == 0 {
        return 1;
    }
    let mut list = vec![std::mem::zeroed::<PHYSICAL_MONITOR>(); count as usize];
    if GetPhysicalMonitorsFromHMONITOR(m, count, list.as_mut_ptr()) == 0 {
        return 1;
    }
    let mut info: MONITORINFOEXW = std::mem::zeroed();
    info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    GetMonitorInfoW(m, &mut info.monitorInfo);
    for (index, item) in list.into_iter().enumerate() {
        let mut dev: DISPLAY_DEVICEW = std::mem::zeroed();
        dev.cb = std::mem::size_of::<DISPLAY_DEVICEW>() as u32;
        EnumDisplayDevicesW(info.szDevice.as_ptr(), index as u32, &mut dev, 1);
        let string = |s: &[u16]| {
            String::from_utf16_lossy(s)
                .trim_end_matches('\0')
                .to_string()
        };
        let mut id = string(&dev.DeviceID);
        if id.is_empty() {
            id = format!("{}-{}-{}", string(&info.szDevice), index, {
                let buf = item.szPhysicalMonitorDescription;
                string(&buf)
            });
        }

        let h = item.hPhysicalMonitor;
        let (mut lo, mut value, mut hi) = (0, 0, 0);
        if GetMonitorBrightness(h, &mut lo, &mut value, &mut hi) == 0 || lo >= hi {
            DestroyPhysicalMonitor(h);
            continue;
        }
        let buf = item.szPhysicalMonitorDescription;
        let description = String::from_utf16_lossy(&buf)
            .trim_end_matches('\0')
            .to_owned();
        let name = crate::display_name(description, devices.len() + 1);
        devices.push((
            Screen {
                id,
                slot: 0,
                original: String::new(),
                name,
                level: percent(value, lo, hi),
                internal: false,
            },
            Driver::External(h, lo, hi),
        ));
    }
    1
}
#[derive(Deserialize)]
#[serde(rename = "WmiMonitorBrightnessMethods")]
struct Method {
    #[serde(rename = "__PATH")]
    path: String,
    #[serde(rename = "InstanceName")]
    id: String,
}
#[derive(Deserialize)]
struct Panel {
    #[serde(rename = "InstanceName")]
    id: String,
    #[serde(rename = "CurrentBrightness")]
    level: u8,
}
#[derive(Serialize)]
struct Input {
    #[serde(rename = "Timeout")]
    timeout: u32,
    #[serde(rename = "Brightness")]
    brightness: u8,
}
#[derive(Deserialize)]
struct Output {
    #[serde(rename = "ReturnValue")]
    result: u32,
}
fn scan(wmi: Option<&WMIConnection>, demo: bool) -> Devices {
    if demo {
        return [
            ("Dell UltraSharp U2723QE", 76, false),
            ("LG UltraGear", 48, false),
            ("Built-in display", 32, true),
        ]
        .into_iter()
        .map(|(name, level, internal)| {
            (
                Screen {
                    id: name.into(),
                    slot: 0,
                    original: String::new(),
                    name: name.into(),
                    level,
                    internal,
                },
                Driver::Demo,
            )
        })
        .collect();
    }
    let mut devices = Devices::new();
    if let Some(db) = wmi {
        let methods = db
            .raw_query::<Method>("SELECT * FROM WmiMonitorBrightnessMethods WHERE Active=TRUE")
            .unwrap_or_default();
        for panel in db
            .raw_query::<Panel>("SELECT * FROM WmiMonitorBrightness WHERE Active=TRUE")
            .unwrap_or_default()
        {
            if let Some(method) = methods.iter().find(|m| m.id == panel.id) {
                devices.push((
                    Screen {
                        id: panel.id,
                        slot: 0,
                        original: String::new(),
                        name: "Built-in display".into(),
                        level: panel.level.min(100) as u32,
                        internal: true,
                    },
                    Driver::Panel(method.path.clone()),
                ));
            }
        }
    }
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(collect),
            &mut devices as *mut _ as isize,
        );
    }
    // Keep identical monitor models distinguishable in the flyout.
    let names: Vec<_> = devices.iter().map(|d| d.0.name.clone()).collect();
    for (i, (screen, _)) in devices.iter_mut().enumerate() {
        if names.iter().filter(|name| **name == screen.name).count() > 1 {
            screen.name = format!("{}  ·  {}", screen.name, i + 1);
        }
    }
    devices
}
pub fn start(
    hwnd: HWND,
    demo: bool,
) -> (
    Sender<Request>,
    Receiver<Reply>,
    std::thread::JoinHandle<()>,
) {
    let hwnd = hwnd as usize;
    let (tx, rx) = mpsc::channel();
    let (out, replies) = mpsc::channel();
    let worker = std::thread::spawn(move || {
        let send = |msg| {
            let _ = out.send(msg);
            unsafe {
                PostMessageW(hwnd as HWND, MESSAGE, 0, 0);
            }
        };
        let db = if demo {
            None
        } else {
            COMLibrary::new()
                .ok()
                .and_then(|com| WMIConnection::with_namespace_path("ROOT\\WMI", com).ok())
        };
        let mut devices = Devices::new();
        while let Ok(first) = rx.recv() {
            let mut pending = BTreeMap::new();
            let mut refresh = false;
            let mut stop = false;
            let until = Instant::now() + Duration::from_millis(38);
            let mut next = Some(first);
            while let Some(r) = next {
                match r {
                    Request::Stop => {
                        stop = true;
                        break;
                    }
                    Request::Scan => {
                        refresh = true;
                        break;
                    }
                    Request::Set(i, v) => {
                        pending.insert(i, v);
                    }
                }
                next = rx
                    .recv_timeout(until.saturating_duration_since(Instant::now()))
                    .ok();
            }
            for (i, v) in pending {
                if let Some((screen, driver)) = devices.get_mut(i) {
                    let ok = match driver {
                        Driver::Demo => true,
                        Driver::External(h, min, max) => unsafe {
                            SetMonitorBrightness(*h, hardware_value(v, *min, *max)) != 0
                        },
                        Driver::Panel(path) => db.as_ref().is_some_and(|db| {
                            db.exec_instance_method::<Method, _, Output>(
                                "WmiSetBrightness",
                                path,
                                Input {
                                    timeout: 0,
                                    brightness: v as u8,
                                },
                            )
                            .is_ok_and(|o| o.result == 0)
                        }),
                    };
                    if ok {
                        screen.level = v
                    } else {
                        send(Reply::Failed(i, v, screen.level))
                    }
                }
            }
            if stop {
                break;
            }
            if refresh {
                if !demo || devices.is_empty() {
                    devices.clear();
                    devices = scan(db.as_ref(), demo);
                }
                send(Reply::Found(devices.iter().map(|d| d.0.clone()).collect()));
            }
        }
    });
    (tx, replies, worker)
}
