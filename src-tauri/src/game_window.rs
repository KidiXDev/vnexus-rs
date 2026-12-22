use crate::translator::models::AttachCandidate;
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

static PICK_CANCELLED: AtomicBool = AtomicBool::new(false);

pub fn cancel_pick() {
    PICK_CANCELLED.store(true, Ordering::Release);
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::cell::RefCell;
    use windows::Win32::{
        Foundation::{CloseHandle, HWND, LPARAM, MAX_PATH, POINT, RECT},
        System::{
            SystemInformation::IMAGE_FILE_MACHINE_UNKNOWN,
            Threading::{
                IsWow64Process2, OpenProcess, PROCESS_NAME_WIN32,
                PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
            },
        },
        UI::{
            Input::KeyboardAndMouse::{
                GetAsyncKeyState, INPUT, INPUT_MOUSE, SendInput, VIRTUAL_KEY, VK_ESCAPE, VK_LBUTTON,
            },
            Shell::{QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState},
            WindowsAndMessaging::{
                EnumWindows, GA_ROOT, GW_OWNER, GetAncestor, GetCursorPos, GetForegroundWindow,
                GetWindow, GetWindowRect, GetWindowTextLengthW, GetWindowTextW,
                GetWindowThreadProcessId, IsIconic, IsWindowVisible, SW_RESTORE,
                SetForegroundWindow, ShowWindow, WindowFromPoint,
            },
        },
    };
    use windows::core::PWSTR;

    struct Scan {
        wanted: Option<HashSet<u32>>,
        largest: Option<(HWND, i64)>,
        candidates: Vec<AttachCandidate>,
        session: HashSet<u32>,
    }

    thread_local! {
        static SCAN: RefCell<Option<Scan>> = const { RefCell::new(None) };
    }

    pub fn main_window_for(pids: &[u32]) -> Option<isize> {
        run_scan(Some(pids.iter().copied().collect()), &HashSet::new());
        SCAN.with(|scan| {
            scan.borrow_mut()
                .take()
                .and_then(|scan| scan.largest)
                .map(|(hwnd, _)| hwnd.0 as isize)
        })
    }

    pub fn pick_window_pid(timeout: Duration) -> Option<u32> {
        PICK_CANCELLED.store(false, Ordering::Release);
        let deadline = std::time::Instant::now() + timeout;
        let own = std::process::id();
        let mut was_down = key_down(VK_LBUTTON);
        while std::time::Instant::now() < deadline && !PICK_CANCELLED.load(Ordering::Acquire) {
            if key_down(VK_ESCAPE) {
                return None;
            }
            let down = key_down(VK_LBUTTON);
            if down
                && !was_down
                && let Some(pid) = pid_under_cursor().filter(|&pid| pid != own)
            {
                return Some(pid);
            }
            was_down = down;
            std::thread::sleep(PICK_POLL);
        }
        None
    }

    const PICK_POLL: Duration = Duration::from_millis(15);

    fn key_down(key: VIRTUAL_KEY) -> bool {
        (unsafe { GetAsyncKeyState(i32::from(key.0)) } as u16) & 0x8000 != 0
    }

    fn pid_under_cursor() -> Option<u32> {
        let mut point = POINT::default();
        unsafe { GetCursorPos(&mut point) }.ok()?;
        let root = unsafe { GetAncestor(WindowFromPoint(point), GA_ROOT) };
        let mut pid = 0_u32;
        unsafe { GetWindowThreadProcessId(root, Some(&mut pid)) };
        (pid != 0).then_some(pid)
    }

    pub fn attach_candidates(session: &HashSet<u32>) -> Vec<AttachCandidate> {
        run_scan(None, session);
        SCAN.with(|scan| {
            scan.borrow_mut()
                .take()
                .map(|scan| scan.candidates)
                .unwrap_or_default()
        })
    }

    fn run_scan(wanted: Option<HashSet<u32>>, session: &HashSet<u32>) {
        SCAN.with(|scan| {
            *scan.borrow_mut() = Some(Scan {
                wanted,
                largest: None,
                candidates: Vec::new(),
                session: session.clone(),
            });
        });
        unsafe {
            let _ = EnumWindows(Some(enum_proc), LPARAM(0));
        }
    }

    unsafe extern "system" fn enum_proc(hwnd: HWND, _: LPARAM) -> windows::core::BOOL {
        if !unsafe { IsWindowVisible(hwnd) }.as_bool() {
            return true.into();
        }
        if unsafe { GetWindow(hwnd, GW_OWNER) }
            .map(|owner| !owner.0.is_null())
            .unwrap_or(false)
        {
            return true.into();
        }
        let mut pid = 0_u32;
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
        if pid == 0 {
            return true.into();
        }
        SCAN.with(|scan| {
            let mut slot = scan.borrow_mut();
            let Some(scan) = slot.as_mut() else {
                return;
            };
            match &scan.wanted {
                Some(wanted) => {
                    if wanted.contains(&pid)
                        && let Some(area) = window_area(hwnd)
                        && scan.largest.map(|(_, best)| area > best).unwrap_or(true)
                    {
                        scan.largest = Some((hwnd, area));
                    }
                }
                None => {
                    let title = window_title(hwnd);
                    if title.is_empty()
                        || pid == std::process::id()
                        || scan.candidates.iter().any(|candidate| candidate.pid == pid)
                    {
                        return;
                    }
                    scan.candidates.push(AttachCandidate {
                        pid,
                        process_name: image_name(pid).unwrap_or_default(),
                        title,
                        in_session: scan.session.contains(&pid),
                        attached: false,
                    });
                }
            }
        });
        true.into()
    }

    fn window_area(hwnd: HWND) -> Option<i64> {
        let mut rect = RECT::default();
        unsafe { GetWindowRect(hwnd, &mut rect) }.ok()?;
        let width = i64::from(rect.right - rect.left);
        let height = i64::from(rect.bottom - rect.top);
        (width > 0 && height > 0).then_some(width * height)
    }

    fn window_title(hwnd: HWND) -> String {
        let length = unsafe { GetWindowTextLengthW(hwnd) };
        if length <= 0 {
            return String::new();
        }
        let mut buffer = vec![0_u16; length as usize + 1];
        let written = unsafe { GetWindowTextW(hwnd, &mut buffer) };
        String::from_utf16_lossy(&buffer[..written.max(0) as usize])
    }

    pub fn image_name(pid: u32) -> Option<String> {
        image_path(pid).and_then(|path| path.rsplit(['\\', '/']).next().map(str::to_string))
    }

    pub fn window_pid(hwnd: isize) -> u32 {
        let mut pid = 0_u32;
        unsafe { GetWindowThreadProcessId(HWND(hwnd as *mut _), Some(&mut pid)) };
        pid
    }

    pub fn foreground_window() -> Option<isize> {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.0.is_null() {
            return None;
        }
        let pid = window_pid(hwnd.0 as isize);
        (pid != 0 && pid != std::process::id()).then_some(hwnd.0 as isize)
    }

    const FOCUS_POLL: Duration = Duration::from_millis(20);
    const FOCUS_ATTEMPTS: usize = 15;

    fn is_in_front(pids: &[u32]) -> bool {
        let mut pid = 0_u32;
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid)) };
        pids.contains(&pid)
    }

    pub fn bring_to_front(window: isize, pids: &[u32]) -> bool {
        if is_in_front(pids) {
            return true;
        }
        let hwnd = HWND(window as *mut _);
        let unlock_foreground = INPUT {
            r#type: INPUT_MOUSE,
            ..Default::default()
        };
        unsafe {
            if IsIconic(hwnd).as_bool() {
                let _ = ShowWindow(hwnd, SW_RESTORE);
            }
            SendInput(&[unlock_foreground], size_of::<INPUT>() as i32);
            let _ = SetForegroundWindow(hwnd);
        }
        (0..FOCUS_ATTEMPTS).any(|_| {
            std::thread::sleep(FOCUS_POLL);
            is_in_front(pids)
        })
    }

    pub fn exclusive_fullscreen(pids: &[u32]) -> bool {
        if !unsafe { SHQueryUserNotificationState() }
            .is_ok_and(|state| state == QUNS_RUNNING_D3D_FULL_SCREEN)
        {
            return false;
        }
        is_in_front(pids)
    }

    pub fn image_path(pid: u32) -> Option<String> {
        let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
        let mut buffer = vec![0_u16; MAX_PATH as usize];
        let mut size = buffer.len() as u32;
        let result = unsafe {
            QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut size,
            )
        };
        let _ = unsafe { CloseHandle(handle) };
        result.ok()?;
        Some(String::from_utf16_lossy(&buffer[..size as usize]))
    }

    pub fn process_is_64bit(pid: u32) -> bool {
        let Ok(handle) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) })
        else {
            return true;
        };
        let mut process_machine = IMAGE_FILE_MACHINE_UNKNOWN;
        let queried = unsafe { IsWow64Process2(handle, &mut process_machine, None) };
        let _ = unsafe { CloseHandle(handle) };
        // WOW64 (32-bit process on 64-bit Windows) reports a real machine here.
        queried.is_ok() && process_machine == IMAGE_FILE_MACHINE_UNKNOWN
    }
}

#[cfg(windows)]
pub use platform::{
    attach_candidates, bring_to_front, exclusive_fullscreen, foreground_window, image_name,
    image_path, main_window_for, pick_window_pid, process_is_64bit, window_pid,
};

#[cfg(not(windows))]
pub fn foreground_window() -> Option<isize> {
    None
}

#[cfg(not(windows))]
pub fn exclusive_fullscreen(_pids: &[u32]) -> bool {
    false
}

#[cfg(not(windows))]
pub fn image_path(_pid: u32) -> Option<String> {
    None
}

#[cfg(not(windows))]
pub fn pick_window_pid(_timeout: Duration) -> Option<u32> {
    None
}

#[cfg(not(windows))]
pub fn main_window_for(_pids: &[u32]) -> Option<isize> {
    None
}

#[cfg(not(windows))]
pub fn attach_candidates(_session: &HashSet<u32>) -> Vec<AttachCandidate> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn image_name(_pid: u32) -> Option<String> {
    None
}

#[cfg(not(windows))]
pub fn process_is_64bit(_pid: u32) -> bool {
    true
}

pub fn pids_by_name(name: &str) -> HashSet<u32> {
    #[cfg(windows)]
    {
        crate::game_window::snapshot::pids_with_image(name)
    }
    #[cfg(not(windows))]
    {
        let _ = name;
        HashSet::new()
    }
}

#[cfg(windows)]
mod snapshot {
    use std::collections::HashSet;
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };

    pub fn pids_with_image(name: &str) -> HashSet<u32> {
        let mut pids = HashSet::new();
        let Ok(snapshot) = (unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }) else {
            return pids;
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok() {
            loop {
                let length = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let exe = String::from_utf16_lossy(&entry.szExeFile[..length]);
                if exe.eq_ignore_ascii_case(name) {
                    pids.insert(entry.th32ProcessID);
                }
                if unsafe { Process32NextW(snapshot, &mut entry) }.is_err() {
                    break;
                }
            }
        }
        let _ = unsafe { CloseHandle(snapshot) };
        pids
    }
}
