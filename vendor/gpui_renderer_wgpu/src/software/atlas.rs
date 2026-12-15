//! Keep GPUI's glyph/image eviction policy but retain the rasterizer's bytes on the CPU.
use anyhow::{Result, ensure};
use gpui::{
    AtlasBackend, AtlasInvalidationFlag, AtlasKey, AtlasState, AtlasTextureId, AtlasTextureKind,
    AtlasTile, Bounds, DevicePixels, PlatformAtlas, Size, TileId,
};
use gpui_util::collections::FxHashMap;
use parking_lot::Mutex;
use std::borrow::Cow;

pub(super) struct Atlas {
    pub state: Mutex<AtlasState<Bitmaps>>,
    invalidated: AtlasInvalidationFlag,
}

impl Default for Atlas {
    fn default() -> Self {
        let state = AtlasState::default();
        let invalidated = state.glyphs_invalidated_flag();
        Self {
            state: Mutex::new(state),
            invalidated,
        }
    }
}

#[derive(Default)]
pub(super) struct Bitmaps {
    next: u32,
    pub data: FxHashMap<AtlasTextureId, Box<[u8]>>,
}

impl AtlasBackend for Bitmaps {
    fn insert(
        &mut self,
        kind: AtlasTextureKind,
        _: bool,
        size: Size<DevicePixels>,
        data: &[u8],
    ) -> Result<AtlasTile> {
        let channels = if kind == AtlasTextureKind::Monochrome {
            1
        } else {
            4
        };
        ensure!(
            data.len() == size.width.0 as usize * size.height.0 as usize * channels,
            "invalid sprite dimensions"
        );
        self.next += 1;
        let texture_id = AtlasTextureId {
            index: self.next,
            kind,
        };
        let mut pixels: Box<[u8]> = data.into();
        // Color glyphs and images arrive as straight BGRA. tiny-skia blends premultiplied pixels.
        if kind == AtlasTextureKind::Polychrome {
            for p in pixels.chunks_exact_mut(4) {
                let alpha = p[3] as u16;
                for c in &mut p[..3] {
                    *c = ((*c as u16 * alpha + 127) / 255) as u8;
                }
            }
        }
        self.data.insert(texture_id, pixels);
        Ok(AtlasTile {
            texture_id,
            tile_id: TileId(self.next),
            padding: 0,
            bounds: Bounds {
                origin: Default::default(),
                size,
            },
        })
    }

    fn remove(&mut self, tile: AtlasTile) {
        self.data.remove(&tile.texture_id);
    }

    fn texture_bytes(&self, id: AtlasTextureId) -> usize {
        self.data.get(&id).map_or(0, |data| data.len())
    }
}

impl PlatformAtlas for Atlas {
    fn get_or_insert_with<'a>(
        &self,
        key: AtlasKey,
        build: &mut dyn FnMut() -> Result<Option<(Size<DevicePixels>, Cow<'a, [u8]>)>>,
    ) -> Result<Option<AtlasTile>> {
        self.state.lock().get_or_insert_with(key, build)
    }

    fn remove(&self, key: &AtlasKey) {
        self.state.lock().remove(key);
    }

    fn remove_where(&self, predicate: &mut dyn FnMut(&AtlasKey) -> bool) {
        self.state.lock().remove_where(predicate);
    }

    fn texture_bytes(&self, texture_id: AtlasTextureId) -> usize {
        self.state.lock().texture_bytes(texture_id)
    }

    fn take_glyphs_invalidated(&self) -> bool {
        self.invalidated.take()
    }
}
