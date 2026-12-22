use super::frame::Layout;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;

pub const HOOK_VERSION_MAJOR: u32 = 1;
pub const CAPTURE_TYPE_MEMORY: i32 = 0;
pub const CAPTURE_TYPE_TEXTURE: i32 = 1;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GraphicsOffsets {
    d3d8_present: u32,
    d3d9_present: u32,
    d3d9_present_ex: u32,
    d3d9_present_swap: u32,
    d3d9_clsoff: u32,
    d3d9_is_d3d9ex_clsoff: u32,
    dxgi_present: u32,
    dxgi_resize: u32,
    dxgi_present1: u32,
    ddraw: [u32; 8],
    dxgi_release: u32,
    d3d12_execute_command_lists: u32,
}

impl GraphicsOffsets {
    pub fn parse(text: &str) -> Option<Self> {
        let mut offsets = Self::default();
        let mut section = "";
        for line in text.lines().map(str::trim) {
            if let Some(name) = line
                .strip_prefix('[')
                .and_then(|line| line.strip_suffix(']'))
            {
                section = name;
                continue;
            }
            let Some((key, value)) = line.split_once("=0x") else {
                continue;
            };
            let field = match (section, key) {
                ("d3d8", "present") => &mut offsets.d3d8_present,
                ("d3d9", "present") => &mut offsets.d3d9_present,
                ("d3d9", "present_ex") => &mut offsets.d3d9_present_ex,
                ("d3d9", "present_swap") => &mut offsets.d3d9_present_swap,
                ("d3d9", "d3d9_clsoff") => &mut offsets.d3d9_clsoff,
                ("d3d9", "is_d3d9ex_clsoff") => &mut offsets.d3d9_is_d3d9ex_clsoff,
                ("dxgi", "present") => &mut offsets.dxgi_present,
                ("dxgi", "present1") => &mut offsets.dxgi_present1,
                ("dxgi", "resize") => &mut offsets.dxgi_resize,
                ("dxgi", "release") => &mut offsets.dxgi_release,
                _ => continue,
            };
            *field = u32::from_str_radix(value, 16).unwrap_or_default();
        }
        (offsets != Self::default()).then_some(offsets)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HookInfo {
    pub version_major: u32,
    version_minor: u32,
    pub capture_type: i32,
    pub window: u32,
    format: u32,
    width: u32,
    height: u32,
    unused_base: [u32; 2],
    pitch: u32,
    pub map_id: u32,
    pub map_size: u32,
    pub flipped: u8,
    pub frame_interval: u64,
    unused_scale: u8,
    pub force_shared_memory: u8,
    pub capture_overlay: u8,
    allow_srgb_alias: u8,
    pub offsets: GraphicsOffsets,
    reserved: [u32; 126],
}

const _: () = assert!(size_of::<HookInfo>() == 648);

impl HookInfo {
    pub fn layout(&self) -> Layout {
        Layout {
            width: self.width,
            height: self.height,
            pitch: self.pitch,
            format: DXGI_FORMAT(self.format as i32),
            flipped: self.flipped != 0,
        }
    }

    pub fn holds_texture_at(&self, offset: u32) -> bool {
        self.layout()
            .byte_len()
            .and_then(|length| length.checked_add(offset as usize))
            .is_some_and(|end| end <= self.map_size as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTextures {
    pub last_texture: i32,
    pub offsets: [u32; 2],
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info() -> HookInfo {
        HookInfo {
            width: 2,
            height: 2,
            pitch: 8,
            map_size: 48,
            ..unsafe { std::mem::zeroed() }
        }
    }

    #[test]
    fn parses_offsets_by_section() {
        let offsets = GraphicsOffsets::parse(
            "[d3d8]\r\npresent=0x2a1e0\r\n[d3d9]\r\npresent=0xe02a0\r\nis_d3d9ex_clsoff=0x4f44\r\n[dxgi]\r\npresent=0xb5690\r\nrelease=0x52a50\r\n",
        )
        .unwrap();
        assert_eq!(offsets.d3d8_present, 0x2a1e0);
        assert_eq!(offsets.d3d9_present, 0xe02a0);
        assert_eq!(offsets.d3d9_present_ex, 0);
        assert_eq!(offsets.d3d9_is_d3d9ex_clsoff, 0x4f44);
        assert_eq!(offsets.dxgi_present, 0xb5690);
        assert_eq!(offsets.dxgi_release, 0x52a50);
    }

    #[test]
    fn rejects_output_without_offsets() {
        assert_eq!(GraphicsOffsets::parse(""), None);
        assert_eq!(
            GraphicsOffsets::parse("present=0x12\n[dxgi]\npresent=0xzz\nfailed"),
            None
        );
    }

    #[test]
    fn textures_must_lie_inside_the_mapping() {
        assert!(info().holds_texture_at(32));
        assert!(!info().holds_texture_at(33));
        assert!(!info().holds_texture_at(u32::MAX));
        let oversized = HookInfo {
            height: u32::MAX,
            ..info()
        };
        assert!(!oversized.holds_texture_at(0));
    }
}
