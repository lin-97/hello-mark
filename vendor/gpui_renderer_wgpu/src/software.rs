//! HelloMark X11 backend. Decide before wgpu enumerates devices: on a VM, even
//! enumeration loads Mesa's LLVM JIT and allocates a software Vulkan swapchain.
mod atlas;
mod paint;

use crate::{CompositorGpuHint, GpuContext, WgpuSurfaceConfig, wgpu_renderer::WgpuRenderer};
use anyhow::{Context, Result, ensure};
use gpui::{DevicePixels, GpuSpecs, PlatformAtlas, Scene, Size};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawWindowHandle};
use std::{env, fmt::Debug, path::Path, sync::Arc};
use tiny_skia::Pixmap;
use x11rb::{
    connection::{Connection, RequestConnection},
    protocol::xproto::{ConnectionExt, CreateGCAux, ImageFormat},
    rust_connection::RustConnection,
};

fn use_software() -> bool {
    match env::var("HELLOMARK_RENDERER").as_deref() {
        Ok("gpu") => return false,
        Ok("cpu") => return true,
        _ => {}
    }
    // Keep explicit driver choices and hardware rendering on native and WSL desktops.
    if [
        "GPUI_DEVICE_ID",
        "VK_DRIVER_FILES",
        "VK_ICD_FILENAMES",
        "GALLIUM_DRIVER",
    ]
    .iter()
    .any(|key| env::var_os(key).is_some())
        || Path::new("/dev/nvidia0").exists()
        || Path::new("/dev/dxg").exists()
    {
        return false;
    }
    match std::fs::read_dir("/dev/dri") {
        Ok(mut devices) => !devices
            .any(|d| d.is_ok_and(|d| d.file_name().as_encoded_bytes().starts_with(b"renderD"))),
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

pub struct Renderer(Backend);

enum Backend {
    Hardware(Box<WgpuRenderer>),
    Software(Box<X11Canvas>),
}

impl Renderer {
    pub fn new<W: HasWindowHandle + HasDisplayHandle + Debug + Send + Sync + Clone + 'static>(
        context: GpuContext,
        window: &W,
        config: WgpuSurfaceConfig,
        hint: Option<CompositorGpuHint>,
    ) -> Result<Self> {
        if let RawWindowHandle::Xcb(handle) = window
            .window_handle()
            .map_err(|e| anyhow::anyhow!("{e}"))?
            .as_raw()
            && use_software()
        {
            match X11Canvas::new(handle.window.get(), config.size) {
                Ok(canvas) => return Ok(Self(Backend::Software(Box::new(canvas)))),
                Err(error) => log::warn!("X11 canvas unavailable: {error}"),
            }
        }
        WgpuRenderer::new(context, window, config, hint)
            .map(|gpu| Self(Backend::Hardware(Box::new(gpu))))
    }

    pub fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        match &self.0 {
            Backend::Hardware(gpu) => gpu.sprite_atlas().clone(),
            Backend::Software(cpu) => cpu.atlas.clone(),
        }
    }

    pub fn update_drawable_size(&mut self, size: Size<DevicePixels>) {
        match &mut self.0 {
            Backend::Hardware(gpu) => gpu.update_drawable_size(size),
            Backend::Software(cpu) => cpu.resize(size),
        }
    }

    pub fn draw(&mut self, scene: &Scene) -> bool {
        match &mut self.0 {
            Backend::Hardware(gpu) => gpu.draw(scene),
            Backend::Software(cpu) => {
                if let Err(error) = cpu.draw(scene) {
                    log::error!("X11 frame failed: {error}");
                    return false;
                }
                true
            }
        }
    }

    pub fn set_subpixel_layout(&mut self, is_bgr: bool) {
        if let Backend::Hardware(gpu) = &mut self.0 {
            gpu.set_subpixel_layout(is_bgr);
        }
    }

    pub fn update_transparency(&mut self, transparent: bool) {
        if let Backend::Hardware(gpu) = &mut self.0 {
            gpu.update_transparency(transparent);
        }
    }

    pub fn gpu_specs(&self) -> Option<GpuSpecs> {
        match &self.0 {
            Backend::Hardware(gpu) => gpu.gpu_specs(),
            Backend::Software(_) => None,
        }
    }

    pub fn max_texture_size(&self) -> u32 {
        match &self.0 {
            Backend::Hardware(gpu) => gpu.max_texture_size(),
            Backend::Software(_) => 8192,
        }
    }

    pub fn device_lost(&self) -> bool {
        matches!(&self.0, Backend::Hardware(gpu) if gpu.device_lost())
    }

    pub fn recover<
        W: HasWindowHandle + HasDisplayHandle + Debug + Send + Sync + Clone + 'static,
    >(
        &mut self,
        window: &W,
    ) -> Result<()> {
        if let Backend::Hardware(gpu) = &mut self.0 {
            gpu.recover(window)?;
        }
        Ok(())
    }

    pub fn needs_redraw(&mut self) -> bool {
        match &mut self.0 {
            Backend::Hardware(gpu) => gpu.needs_redraw(),
            Backend::Software(_) => false,
        }
    }
}

// Use a separate connection for blits so GPUI remains the only reader of its X event queue.
struct X11Canvas {
    connection: RustConnection,
    window: u32,
    gc: u32,
    depth: u8,
    pixels: Pixmap,
    atlas: Arc<atlas::Atlas>,
}

impl X11Canvas {
    fn new(window: u32, size: Size<DevicePixels>) -> Result<Self> {
        let (connection, _) = x11rb::connect(None)?;
        let depth = connection.get_geometry(window)?.reply()?.depth;
        let setup = connection.setup();
        ensure!(
            setup.image_byte_order == x11rb::protocol::xproto::ImageOrder::LSB_FIRST
                && matches!(depth, 24 | 32)
                && setup
                    .pixmap_formats
                    .iter()
                    .any(|f| f.depth == depth && f.bits_per_pixel == 32),
            "unsupported X11 pixel format"
        );
        let gc = connection.generate_id()?;
        connection
            .create_gc(gc, window, &CreateGCAux::new())?
            .check()?;
        let pixels =
            Pixmap::new(size.width.0 as u32, size.height.0 as u32).context("invalid X11 size")?;
        Ok(Self {
            connection,
            window,
            gc,
            depth,
            pixels,
            atlas: Arc::default(),
        })
    }

    fn resize(&mut self, size: Size<DevicePixels>) {
        let (width, height) = (size.width.0 as u32, size.height.0 as u32);
        if (width, height) != (self.pixels.width(), self.pixels.height())
            && let Some(pixels) = Pixmap::new(width, height)
        {
            self.pixels = pixels;
        }
    }

    fn draw(&mut self, scene: &Scene) -> Result<()> {
        paint::scene(&mut self.pixels, &self.atlas, scene);
        let width = self.pixels.width() as usize;
        let stride = width * 4;
        // Split only between scanlines and reserve the PutImage and BigRequests headers.
        let rows = (self.connection.maximum_request_bytes() - 28) / stride;
        for (i, data) in self.pixels.data().chunks(rows * stride).enumerate() {
            self.connection
                .put_image(
                    ImageFormat::Z_PIXMAP,
                    self.window,
                    self.gc,
                    width as u16,
                    (data.len() / stride) as u16,
                    0,
                    (i * rows) as i16,
                    0,
                    self.depth,
                    data,
                )?
                .ignore_error();
        }
        self.connection.flush()?;
        Ok(())
    }
}
