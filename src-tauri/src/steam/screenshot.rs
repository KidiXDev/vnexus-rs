use super::{client, steam_path, vdf};
use std::path::Path;

const DEFAULT_SHORTCUT: &str = "KEY_F12";

fn shortcut_setting(steam: &Path, user: u32) -> Option<String> {
    let config = steam
        .join("userdata")
        .join(user.to_string())
        .join("config")
        .join("localconfig.vdf");
    let text = std::fs::read(config).ok()?;
    vdf::parse(&String::from_utf8_lossy(&text))?
        .get("UserLocalConfigStore")?
        .get("system")?
        .text("InGameOverlayScreenshotHotKey")
        .map(str::to_owned)
}

fn configured_shortcut() -> Option<Vec<u16>> {
    let setting = steam_path()
        .zip(client::active_user())
        .and_then(|(steam, user)| shortcut_setting(&steam, user));
    parse_shortcut(setting.as_deref().unwrap_or(DEFAULT_SHORTCUT))
}

fn parse_shortcut(text: &str) -> Option<Vec<u16>> {
    let mut modifiers = Vec::new();
    let mut key = None;
    for name in text
        .split(|c: char| c.is_whitespace() || c == '+')
        .filter(|name| !name.is_empty())
    {
        let name = name.to_ascii_uppercase();
        let name = name.strip_prefix("KEY_").unwrap_or(&name);
        match modifier(name) {
            Some(code) => modifiers.push(code),
            None => key = Some(virtual_key(name)?),
        }
    }
    modifiers.push(key?);
    Some(modifiers)
}

fn modifier(name: &str) -> Option<u16> {
    Some(match name {
        "SHIFT" | "LSHIFT" => 0xA0,
        "RSHIFT" => 0xA1,
        "CTRL" | "CONTROL" | "LCONTROL" => 0xA2,
        "RCONTROL" => 0xA3,
        "ALT" | "LALT" => 0xA4,
        "RALT" => 0xA5,
        "WIN" | "META" | "LWIN" => 0x5B,
        "RWIN" => 0x5C,
        _ => return None,
    })
}

fn virtual_key(name: &str) -> Option<u16> {
    if let [byte @ (b'0'..=b'9' | b'A'..=b'Z')] = name.as_bytes() {
        return Some(u16::from(*byte));
    }
    let numbered = |prefix: &str, range: std::ops::RangeInclusive<u16>| {
        name.strip_prefix(prefix)?
            .parse()
            .ok()
            .filter(|number| range.contains(number))
    };
    if let Some(number) = numbered("F", 1..=24) {
        return Some(0x6F + number);
    }
    if let Some(number) = numbered("PAD_", 0..=9) {
        return Some(0x60 + number);
    }
    Some(match name {
        "BACKSPACE" => 0x08,
        "TAB" => 0x09,
        "CLEAR" => 0x0C,
        "ENTER" | "PAD_ENTER" => 0x0D,
        "BREAK" => 0x13,
        "CAPSLOCK" => 0x14,
        "ESCAPE" => 0x1B,
        "SPACE" => 0x20,
        "PAGEUP" => 0x21,
        "PAGEDOWN" => 0x22,
        "END" => 0x23,
        "HOME" => 0x24,
        "LEFT" => 0x25,
        "UP" => 0x26,
        "RIGHT" => 0x27,
        "DOWN" => 0x28,
        "INSERT" => 0x2D,
        "DELETE" => 0x2E,
        "APP" => 0x5D,
        "PAD_MULTIPLY" => 0x6A,
        "PAD_PLUS" => 0x6B,
        "PAD_MINUS" => 0x6D,
        "PAD_DECIMAL" => 0x6E,
        "PAD_DIVIDE" => 0x6F,
        "NUMLOCK" => 0x90,
        "SCROLLLOCK" => 0x91,
        "SEMICOLON" => 0xBA,
        "EQUAL" => 0xBB,
        "COMMA" => 0xBC,
        "MINUS" => 0xBD,
        "PERIOD" => 0xBE,
        "SLASH" => 0xBF,
        "BACKQUOTE" => 0xC0,
        "LBRACKET" => 0xDB,
        "BACKSLASH" => 0xDC,
        "RBRACKET" => 0xDD,
        "APOSTROPHE" => 0xDE,
        _ => return None,
    })
}

#[cfg(windows)]
pub use platform::take_screenshot;

#[cfg(windows)]
mod platform {
    use super::configured_shortcut;
    use crate::{
        error::{AppError, AppResult},
        game_window,
        screenshot::module_names,
    };
    use std::time::Duration;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY,
        KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC_EX, MapVirtualKeyW, SendInput, VIRTUAL_KEY,
    };

    const KEY_HOLD: Duration = Duration::from_millis(60);
    const OVERLAY_MODULES: [&str; 2] = ["GameOverlayRenderer64.dll", "GameOverlayRenderer.dll"];

    pub fn take_screenshot(pids: &[u32]) -> AppResult<()> {
        let keys = configured_shortcut()
            .ok_or_else(|| AppError::new("steam", "Steam has no usable screenshot shortcut"))?;
        if !pids.iter().any(|pid| may_have_overlay(*pid)) {
            return Err(AppError::new(
                "steam",
                "Turn on the Steam overlay for this game to take screenshots",
            ));
        }
        let window = game_window::main_window_for(pids)
            .ok_or_else(|| AppError::new("not_running", "The game has no window yet"))?;
        if !game_window::bring_to_front(window, pids) {
            return Err(AppError::new(
                "steam",
                "The game must be in front on the PC to take a screenshot",
            ));
        }
        let pressed = send(keys.iter().map(|key| (*key, false)));
        std::thread::sleep(KEY_HOLD);
        let released = send(keys.iter().rev().map(|key| (*key, true)));
        if pressed && released {
            Ok(())
        } else {
            Err(AppError::new(
                "steam",
                "Windows blocked the Steam screenshot shortcut",
            ))
        }
    }

    fn may_have_overlay(pid: u32) -> bool {
        module_names(pid).map_or(true, |modules| {
            modules.iter().any(|module| {
                OVERLAY_MODULES
                    .iter()
                    .any(|overlay| module.eq_ignore_ascii_case(overlay))
            })
        })
    }

    fn send(keys: impl Iterator<Item = (u16, bool)>) -> bool {
        let inputs: Vec<INPUT> = keys.map(|(key, up)| key_input(key, up)).collect();
        let sent = unsafe { SendInput(&inputs, size_of::<INPUT>() as i32) };
        sent as usize == inputs.len()
    }

    fn key_input(key: u16, up: bool) -> INPUT {
        let scan = unsafe { MapVirtualKeyW(u32::from(key), MAPVK_VK_TO_VSC_EX) };
        let mut flags = KEYBD_EVENT_FLAGS::default();
        if scan & 0xE000 == 0xE000 {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if up {
            flags |= KEYEVENTF_KEYUP;
        }
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(key),
                    wScan: (scan & 0xFF) as u16,
                    dwFlags: flags,
                    ..Default::default()
                },
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_shortcut_from_the_signed_in_users_settings() {
        let steam =
            std::env::temp_dir().join(format!("vnexus-steam-keys-{}", uuid::Uuid::new_v4()));
        let config = steam.join("userdata").join("42").join("config");
        std::fs::create_dir_all(&config).unwrap();
        std::fs::write(
            config.join("localconfig.vdf"),
            "\"UserLocalConfigStore\"\n{\n\t\"system\"\n\t{\n\t\t\"InGameOverlayScreenshotHotKey\"\t\t\"Shift\\tKEY_F11\"\n\t}\n}\n",
        )
        .unwrap();
        let setting = shortcut_setting(&steam, 42).unwrap();
        assert_eq!(parse_shortcut(&setting), Some(vec![0xA0, 0x7A]));
        assert_eq!(shortcut_setting(&steam, 7), None);
    }

    #[test]
    fn understands_steam_key_names() {
        assert_eq!(parse_shortcut(DEFAULT_SHORTCUT), Some(vec![0x7B]));
        assert_eq!(parse_shortcut("KEY_F"), Some(vec![0x46]));
        assert_eq!(parse_shortcut("KEY_PAD_3"), Some(vec![0x63]));
        assert_eq!(
            parse_shortcut("KEY_S Ctrl Alt"),
            Some(vec![0xA2, 0xA4, 0x53])
        );
        for unusable in ["", "KEY_NONE", "Shift", "KEY_F25"] {
            assert_eq!(parse_shortcut(unusable), None, "{unusable}");
        }
    }
}
