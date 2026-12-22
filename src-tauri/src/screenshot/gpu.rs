use super::frame::{Frame, Layout};
use windows::{
    Win32::{
        Foundation::{HANDLE, HMODULE},
        Graphics::{
            Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_UNKNOWN},
            Direct3D11::{
                D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAP_READ,
                D3D11_MAPPED_SUBRESOURCE, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC,
                D3D11_USAGE_STAGING, D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext,
                ID3D11Texture2D,
            },
            Dxgi::{CreateDXGIFactory1, IDXGIAdapter, IDXGIAdapter1, IDXGIFactory1},
        },
    },
    core::{Interface, Result},
};

pub struct Gpu {
    pub device: ID3D11Device,
    context: ID3D11DeviceContext,
}

impl Gpu {
    pub fn new(adapter: Option<&IDXGIAdapter>) -> Result<Self> {
        let driver = if adapter.is_some() {
            D3D_DRIVER_TYPE_UNKNOWN
        } else {
            D3D_DRIVER_TYPE_HARDWARE
        };
        let mut device = None;
        let mut context = None;
        unsafe {
            D3D11CreateDevice(
                adapter,
                driver,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
        }
        Ok(Self {
            device: device.expect("D3D11 device"),
            context: context.expect("D3D11 context"),
        })
    }

    pub fn read(
        &self,
        texture: &ID3D11Texture2D,
        crop: Option<D3D11_BOX>,
        flipped: bool,
    ) -> Result<Option<Frame>> {
        let mut description = D3D11_TEXTURE2D_DESC::default();
        unsafe { texture.GetDesc(&mut description) };
        if let Some(crop) = crop {
            description.Width = crop.right - crop.left;
            description.Height = crop.bottom - crop.top;
        }
        description.MipLevels = 1;
        description.ArraySize = 1;
        description.Usage = D3D11_USAGE_STAGING;
        description.BindFlags = 0;
        description.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        description.MiscFlags = 0;

        let mut staging = None;
        unsafe {
            self.device
                .CreateTexture2D(&description, None, Some(&mut staging))?
        };
        let staging = staging.expect("staging texture");
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        unsafe {
            self.context.CopySubresourceRegion(
                &staging,
                0,
                0,
                0,
                0,
                texture,
                0,
                crop.as_ref().map(std::ptr::from_ref),
            );
            self.context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
        }
        let layout = Layout {
            width: description.Width,
            height: description.Height,
            pitch: mapped.RowPitch,
            format: description.Format,
            flipped,
        };
        let frame = layout.byte_len().and_then(|length| {
            layout.to_frame(unsafe {
                std::slice::from_raw_parts(mapped.pData.cast_const().cast(), length)
            })
        });
        unsafe { self.context.Unmap(&staging, 0) };
        Ok(frame)
    }
}

pub struct SharedTexture {
    gpu: Gpu,
    texture: ID3D11Texture2D,
}

impl SharedTexture {
    pub fn open(handle: HANDLE) -> Result<Option<Self>> {
        Ok(adapters()?.iter().find_map(|adapter| {
            let gpu = Gpu::new(Some(&adapter.cast().ok()?)).ok()?;
            let mut texture: Option<ID3D11Texture2D> = None;
            unsafe { gpu.device.OpenSharedResource(handle, &mut texture) }.ok()?;
            Some(Self {
                gpu,
                texture: texture?,
            })
        }))
    }

    pub fn read(&self, flipped: bool) -> Result<Option<Frame>> {
        self.gpu.read(&self.texture, None, flipped)
    }
}

fn adapters() -> Result<Vec<IDXGIAdapter1>> {
    let factory: IDXGIFactory1 = unsafe { CreateDXGIFactory1()? };
    Ok((0..)
        .map_while(|index| unsafe { factory.EnumAdapters1(index) }.ok())
        .collect())
}
