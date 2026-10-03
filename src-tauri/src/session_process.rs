use crate::error::{AppError, AppResult};
use std::{collections::HashSet, path::Path};

fn retain_descendants(tracked: &mut HashSet<u32>, processes: &[(u32, u32)]) -> Vec<u32> {
    let mut discovered = Vec::new();
    loop {
        let mut changed = false;
        for &(pid, parent) in processes {
            if !tracked.contains(&pid) && tracked.contains(&parent) {
                tracked.insert(pid);
                discovered.push(pid);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    tracked.retain(|pid| processes.iter().any(|(running, _)| running == pid));
    discovered
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::{
        mem::size_of,
        os::windows::ffi::OsStrExt,
        sync::{
            Mutex,
            atomic::{AtomicBool, Ordering},
        },
        time::Duration,
    };
    use windows::{
        Win32::{
            Foundation::{CloseHandle, HANDLE},
            System::{
                Diagnostics::ToolHelp::{
                    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
                    TH32CS_SNAPPROCESS,
                },
                JobObjects::{
                    AssignProcessToJobObject, CreateJobObjectW,
                    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JobObjectBasicAccountingInformation,
                    QueryInformationJobObject, TerminateJobObject,
                },
                Threading::{
                    CREATE_SUSPENDED, CreateProcessW, OpenProcess, PROCESS_INFORMATION,
                    PROCESS_SET_QUOTA, PROCESS_TERMINATE, ResumeThread, STARTUPINFOW,
                    TerminateProcess,
                },
            },
        },
        core::{PCWSTR, PWSTR},
    };

    pub struct ProcessTree {
        pub pid: u32,
        job: OwnedHandle,
        tracked: Mutex<HashSet<u32>>,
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

    pub fn start(program: &Path, args: &[String], cwd: &Path) -> AppResult<ProcessTree> {
        let program_wide = wide(program.as_os_str());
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
                CREATE_SUSPENDED,
                None,
                PCWSTR(cwd_wide.as_ptr()),
                &startup,
                &mut info,
            )
        }
        .map_err(win_error)?;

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
            tracked: Mutex::new(HashSet::from([info.dwProcessId])),
            stopped: AtomicBool::new(false),
        })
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
        unsafe { TerminateJobObject(tree.job.0, 1) }?;
        for pid in tracked_pids(tree) {
            if let Ok(process) = unsafe { OpenProcess(PROCESS_TERMINATE, false, pid) } {
                let _ = unsafe { TerminateProcess(process, 1) };
                let _ = unsafe { CloseHandle(process) };
            }
        }
        tree.stopped.store(true, Ordering::Release);
        Ok(())
    }

    fn refresh_descendants(tree: &ProcessTree) -> AppResult<()> {
        let processes = process_snapshot()?;
        let discovered = {
            let mut tracked = tree.tracked.lock().expect("process tree lock poisoned");
            retain_descendants(&mut tracked, &processes)
        };
        for pid in discovered {
            if let Ok(process) =
                unsafe { OpenProcess(PROCESS_SET_QUOTA | PROCESS_TERMINATE, false, pid) }
            {
                let _ = unsafe { AssignProcessToJobObject(tree.job.0, process) };
                let _ = unsafe { CloseHandle(process) };
            }
        }
        Ok(())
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
            .copied()
            .collect()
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
pub fn start_process_tree(program: &Path, args: &[String], cwd: &Path) -> AppResult<ProcessTree> {
    platform::start(program, args, cwd)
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
    fn retains_children_after_the_launcher_exits() {
        let mut tracked = HashSet::from([10]);
        let discovered = retain_descendants(&mut tracked, &[(12, 11), (11, 10)]);
        assert_eq!(discovered, vec![11, 12]);
        assert_eq!(tracked, HashSet::from([11, 12]));
    }
}
