//! NVIDIA RTX Video Super Resolution for the whole screen (F9 setting).
//!
//! The game's 640x480 frame goes through the Direct3D 11 video processor, scaled to the
//! window, with NVIDIA's super resolution extension switched on (the same driver
//! feature video players use). On other GPUs, or with "RTX Video Enhancement / Super
//! resolution" off in the NVIDIA app, the video processor still scales, just without
//! the AI. If any step fails the mod draws the usual way.

use std::sync::Mutex;

use windows::core::{Interface, GUID};
use windows::Win32::Foundation::{HMODULE, HWND, RECT};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;

use crate::log;

/// NVIDIA's video processor extension (as used by video players for RTX VSR).
const NV_PPE: GUID = GUID::from_values(0xd43ce1b3, 0x1f4b, 0x48ac, [0xba, 0xee, 0xc3, 0xc2, 0x53, 0x75, 0xe6, 0xf7]);

#[repr(C)]
struct NvStreamExt {
    version: u32,
    method: u32,
    enable: u32,
}

struct State {
    hwnd: isize,
    iw: u32,
    ih: u32,
    ow: u32,
    oh: u32,
    ctx: ID3D11DeviceContext,
    vctx: ID3D11VideoContext,
    swap: IDXGISwapChain,
    vp: ID3D11VideoProcessor,
    input: ID3D11Texture2D,
    in_view: ID3D11VideoProcessorInputView,
    out_view: ID3D11VideoProcessorOutputView,
}

// The COM objects are used under the mutex only.
unsafe impl Send for State {}

static STATE: Mutex<Option<State>> = Mutex::new(None);
static FAILED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn create(hwnd: HWND, iw: u32, ih: u32, ow: u32, oh: u32) -> windows::core::Result<State> {
    unsafe {
        let mut dev: Option<ID3D11Device> = None;
        let mut ctx: Option<ID3D11DeviceContext> = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            HMODULE::default(),
            D3D11_CREATE_DEVICE_VIDEO_SUPPORT | D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut dev),
            None,
            Some(&mut ctx),
        )?;
        let dev = dev.unwrap();
        let ctx = ctx.unwrap();
        let vdev: ID3D11VideoDevice = dev.cast()?;
        let vctx: ID3D11VideoContext = ctx.cast()?;

        let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
        let desc = DXGI_SWAP_CHAIN_DESC {
            BufferDesc: DXGI_MODE_DESC {
                Width: ow,
                Height: oh,
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                ..Default::default()
            },
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 1,
            OutputWindow: hwnd,
            Windowed: true.into(),
            SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
            Flags: 0,
        };
        let mut swap: Option<IDXGISwapChain> = None;
        factory.CreateSwapChain(&dev, &desc, &mut swap).ok()?;
        let swap = swap.unwrap();
        let _ = factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER | DXGI_MWA_NO_WINDOW_CHANGES);
        let back: ID3D11Texture2D = swap.GetBuffer(0)?;

        let content = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
            InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
            InputFrameRate: DXGI_RATIONAL { Numerator: 60, Denominator: 1 },
            InputWidth: iw,
            InputHeight: ih,
            OutputFrameRate: DXGI_RATIONAL { Numerator: 60, Denominator: 1 },
            OutputWidth: ow,
            OutputHeight: oh,
            Usage: D3D11_VIDEO_USAGE_PLAYBACK_NORMAL,
        };
        let en = vdev.CreateVideoProcessorEnumerator(&content)?;
        let vp = vdev.CreateVideoProcessor(&en, 0)?;

        let td = D3D11_TEXTURE2D_DESC {
            Width: iw,
            Height: ih,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let mut input: Option<ID3D11Texture2D> = None;
        dev.CreateTexture2D(&td, None, Some(&mut input))?;
        let input = input.unwrap();

        let ivd = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
            FourCC: 0,
            ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
            Anonymous: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_VPIV { MipSlice: 0, ArraySlice: 0 } },
        };
        let mut in_view = None;
        vdev.CreateVideoProcessorInputView(&input, &en, &ivd, Some(&mut in_view))?;
        let ovd = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
            ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
            Anonymous: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_VPOV { MipSlice: 0 } },
        };
        let mut out_view = None;
        vdev.CreateVideoProcessorOutputView(&back, &en, &ovd, Some(&mut out_view))?;

        let ext = NvStreamExt { version: 1, method: 2, enable: 1 };
        let r = vctx.VideoProcessorSetStreamExtension(&vp, 0, &NV_PPE, size_of::<NvStreamExt>() as u32, &ext as *const _ as *const _);
        log::line(&format!(
            "RTX Video Super Resolution: {iw}x{ih} -> {ow}x{oh}, NVIDIA extension {}",
            if r == 0 { "on" } else { "not available (plain scaling)" }
        ));
        Ok(State {
            hwnd: hwnd.0 as isize,
            iw,
            ih,
            ow,
            oh,
            ctx,
            vctx,
            swap,
            vp,
            input,
            in_view: in_view.unwrap(),
            out_view: out_view.unwrap(),
        })
    }
}

/// Shows a frame (0x00RRGGBB, iw x ih) scaled to the window. False if RTX VSR is off or
/// failed; the caller then draws the usual way.
pub fn present(hwnd: *mut core::ffi::c_void, frame: &[u32], iw: u32, ih: u32) -> bool {
    if !crate::settings::rtx_vsr() || FAILED.load(std::sync::atomic::Ordering::Relaxed) {
        if !crate::settings::rtx_vsr() {
            *STATE.lock().unwrap() = None;
        }
        return false;
    }
    let mut rc = RECT::default();
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(HWND(hwnd), &mut rc);
    }
    let (ow, oh) = (rc.right.max(1) as u32, rc.bottom.max(1) as u32);
    let mut st = STATE.lock().unwrap();
    let stale = st.as_ref().is_none_or(|s| s.hwnd != hwnd as isize || s.iw != iw || s.ih != ih || s.ow != ow || s.oh != oh);
    if stale {
        *st = None;
        match create(HWND(hwnd), iw, ih, ow, oh) {
            Ok(s) => *st = Some(s),
            Err(e) => {
                log::line(&format!("RTX Video Super Resolution: could not start ({e}); drawing the usual way"));
                FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
                return false;
            }
        }
    }
    let s = st.as_ref().unwrap();
    unsafe {
        s.ctx.UpdateSubresource(&s.input, 0, None, frame.as_ptr() as *const _, iw * 4, 0);
        let src = RECT { left: 0, top: 0, right: iw as i32, bottom: ih as i32 };
        let dst = RECT { left: 0, top: 0, right: ow as i32, bottom: oh as i32 };
        s.vctx.VideoProcessorSetStreamSourceRect(&s.vp, 0, true, Some(&src));
        s.vctx.VideoProcessorSetStreamDestRect(&s.vp, 0, true, Some(&dst));
        s.vctx.VideoProcessorSetOutputTargetRect(&s.vp, true, Some(&dst));
        let stream = D3D11_VIDEO_PROCESSOR_STREAM {
            Enable: true.into(),
            pInputSurface: std::mem::ManuallyDrop::new(Some(s.in_view.clone())),
            ..Default::default()
        };
        let streams = [stream];
        let r = s.vctx.VideoProcessorBlt(&s.vp, &s.out_view, 0, &streams);
        let [mut stream] = streams;
        std::mem::ManuallyDrop::drop(&mut stream.pInputSurface);
        if let Err(e) = r {
            log::line(&format!("RTX Video Super Resolution: blit failed ({e}); drawing the usual way"));
            FAILED.store(true, std::sync::atomic::Ordering::Relaxed);
            return false;
        }
        let _ = s.swap.Present(0, DXGI_PRESENT(0));
    }
    true
}
