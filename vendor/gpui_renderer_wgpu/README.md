# GPUI renderer for HelloMark

Upstream [gpui_renderer_wgpu 0.3.0](https://crates.io/crates/gpui_renderer_wgpu/0.3.0) from Zed Industries. The original Apache-2.0 license is in [LICENSE-APACHE](LICENSE-APACHE). The published archive has SHA-256 `4e18c61ed6fc8c58788a14d847138a601f80e35298c7a51c03e5063624ab1a60`. Only the normalized manifest, library sources and license are included.

HelloMark adds a Linux X11 CPU backend in `src/software` and `src/software.rs`. GPUI 0.3.0 constructs the concrete renderer directly, so the Cargo patch changes the exported renderer on Linux and keeps surface configuration in the original GPU implementation. The text system and shaders remain upstream. On upgrade, compare the platform window's renderer calls, atlas tile formats and scene primitives before applying the patch. HelloMark uses solid fills, atlas icons, text, images and underlines. It does not use custom vector paths or embedded native views in its X11 editor.
