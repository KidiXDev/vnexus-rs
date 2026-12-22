use windows::{
    Win32::{
        Foundation::{ERROR_BAD_LENGTH, HANDLE},
        System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, MODULEENTRY32W, Module32FirstW, Module32NextW,
            TH32CS_SNAPMODULE, TH32CS_SNAPMODULE32,
        },
    },
    core::{Owned, Result},
};

const SNAPSHOT_ATTEMPTS: usize = 5;
const APIS: [(&str, &str); 9] = [
    ("ddraw.dll", "DirectDraw"),
    ("d3d8.dll", "Direct3D 8"),
    ("d3d9.dll", "Direct3D 9"),
    ("d3d10.dll", "Direct3D 10"),
    ("d3d10_1.dll", "Direct3D 10.1"),
    ("d3d11.dll", "Direct3D 11"),
    ("d3d12.dll", "Direct3D 12"),
    ("opengl32.dll", "OpenGL"),
    ("vulkan-1.dll", "Vulkan"),
];

pub fn describe(pid: u32) -> String {
    match module_names(pid) {
        Ok(modules) => describe_modules(&modules),
        Err(error) => format!("unknown graphics API ({})", error.message()),
    }
}

fn describe_modules(modules: &[String]) -> String {
    let in_load_order: Vec<_> = modules
        .iter()
        .filter_map(|name| {
            APIS.iter()
                .find(|(dll, _)| name.eq_ignore_ascii_case(dll))
                .map(|(_, api)| *api)
        })
        .collect();
    match in_load_order.as_slice() {
        [] => "no graphics API".into(),
        [api] => (*api).into(),
        [first, others @ ..] => format!("{first} (also loaded: {})", others.join(", ")),
    }
}

pub fn module_names(pid: u32) -> Result<Vec<String>> {
    let snapshot = module_snapshot(pid)?;
    let mut entry = MODULEENTRY32W {
        dwSize: size_of::<MODULEENTRY32W>() as u32,
        ..Default::default()
    };
    let mut names = Vec::new();
    unsafe { Module32FirstW(*snapshot, &mut entry)? };
    loop {
        let length = entry
            .szModule
            .iter()
            .position(|&unit| unit == 0)
            .unwrap_or(entry.szModule.len());
        names.push(String::from_utf16_lossy(&entry.szModule[..length]));
        if unsafe { Module32NextW(*snapshot, &mut entry) }.is_err() {
            return Ok(names);
        }
    }
}

fn module_snapshot(pid: u32) -> Result<Owned<HANDLE>> {
    let take = || unsafe {
        CreateToolhelp32Snapshot(TH32CS_SNAPMODULE | TH32CS_SNAPMODULE32, pid)
            .map(|handle| Owned::new(handle))
    };
    let mut snapshot = take();
    for _ in 1..SNAPSHOT_ATTEMPTS {
        match &snapshot {
            Err(error) if error.code() == ERROR_BAD_LENGTH.to_hresult() => snapshot = take(),
            _ => break,
        }
    }
    snapshot
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_first_loaded_graphics_api() {
        let modules = ["game.exe", "D3D9.dll", "d3dx9_43.dll", "d3d12.dll"].map(String::from);
        assert_eq!(describe_modules(&modules[..1]), "no graphics API");
        assert_eq!(describe_modules(&modules[..3]), "Direct3D 9");
        assert_eq!(
            describe_modules(&modules),
            "Direct3D 9 (also loaded: Direct3D 12)"
        );
    }

    #[test]
    fn lists_the_modules_of_a_process() {
        let modules = module_names(std::process::id()).unwrap();
        assert!(
            modules
                .iter()
                .any(|name| name.eq_ignore_ascii_case("kernel32.dll"))
        );
    }
}
