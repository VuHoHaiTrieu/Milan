use std::time::{Duration, Instant};

use windows::{
    Graphics::{
        Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession},
        DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat},
        Imaging::SoftwareBitmap,
    },
    Win32::{
        Foundation::{HMODULE, HWND},
        Graphics::{
            Direct3D::D3D_DRIVER_TYPE_HARDWARE,
            Direct3D11::{D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION, D3D11CreateDevice},
            Dxgi::{IDXGIAdapter, IDXGIDevice},
        },
        System::WinRT::{
            Direct3D11::CreateDirect3D11DeviceFromDXGIDevice,
            Graphics::Capture::IGraphicsCaptureItemInterop,
        },
        UI::WindowsAndMessaging::GetWindowDisplayAffinity,
    },
    core::{Interface, factory},
};

use crate::{
    assistant::image_ocr::{self, OcrReading},
    desktop_com::WinRtApartment,
};

const FRAME_WAIT: Duration = Duration::from_millis(1200);
const POLL: Duration = Duration::from_millis(20);

fn capture_device() -> windows::core::Result<IDirect3DDevice> {
    let mut native = None;
    unsafe {
        D3D11CreateDevice(
            None::<&IDXGIAdapter>,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut native),
            None,
            None,
        )?;
        let native: IDXGIDevice = native.ok_or_else(windows::core::Error::empty)?.cast()?;
        CreateDirect3D11DeviceFromDXGIDevice(&native)?.cast()
    }
}

fn capture_bitmap(
    hwnd: HWND,
    check: &impl Fn() -> Result<(), &'static str>,
) -> Result<SoftwareBitmap, &'static str> {
    let mut affinity = 0;
    if unsafe { GetWindowDisplayAffinity(hwnd, &mut affinity) }.is_ok() && affinity != 0 {
        return Err("visual_protected");
    }
    if !GraphicsCaptureSession::IsSupported().unwrap_or(false) {
        return Err("visual_unavailable");
    }
    let api = factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()
        .map_err(|_| "visual_unavailable")?;
    let target: GraphicsCaptureItem =
        unsafe { api.CreateForWindow(hwnd) }.map_err(|_| "visual_unavailable")?;
    let size = target.Size().map_err(|_| "visual_unavailable")?;
    let width = u32::try_from(size.Width).map_err(|_| "visual_size")?;
    let height = u32::try_from(size.Height).map_err(|_| "visual_size")?;
    image_ocr::validate_bitmap(width, height, width.saturating_mul(height) as usize)
        .map_err(|_| "visual_size")?;
    let device = capture_device().map_err(|_| "visual_unavailable")?;
    let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
        &device,
        DirectXPixelFormat::B8G8R8A8UIntNormalized,
        1,
        size,
    )
    .map_err(|_| "visual_unavailable")?;
    let result = (|| {
        let session = pool
            .CreateCaptureSession(&target)
            .map_err(|_| "visual_unavailable")?;
        let result = (|| {
            session
                .SetIsCursorCaptureEnabled(false)
                .map_err(|_| "visual_unavailable")?;
            check()?;
            session.StartCapture().map_err(|_| "visual_unavailable")?;
            let deadline = Instant::now() + FRAME_WAIT;
            let frame = loop {
                check()?;
                if Instant::now() >= deadline {
                    return Err("visual_unavailable");
                }
                match pool.TryGetNextFrame() {
                    Ok(frame) => break frame,
                    Err(error) if error.code().is_ok() => std::thread::sleep(POLL),
                    Err(_) => return Err("visual_unavailable"),
                }
            };
            let result = (|| {
                let current = frame.ContentSize().map_err(|_| "visual_unavailable")?;
                if current.Width != size.Width || current.Height != size.Height {
                    return Err("target_changed");
                }
                let surface = frame.Surface().map_err(|_| "visual_unavailable")?;
                let copy = SoftwareBitmap::CreateCopyFromSurfaceAsync(&surface)
                    .map_err(|_| "visual_unavailable")?;
                while copy.Status().map_err(|_| "visual_unavailable")?.0 == 0 {
                    if let Err(error) = check() {
                        let _ = copy.Cancel();
                        return Err(error);
                    }
                    if Instant::now() >= deadline {
                        let _ = copy.Cancel();
                        return Err("visual_unavailable");
                    }
                    std::thread::sleep(POLL);
                }
                copy.GetResults().map_err(|_| "visual_unavailable")
            })();
            let _ = frame.Close();
            result
        })();
        let _ = session.Close();
        result
    })();
    let _ = pool.Close();
    result
}

pub(super) fn recognize_window(
    hwnd: HWND,
    tag: &str,
    deadline: Instant,
    check: impl Fn() -> Result<(), &'static str>,
) -> Result<OcrReading, &'static str> {
    let _apartment = WinRtApartment::enter().map_err(|_| "visual_unavailable")?;
    let bitmap = capture_bitmap(hwnd, &check)?;
    let result = image_ocr::recognize_bitmap(&bitmap, tag, deadline, || check().is_err());
    let _ = bitmap.Close();
    check()?;
    result
}
