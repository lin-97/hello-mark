mod cosmic_text_system;
mod wgpu_atlas;
mod wgpu_context;
mod wgpu_renderer;

pub use cosmic_text_system::*;
pub use wgpu;
pub use wgpu_atlas::*;
pub use wgpu_context::*;
#[cfg(all(
    not(target_family = "wasm"),
    any(test, feature = "bench-support", feature = "test-support")
))]
pub use wgpu_renderer::WgpuHeadlessRenderer;
// HelloMark: keep the upstream GPU renderer on hardware-backed desktops.
pub use wgpu_renderer::{GpuContext, WgpuSurfaceConfig};
#[cfg(not(target_os = "linux"))]
pub use wgpu_renderer::WgpuRenderer;
#[cfg(target_os = "linux")]
mod software;
#[cfg(target_os = "linux")]
pub use software::Renderer as WgpuRenderer;
