use crate::installer::PinnedArchive;

pub const LUNA_ARCHIVE: PinnedArchive = PinnedArchive {
    label: "LunaTranslator components",
    url: "https://github.com/HIllya51/LunaTranslator/releases/download/v10.17.1.11/LunaTranslator_x64.zip",
    sha256: "d0c0c144c7901eb9ba28749b8033e81a29f07c97b3d4dd69403e22a82223bd54",
    max_archive: 128 * 1024 * 1024,
    max_unpacked: 160 * 1024 * 1024,
    entries: &[
        ("LunaTranslator_x64/files/LunaHook/", ""),
        (
            "LunaTranslator_x64/files/LunaSubprocess32.exe",
            "LunaSubprocess32.exe",
        ),
        (
            "LunaTranslator_x64/files/LunaSubprocess64.exe",
            "LunaSubprocess64.exe",
        ),
        (
            "LunaTranslator_x64/files/runtime3.13-64/concrt140.dll",
            "concrt140.dll",
        ),
        (
            "LunaTranslator_x64/files/runtime3.13-64/msvcp140.dll",
            "msvcp140.dll",
        ),
        (
            "LunaTranslator_x64/files/runtime3.13-64/msvcp140_1.dll",
            "msvcp140_1.dll",
        ),
        (
            "LunaTranslator_x64/files/runtime3.13-64/msvcp140_2.dll",
            "msvcp140_2.dll",
        ),
        (
            "LunaTranslator_x64/files/runtime3.13-64/vcruntime140.dll",
            "vcruntime140.dll",
        ),
        (
            "LunaTranslator_x64/files/runtime3.13-64/vcruntime140_1.dll",
            "vcruntime140_1.dll",
        ),
        ("LunaTranslator_x64/files/Magpie/", "Magpie/"),
        (
            "LunaTranslator_x64/LunaTranslator/defaultconfig/Magpie/config.json",
            "magpie-default.json",
        ),
    ],
    verify_files: &[
        "LunaHost64.dll",
        "LunaHook32.dll",
        "LunaHook64.dll",
        "LunaSubprocess32.exe",
        "LunaSubprocess64.exe",
        "Magpie/Magpie.Core.exe",
    ],
    marker: ".luna.sha256",
};

pub const HOST_DLL: &str = "LunaHost64.dll";

pub fn hook_dll(is_64bit: bool) -> &'static str {
    if is_64bit {
        "LunaHook64.dll"
    } else {
        "LunaHook32.dll"
    }
}

pub fn injector_exe(is_64bit: bool) -> &'static str {
    if is_64bit {
        "LunaSubprocess64.exe"
    } else {
        "LunaSubprocess32.exe"
    }
}

pub const MAGPIE_EXE: &str = "Magpie/Magpie.Core.exe";
pub const MAGPIE_DEFAULT_CONFIG: &str = "magpie-default.json";
