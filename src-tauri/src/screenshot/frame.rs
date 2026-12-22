use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_TYPELESS, DXGI_FORMAT_B8G8R8A8_UNORM,
    DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, DXGI_FORMAT_B8G8R8X8_TYPELESS, DXGI_FORMAT_B8G8R8X8_UNORM,
    DXGI_FORMAT_B8G8R8X8_UNORM_SRGB, DXGI_FORMAT_R8G8B8A8_TYPELESS, DXGI_FORMAT_R8G8B8A8_UNORM,
    DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
};

const BYTES_PER_PIXEL: usize = 4;
const MAX_SIDE: u32 = 16_384;

pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Frame {
    pub fn is_black(&self) -> bool {
        self.rgba
            .as_chunks::<BYTES_PER_PIXEL>()
            .0
            .iter()
            .all(|pixel| pixel[..3] == [0, 0, 0])
    }
}

#[derive(Clone, Copy)]
pub struct Layout {
    pub width: u32,
    pub height: u32,
    pub pitch: u32,
    pub format: DXGI_FORMAT,
    pub flipped: bool,
}

impl Layout {
    pub fn byte_len(&self) -> Option<usize> {
        let sides = 1..=MAX_SIDE;
        if !sides.contains(&self.width) || !sides.contains(&self.height) {
            return None;
        }
        let pitch = self.pitch as usize;
        if pitch < self.row_len() {
            return None;
        }
        pitch.checked_mul(self.height as usize)
    }

    pub fn to_frame(self, pixels: &[u8]) -> Option<Frame> {
        let swap_red_and_blue = is_bgr(self.format)?;
        let pixels = pixels.get(..self.byte_len()?)?;
        let mut rgba = Vec::with_capacity(self.row_len() * self.height as usize);
        let rows = pixels.chunks_exact(self.pitch as usize);
        let mut push_row = |row: &[u8]| {
            for [first, green, third, _] in row[..self.row_len()].as_chunks::<BYTES_PER_PIXEL>().0 {
                rgba.extend(if swap_red_and_blue {
                    [*third, *green, *first, u8::MAX]
                } else {
                    [*first, *green, *third, u8::MAX]
                });
            }
        };
        if self.flipped {
            rows.rev().for_each(&mut push_row);
        } else {
            rows.for_each(&mut push_row);
        }
        Some(Frame {
            width: self.width,
            height: self.height,
            rgba,
        })
    }

    fn row_len(&self) -> usize {
        self.width as usize * BYTES_PER_PIXEL
    }
}

fn is_bgr(format: DXGI_FORMAT) -> Option<bool> {
    match format {
        DXGI_FORMAT_B8G8R8A8_UNORM
        | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
        | DXGI_FORMAT_B8G8R8A8_TYPELESS
        | DXGI_FORMAT_B8G8R8X8_UNORM
        | DXGI_FORMAT_B8G8R8X8_UNORM_SRGB
        | DXGI_FORMAT_B8G8R8X8_TYPELESS => Some(true),
        DXGI_FORMAT_R8G8B8A8_UNORM
        | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
        | DXGI_FORMAT_R8G8B8A8_TYPELESS => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B5G6R5_UNORM;

    fn layout(format: DXGI_FORMAT) -> Layout {
        Layout {
            width: 1,
            height: 2,
            pitch: 8,
            format,
            flipped: false,
        }
    }

    const PIXELS: [u8; 16] = [1, 2, 3, 0, 9, 9, 9, 9, 4, 5, 6, 0, 9, 9, 9, 9];

    #[test]
    fn converts_bgra_and_rgba_without_padding_or_transparency() {
        let bgra = layout(DXGI_FORMAT_B8G8R8A8_UNORM)
            .to_frame(&PIXELS)
            .unwrap();
        assert_eq!(bgra.rgba, [3, 2, 1, 255, 6, 5, 4, 255]);
        let bgrx = layout(DXGI_FORMAT_B8G8R8X8_UNORM)
            .to_frame(&PIXELS)
            .unwrap();
        assert_eq!(bgrx.rgba, bgra.rgba);
        let rgba = layout(DXGI_FORMAT_R8G8B8A8_UNORM)
            .to_frame(&PIXELS)
            .unwrap();
        assert_eq!(rgba.rgba, [1, 2, 3, 255, 4, 5, 6, 255]);
    }

    #[test]
    fn flips_rows() {
        let flipped = Layout {
            flipped: true,
            ..layout(DXGI_FORMAT_R8G8B8A8_UNORM)
        };
        assert_eq!(
            flipped.to_frame(&PIXELS).unwrap().rgba,
            [4, 5, 6, 255, 1, 2, 3, 255]
        );
    }

    #[test]
    fn rejects_layouts_that_do_not_fit() {
        let valid = layout(DXGI_FORMAT_R8G8B8A8_UNORM);
        assert!(valid.to_frame(&PIXELS[..15]).is_none());
        assert!(Layout { pitch: 3, ..valid }.byte_len().is_none());
        assert!(Layout { width: 0, ..valid }.byte_len().is_none());
        assert!(
            Layout {
                height: u32::MAX,
                pitch: u32::MAX,
                ..valid
            }
            .byte_len()
            .is_none()
        );
        assert!(layout(DXGI_FORMAT_B5G6R5_UNORM).to_frame(&PIXELS).is_none());
    }

    #[test]
    fn only_a_completely_black_frame_is_black() {
        let mut frame = Frame {
            width: 2,
            height: 1,
            rgba: vec![0, 0, 0, 255, 0, 0, 0, 255],
        };
        assert!(frame.is_black());
        frame.rgba[5] = 1;
        assert!(!frame.is_black());
    }
}
