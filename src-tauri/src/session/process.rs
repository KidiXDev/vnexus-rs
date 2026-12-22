use crate::error::{AppError, AppResult};
use std::path::Path;

fn born_during_parent_lifetime(child: u64, parent_start: u64, parent_exit: u64) -> bool {
    child >= parent_start && (parent_exit == 0 || child <= parent_exit)
}

fn is_game_image(image: &str, folder: &Path) -> bool {
    let normalize = |path: &str| path.replace('/', "\\").to_lowercase();
    let folder = normalize(&folder.to_string_lossy());
    let image = normalize(image);
    image.starts_with(&format!("{}\\", folder.trim_end_matches('\\')))
        && !image.contains("\\_commonredist\\")
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::{
        collections::{HashMap, HashSet},
        mem::size_of,
        os::windows::ffi::OsStrExt,
        sync::{
            Mutex,
            atomic::{AtomicBool, Ordering},
        },
        time::{Duration, Instant},
    };
    use windows::{
        Win32::{
            Foundation::{CloseHandle, ERROR_ELEVATION_REQUIRED, FILETIME, HANDLE, WAIT_OBJECT_0},
            System::{
                Diagnostics::ToolHelp::{
                    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
                    TH32CS_SNAPPROCESS,
                },
                JobObjects::{
                    AssignProcessToJobObject, CreateJobObjectW, IsProcessInJob,
                    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JobObjectBasicAccountingInformation,
                    QueryInformationJobObject, TerminateJobObject,
                },
                Threading::{
                    CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW, GetProcessTimes,
                    OpenProcess, PROCESS_INFORMATION, PROCESS_NAME_WIN32,
                    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA, PROCESS_SYNCHRONIZE,
                    PROCESS_TERMINATE, QueryFullProcessImageNameW, ResumeThread, STARTUPINFOW,
                    TerminateProcess, WaitForSingleObject,
                },
            },
        },
        core::{BOOL, PCWSTR, PWSTR},
    };

    const TRACKED_ACCESS: windows::Win32::System::Threading::PROCESS_ACCESS_RIGHTS =
        windows::Win32::System::Threading::PROCESS_ACCESS_RIGHTS(
            PROCESS_SET_QUOTA.0
                | PROCESS_TERMINATE.0
                | PROCESS_QUERY_LIMITED_INFORMATION.0
                | PROCESS_SYNCHRONIZE.0,
        );

    pub struct ProcessTree {
        pub pid: u32,
        job: OwnedHandle,
        tracked: Mutex<HashMap<u32, TrackedProcess>>,
        stopped: AtomicBool,
    }

    impl ProcessTree {
        pub fn pids(&self) -> Vec<u32> {
            tracked_pids(self)
        }
    }

    struct OwnedHandle(HANDLE);

    unsafe impl Send for OwnedHandle {}
    unsafe impl Sync for OwnedHandle {}

    impl Drop for OwnedHandle {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }

    struct TrackedProcess {
        handle: OwnedHandle,
        in_job: bool,
    }

    impl TrackedProcess {
        fn exited(&self) -> bool {
            unsafe { WaitForSingleObject(self.handle.0, 0) == WAIT_OBJECT_0 }
        }
    }

    pub fn start(
        program: &Path,
        args: &[String],
        cwd: &Path,
        environment: &[(String, String)],
    ) -> AppResult<ProcessTree> {
        let program_wide = wide(program.as_os_str());
        let environment_block = (!environment.is_empty()).then(|| environment_block(environment));
        let cwd_wide = wide(cwd.as_os_str());
        let mut command_wide: Vec<u16> = command_line(program, args).encode_utf16().collect();
        command_wide.push(0);
        let startup = STARTUPINFOW {
            cb: size_of::<STARTUPINFOW>() as u32,
            ..Default::default()
        };
        let mut info = PROCESS_INFORMATION::default();
        let job =
            OwnedHandle(unsafe { CreateJobObjectW(None, PCWSTR::null()) }.map_err(win_error)?);
        unsafe {
            CreateProcessW(
                PCWSTR(program_wide.as_ptr()),
                Some(PWSTR(command_wide.as_mut_ptr())),
                None,
                None,
                false,
                CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT,
                environment_block
                    .as_ref()
                    .map(|block| block.as_ptr().cast()),
                PCWSTR(cwd_wide.as_ptr()),
                &startup,
                &mut info,
            )
        }
        .map_err(|error| {
            if error.code() == ERROR_ELEVATION_REQUIRED.to_hresult() {
                return AppError::new(
                    "elevation_required",
                    "This game needs administrator rights. Run VNexus as administrator to play it.",
                );
            }
            win_error(error)
        })?;

        let process = OwnedHandle(info.hProcess);
        let thread = OwnedHandle(info.hThread);
        if let Err(error) = unsafe { AssignProcessToJobObject(job.0, process.0) } {
            unsafe {
                let _ = TerminateProcess(process.0, 1);
            }
            return Err(win_error(error));
        }
        if unsafe { ResumeThread(thread.0) } == u32::MAX {
            unsafe {
                let _ = TerminateJobObject(job.0, 1);
            }
            return Err(AppError::new("io", "The game process could not be resumed"));
        }
        Ok(ProcessTree {
            pid: info.dwProcessId,
            job,
            tracked: Mutex::new(HashMap::from([(
                info.dwProcessId,
                TrackedProcess {
                    handle: process,
                    in_job: true,
                },
            )])),
            stopped: AtomicBool::new(false),
        })
    }

    pub fn adopt_launched(
        folder: &Path,
        already_running: bool,
        launch: impl FnOnce() -> AppResult<()>,
        timeout: Duration,
    ) -> AppResult<ProcessTree> {
        let mut seen: HashSet<u32> = process_snapshot()?
            .into_iter()
            .map(|(pid, _)| pid)
            .collect();
        if already_running {
            for &pid in &seen {
                if let Some(handle) = open_game_process(pid, folder)
                    && crate::game_window::main_window_for(&[pid]).is_some()
                {
                    return adopt(pid, handle);
                }
            }
        }
        launch()?;
        let started = Instant::now();
        while started.elapsed() < timeout {
            std::thread::sleep(Duration::from_millis(250));
            for (pid, _) in process_snapshot()? {
                if !seen.insert(pid) {
                    continue;
                }
                if let Some(handle) = open_game_process(pid, folder) {
                    return adopt(pid, handle);
                }
            }
        }
        Err(AppError::new("io", "The game did not start"))
    }

    fn open_game_process(pid: u32, folder: &Path) -> Option<OwnedHandle> {
        let handle = OwnedHandle(unsafe { OpenProcess(TRACKED_ACCESS, false, pid) }.ok()?);
        image_path(handle.0)
            .is_some_and(|image| is_game_image(&image, folder))
            .then_some(handle)
    }

    fn adopt(pid: u32, handle: OwnedHandle) -> AppResult<ProcessTree> {
        let job =
            OwnedHandle(unsafe { CreateJobObjectW(None, PCWSTR::null()) }.map_err(win_error)?);
        let in_job = unsafe { AssignProcessToJobObject(job.0, handle.0) }.is_ok();
        Ok(ProcessTree {
            pid,
            job,
            tracked: Mutex::new(HashMap::from([(pid, TrackedProcess { handle, in_job })])),
            stopped: AtomicBool::new(false),
        })
    }

    fn image_path(handle: HANDLE) -> Option<String> {
        let mut buffer = [0u16; 1024];
        let mut length = buffer.len() as u32;
        unsafe {
            QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_WIN32,
                PWSTR(buffer.as_mut_ptr()),
                &mut length,
            )
        }
        .ok()?;
        Some(String::from_utf16_lossy(&buffer[..length as usize]))
    }

    pub fn wait(tree: &ProcessTree) -> AppResult<()> {
        let mut failures = 0;
        loop {
            if tree.stopped.load(Ordering::Acquire) {
                return Ok(());
            }
            refresh_descendants(tree)?;
            let mut accounting = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
            let result = unsafe {
                QueryInformationJobObject(
                    Some(tree.job.0),
                    JobObjectBasicAccountingInformation,
                    (&mut accounting as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                    size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                    None,
                )
            };
            match result {
                Ok(()) if accounting.ActiveProcesses == 0 && tracked_is_empty(tree) => {
                    return Ok(());
                }
                Ok(()) => failures = 0,
                Err(error) => {
                    failures += 1;
                    log::error!("querying game process tree failed: {error}");
                    if failures == 3 {
                        return Err(AppError::new(
                            "io",
                            "The game process could no longer be monitored",
                        ));
                    }
                }
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    pub fn stop(tree: &ProcessTree) -> Result<(), windows::core::Error> {
        let _ = refresh_descendants(tree);
        let tracked = tree.tracked.lock().expect("process tree lock poisoned");
        unsafe { TerminateJobObject(tree.job.0, 1) }?;
        for process in tracked.values() {
            if !process.in_job
                && !process.exited()
                && let Err(error) = unsafe { TerminateProcess(process.handle.0, 1) }
                && !process.exited()
            {
                return Err(error);
            }
        }
        tree.stopped.store(true, Ordering::Release);
        Ok(())
    }

    fn refresh_descendants(tree: &ProcessTree) -> AppResult<()> {
        let mut tracked = tree.tracked.lock().expect("process tree lock poisoned");
        if tree.stopped.load(Ordering::Acquire) || tracked.is_empty() {
            return Ok(());
        }
        let exited: Vec<_> = tracked
            .iter()
            .filter_map(|(&pid, process)| process.exited().then_some(pid))
            .collect();
        let mut processes = process_snapshot()?;
        loop {
            let mut candidates = Vec::new();
            processes.retain(|&(pid, parent)| {
                if tracked.contains_key(&pid) {
                    return false;
                }
                if !tracked.contains_key(&parent) {
                    return true;
                }
                if let Ok(handle) = unsafe { OpenProcess(TRACKED_ACCESS, false, pid) } {
                    candidates.push((pid, parent, OwnedHandle(handle)));
                }
                false
            });
            if candidates.is_empty() {
                break;
            }
            // Verify ancestry with both handles open, so neither ID can be reused during this check.
            let Ok(confirmed) = process_snapshot() else {
                break;
            };
            let confirmed: HashMap<_, _> = confirmed.into_iter().collect();
            for (pid, parent, process) in candidates {
                if confirmed.get(&pid) != Some(&parent) {
                    continue;
                }
                let Some((child_start, _)) = process_times(process.0) else {
                    continue;
                };
                let parent = &tracked[&parent];
                let parent_exited = parent.exited();
                let Some((parent_start, parent_exit)) = process_times(parent.handle.0) else {
                    continue;
                };
                let parent_exit = if parent_exited { parent_exit } else { 0 };
                if !born_during_parent_lifetime(child_start, parent_start, parent_exit) {
                    continue;
                }
                let mut in_job = BOOL::default();
                let _ = unsafe { IsProcessInJob(process.0, Some(tree.job.0), &mut in_job) };
                let in_job = in_job.as_bool()
                    || unsafe { AssignProcessToJobObject(tree.job.0, process.0) }.is_ok();
                tracked.insert(
                    pid,
                    TrackedProcess {
                        handle: process,
                        in_job,
                    },
                );
            }
        }
        for pid in exited {
            tracked.remove(&pid);
        }
        Ok(())
    }

    fn process_times(handle: HANDLE) -> Option<(u64, u64)> {
        let mut created = FILETIME::default();
        let mut exited = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        unsafe { GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user) }
            .ok()?;
        let ticks =
            |time: FILETIME| (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
        Some((ticks(created), ticks(exited)))
    }

    fn process_snapshot() -> AppResult<Vec<(u32, u32)>> {
        let snapshot =
            unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }.map_err(win_error)?;
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut processes = Vec::new();
        if unsafe { Process32FirstW(snapshot, &mut entry) }.is_ok() {
            loop {
                processes.push((entry.th32ProcessID, entry.th32ParentProcessID));
                if unsafe { Process32NextW(snapshot, &mut entry) }.is_err() {
                    break;
                }
            }
        }
        let _ = unsafe { CloseHandle(snapshot) };
        Ok(processes)
    }

    fn tracked_is_empty(tree: &ProcessTree) -> bool {
        tree.tracked
            .lock()
            .expect("process tree lock poisoned")
            .is_empty()
    }

    fn tracked_pids(tree: &ProcessTree) -> Vec<u32> {
        tree.tracked
            .lock()
            .expect("process tree lock poisoned")
            .iter()
            .filter_map(|(&pid, process)| (!process.exited()).then_some(pid))
            .collect()
    }

    pub(super) fn environment_block(extra: &[(String, String)]) -> Vec<u16> {
        let mut variables: Vec<(std::ffi::OsString, std::ffi::OsString)> = std::env::vars_os()
            .filter(|(key, _)| {
                !extra
                    .iter()
                    .any(|(name, _)| key.to_string_lossy().eq_ignore_ascii_case(name))
            })
            .chain(extra.iter().map(|(key, value)| (key.into(), value.into())))
            .collect();
        variables.sort_by_key(|(key, _)| key.to_string_lossy().to_uppercase());
        let mut block = Vec::new();
        for (key, value) in variables {
            block.extend(key.encode_wide());
            block.push(u16::from(b'='));
            block.extend(value.encode_wide());
            block.push(0);
        }
        block.push(0);
        block
    }

    fn wide(value: &std::ffi::OsStr) -> Vec<u16> {
        value.encode_wide().chain(Some(0)).collect()
    }

    fn win_error(error: windows::core::Error) -> AppError {
        log::error!("Windows process error: {error}");
        AppError::new("io", "The game process could not be started")
    }
}

#[cfg(windows)]
pub use platform::ProcessTree;

#[cfg(windows)]
pub fn start_process_tree(
    program: &Path,
    args: &[String],
    cwd: &Path,
    environment: &[(String, String)],
) -> AppResult<ProcessTree> {
    platform::start(program, args, cwd, environment)
}

#[cfg(windows)]
pub fn adopt_launched_process(
    folder: &Path,
    already_running: bool,
    launch: impl FnOnce() -> AppResult<()>,
    timeout: std::time::Duration,
) -> AppResult<ProcessTree> {
    platform::adopt_launched(folder, already_running, launch, timeout)
}

#[cfg(windows)]
pub fn wait_for_process_tree(process: &ProcessTree) -> AppResult<()> {
    platform::wait(process)
}

#[cfg(windows)]
pub fn stop_process_tree(process: &ProcessTree) -> Result<(), windows::core::Error> {
    platform::stop(process)
}

#[cfg(windows)]
pub fn system_idle_time() -> std::time::Duration {
    use windows::Win32::{
        System::SystemInformation::GetTickCount,
        UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
    };
    let mut info = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    if !unsafe { GetLastInputInfo(&mut info) }.as_bool() {
        return std::time::Duration::ZERO;
    }
    let idle_ms = unsafe { GetTickCount() }.wrapping_sub(info.dwTime);
    std::time::Duration::from_millis(u64::from(idle_ms))
}

#[cfg(not(windows))]
pub fn system_idle_time() -> std::time::Duration {
    std::time::Duration::ZERO
}

fn command_line(program: &Path, args: &[String]) -> String {
    let mut command = quote_windows_argument(&program.to_string_lossy());
    for argument in args {
        command.push(' ');
        command.push_str(&quote_windows_argument(argument));
    }
    command
}

pub fn quote_windows_argument(value: &str) -> String {
    if !value.is_empty() && !value.chars().any(|ch| ch.is_whitespace() || ch == '"') {
        return value.to_string();
    }
    let mut quoted = String::from("\"");
    let mut backslashes = 0;
    for character in value.chars() {
        if character == '\\' {
            backslashes += 1;
        } else {
            if character == '"' {
                quoted.push_str(&"\\".repeat(backslashes * 2 + 1));
            } else {
                quoted.push_str(&"\\".repeat(backslashes));
            }
            quoted.push(character);
            backslashes = 0;
        }
    }
    quoted.push_str(&"\\".repeat(backslashes * 2));
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_parent_identity_even_if_the_launcher_has_exited() {
        assert!(born_during_parent_lifetime(15, 10, 20));
        assert!(born_during_parent_lifetime(25, 10, 0));
        assert!(!born_during_parent_lifetime(8, 10, 0));
        assert!(!born_during_parent_lifetime(25, 10, 20));
    }

    #[test]
    fn matches_game_images_inside_the_install_folder_only() {
        let folder = Path::new("D:/SteamLibrary/steamapps/common/Game/");
        assert!(is_game_image(
            r"d:\steamlibrary\steamapps\common\game\bin\Game.exe",
            folder
        ));
        assert!(!is_game_image(
            r"D:\SteamLibrary\steamapps\common\Game2\Game.exe",
            folder
        ));
        assert!(!is_game_image(
            r"D:\SteamLibrary\steamapps\common\Game\_CommonRedist\vc_redist.x64.exe",
            folder
        ));
    }

    #[cfg(windows)]
    #[test]
    fn environment_block_overrides_variables_case_insensitively() {
        let block = platform::environment_block(&[("PATH".into(), "override".into())]);
        let text = String::from_utf16(&block).unwrap();
        let entries: Vec<&str> = text.split('\0').filter(|entry| !entry.is_empty()).collect();
        assert!(block.ends_with(&[0, 0]));
        assert_eq!(
            entries
                .iter()
                .filter(|entry| entry.to_uppercase().starts_with("PATH="))
                .collect::<Vec<_>>(),
            vec![&"PATH=override"]
        );
    }
}
