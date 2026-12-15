use super::atlas::Atlas;
use gpui::{AtlasTile, Bounds, Hsla, PrimitiveBatch, ScaledPixels, Scene};
use tiny_skia::{
    FillRule, FilterQuality, Paint, PathBuilder, Pattern, Pixmap, PixmapRef, Rect, SpreadMode,
    Transform,
};

type BoxPx = Bounds<ScaledPixels>;

fn rect(b: BoxPx) -> Option<Rect> {
    Rect::from_xywh(b.origin.x.0, b.origin.y.0, b.size.width.0, b.size.height.0)
}

// The canvas goes straight to a little-endian X11 visual, so every painter uses B,G,R,A.
fn bgra(color: Hsla) -> [u8; 4] {
    let c = color.to_rgb();
    [c.b, c.g, c.r, c.a].map(|v| (v * 255.).round() as u8)
}

fn fill(pixels: &mut Pixmap, r: Rect, radius: f32, color: Hsla) {
    if color.a == 0. {
        return;
    }
    let mut paint = Paint::default();
    let [b, g, r8, a] = bgra(color);
    paint.set_color_rgba8(b, g, r8, a);
    let d = radius.min(r.width() * 0.5).min(r.height() * 0.5);
    if d <= 0. {
        paint.anti_alias = false;
        pixels.fill_rect(r, &paint, Transform::identity(), None);
        return;
    }
    let (x, y, w, h) = (r.left(), r.top(), r.right(), r.bottom());
    let mut p = PathBuilder::new();
    p.move_to(x + d, y);
    p.line_to(w - d, y);
    p.quad_to(w, y, w, y + d);
    p.line_to(w, h - d);
    p.quad_to(w, h, w - d, h);
    p.line_to(x + d, h);
    p.quad_to(x, h, x, h - d);
    p.line_to(x, y + d);
    p.quad_to(x, y, x + d, y);
    p.close();
    if let Some(path) = p.finish() {
        pixels.fill_path(
            &path,
            &paint,
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

fn quad(pixels: &mut Pixmap, q: &gpui::Quad) {
    let Some(clip) = rect(q.content_mask.bounds) else {
        return;
    };
    let Some(bounds) = rect(q.bounds).and_then(|r| r.intersect(&clip)) else {
        return;
    };
    let radius = q.corner_radii.top_left.0;
    let edges = q.border_widths;
    let (l, t, r, b) = (edges.left.0, edges.top.0, edges.right.0, edges.bottom.0);
    let background = q.background.as_solid().unwrap_or_default();
    if q.border_color.a > 0. && l > 0. && l == t && l == r && l == b && background.a == 1. {
        fill(pixels, bounds, radius, q.border_color);
        if let Some(inner) = bounds.inset(l, t) {
            fill(pixels, inner, radius - l, background);
        }
        return;
    }
    fill(pixels, bounds, radius, background);
    if q.border_color.a == 0. {
        return;
    }
    let (x, y, w, h) = (
        q.bounds.left().0,
        q.bounds.top().0,
        q.bounds.right().0,
        q.bounds.bottom().0,
    );
    for (x0, y0, x1, y1) in [
        (x, y, x + l, h),
        (x, y, w, y + t),
        (w - r, y, w, h),
        (x, h - b, w, h),
    ] {
        if x1 > x0
            && y1 > y0
            && let Some(edge) = Rect::from_ltrb(x0, y0, x1, y1).and_then(|r| r.intersect(&clip))
        {
            fill(pixels, edge, 0., q.border_color);
        }
    }
}

// Glyphs at device scale can blend directly into visible rows.
fn glyph(
    pixels: &mut Pixmap,
    bounds: BoxPx,
    clip: BoxPx,
    tile: AtlasTile,
    bytes: &[u8],
    color: Hsla,
) {
    let x = bounds.left().0.round() as i32;
    let y = bounds.top().0.round() as i32;
    let width = tile.bounds.size.width.0;
    let height = tile.bounds.size.height.0;
    let stride = pixels.width() as i32;
    let left = x.max(0).max(clip.left().0.round() as i32);
    let top = y.max(0).max(clip.top().0.round() as i32);
    let right = (x + width).min(stride).min(clip.right().0.round() as i32);
    let bottom = (y + height)
        .min(pixels.height() as i32)
        .min(clip.bottom().0.round() as i32);
    if left >= right || top >= bottom {
        return;
    }
    let c = bgra(color).map(u32::from);
    let data = pixels.data_mut();
    let channels = if tile.texture_id.kind == gpui::AtlasTextureKind::Subpixel {
        4
    } else {
        1
    };
    for row in top..bottom {
        let offset = (row * stride + left) as usize * 4;
        let start = ((row - y) * width + left - x) as usize * channels;
        let dst = &mut data[offset..offset + (right - left) as usize * 4];
        for (pixel, mask) in dst
            .chunks_exact_mut(4)
            .zip(bytes[start..].iter().step_by(channels))
        {
            if *mask == 0 {
                continue;
            }
            let a = (*mask as u32 * c[3] + 127) / 255;
            for k in 0..3 {
                pixel[k] = ((c[k] * a + pixel[k] as u32 * (255 - a) + 127) / 255) as u8;
            }
            pixel[3] = 255;
        }
    }
}

fn monochrome(pixels: &mut Pixmap, s: &gpui::MonochromeSprite, bytes: &[u8]) {
    let size = s.tile.bounds.size;
    if s.transformation == gpui::TransformationMatrix::unit()
        && s.bounds.size.width.0 == size.width.0 as f32
        && s.bounds.size.height.0 == size.height.0 as f32
    {
        glyph(
            pixels,
            s.bounds,
            s.content_mask.bounds,
            s.tile,
            bytes,
            s.color,
        );
        return;
    }
    // SVGs are supersampled. Their atlas dimensions are larger than their layout box.
    let c = bgra(s.color).map(u32::from);
    let mut tinted = Vec::with_capacity(bytes.len() * 4);
    for &coverage in bytes {
        let a = (coverage as u32 * c[3] + 127) / 255;
        for channel in &c[..3] {
            tinted.push(((*channel * a + 127) / 255) as u8);
        }
        tinted.push(a as u8);
    }
    image(
        pixels,
        s.bounds,
        s.content_mask.bounds,
        s.tile,
        &tinted,
        1.,
        s.transformation,
    );
}

fn image(
    pixels: &mut Pixmap,
    bounds: BoxPx,
    clip: BoxPx,
    tile: AtlasTile,
    bytes: &[u8],
    opacity: f32,
    matrix: gpui::TransformationMatrix,
) {
    let size = tile.bounds.size;
    let Some(src) = PixmapRef::from_bytes(bytes, size.width.0 as u32, size.height.0 as u32) else {
        return;
    };
    let Some(dest) = rect(bounds) else {
        return;
    };
    let [[xx, xy], [yx, yy]] = matrix.rotation_scale;
    let [tx, ty] = matrix.translation;
    let affine = Transform::from_row(xx, yx, xy, yy, tx, ty);
    let Some(visible) = rect(clip).and_then(|clip| dest.transform(affine)?.intersect(&clip)) else {
        return;
    };
    let transform = affine.pre_concat(Transform::from_row(
        dest.width() / src.width() as f32,
        0.,
        0.,
        dest.height() / src.height() as f32,
        dest.left(),
        dest.top(),
    ));
    let paint = Paint {
        shader: Pattern::new(
            src,
            SpreadMode::Pad,
            FilterQuality::Bilinear,
            opacity,
            transform,
        ),
        ..Paint::default()
    };
    pixels.fill_rect(visible, &paint, Transform::identity(), None);
}

pub(super) fn scene(pixels: &mut Pixmap, atlas: &Atlas, scene: &Scene) {
    let state = atlas.state.lock();
    let tiles = &state.backend.data;
    for batch in scene.batches() {
        match batch {
            PrimitiveBatch::Quads(range) => {
                for q in &scene.quads[range] {
                    quad(pixels, q);
                }
            }
            PrimitiveBatch::Underlines(range) => {
                for line in &scene.underlines[range] {
                    if let Some(b) = rect(line.bounds)
                        .and_then(|r| r.intersect(&rect(line.content_mask.bounds)?))
                    {
                        fill(pixels, b, 0., line.color);
                    }
                }
            }
            PrimitiveBatch::Shadows(range) => {
                for shadow in &scene.shadows[range] {
                    if let Some(b) = rect(shadow.shape_bounds) {
                        for i in 0..6 {
                            let offset = shadow.blur_radius.0 * (i as f32 / 5.);
                            if let Some(r) = b.outset(offset, offset) {
                                fill(
                                    pixels,
                                    r,
                                    shadow.shape_corner_radii.top_left.0 + offset,
                                    shadow.color.opacity(1. / 6.),
                                );
                            }
                        }
                    }
                }
            }
            PrimitiveBatch::MonochromeSprites { texture_id, range } => {
                if let Some(bytes) = tiles.get(&texture_id) {
                    for s in &scene.monochrome_sprites[range] {
                        monochrome(pixels, s, bytes);
                    }
                }
            }
            PrimitiveBatch::SubpixelSprites { texture_id, range } => {
                if let Some(bytes) = tiles.get(&texture_id) {
                    for s in &scene.subpixel_sprites[range] {
                        glyph(
                            pixels,
                            s.bounds,
                            s.content_mask.bounds,
                            s.tile,
                            bytes,
                            s.color,
                        );
                    }
                }
            }
            PrimitiveBatch::PolychromeSprites { texture_id, range } => {
                if let Some(bytes) = tiles.get(&texture_id) {
                    for s in &scene.polychrome_sprites[range] {
                        image(
                            pixels,
                            s.bounds,
                            s.content_mask.bounds,
                            s.tile,
                            bytes,
                            s.opacity,
                            gpui::TransformationMatrix::unit(),
                        );
                    }
                }
            }
            // HelloMark paints icons as SVG atlas sprites. No embedded views or vector paths.
            PrimitiveBatch::Paths(_)
            | PrimitiveBatch::Surfaces(_)
            | PrimitiveBatch::NativeViews(_) => {}
        }
    }
}
