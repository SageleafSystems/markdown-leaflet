// SPDX-License-Identifier: GPL-3.0-or-later
//! Rasterizing an already-rendered diagram SVG to a bitmap, off the UI thread, without ever
//! handing the SVG to `iced` — its wgpu renderer parses and rasterizes SVG synchronously during
//! layout and draw, which this module exists to avoid. Nothing here knows about `merman`; it
//! rasterizes whatever SVG text it is given.

use crate::domain::images::Decoded;
use std::sync::Arc;

/// A rasterized side longer than this is refused. Bounds the pixel buffer regardless of how a
/// diagram's natural size, zoom and display scale combine.
pub const MAX_RASTER_SIDE: u32 = 4096;

#[derive(Debug, thiserror::Error)]
pub enum RasterError {
    #[error("the diagram SVG could not be parsed: {0}")]
    InvalidSvg(String),
    #[error("the diagram would be too large to draw")]
    TooLarge,
}

/// Rasterizes `svg` at `scale` (natural size × zoom × display scale, decided by the caller) using
/// `fonts` for every glyph. Resolves no external reference: an `xlink:href`/`href` naming
/// anything but a `data:` URI draws nothing, closing the local-file read usvg's default resolver
/// otherwise allows (the same concern `domain::images::check_svg` guards against for
/// user-supplied SVGs, enforced here by construction instead of by inspecting source text).
pub fn rasterize(
    svg: &str,
    scale: f32,
    fonts: &Arc<fontdb::Database>,
) -> Result<Decoded, RasterError> {
    let options = usvg::Options {
        fontdb: fonts.clone(),
        image_href_resolver: usvg::ImageHrefResolver {
            resolve_string: Box::new(|_href, _opt| None),
            ..usvg::ImageHrefResolver::default()
        },
        ..usvg::Options::default()
    };
    let tree = usvg::Tree::from_str(svg, &options)
        .map_err(|error| RasterError::InvalidSvg(error.to_string()))?;
    let size = tree.size();
    let width = (size.width() * scale).ceil().max(1.0);
    let height = (size.height() * scale).ceil().max(1.0);
    #[allow(clippy::cast_precision_loss)]
    let max_side = MAX_RASTER_SIDE as f32;
    if width > max_side || height > max_side {
        return Err(RasterError::TooLarge);
    }
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let (width, height) = (width as u32, height as u32);
    let mut pixmap = tiny_skia::Pixmap::new(width, height).ok_or(RasterError::TooLarge)?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let rgba = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let straight = pixel.demultiply();
            [
                straight.red(),
                straight.green(),
                straight.blue(),
                straight.alpha(),
            ]
        })
        .collect();
    Ok(Decoded::Raster {
        width,
        height,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_fonts() -> Arc<fontdb::Database> {
        Arc::new(fontdb::Database::new())
    }

    const SQUARE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="100" height="50"><rect width="100" height="50" fill="#ff0000"/></svg>"##;

    #[test]
    fn bitmap_dimensions_follow_the_scale() {
        let Decoded::Raster { width, height, .. } =
            rasterize(SQUARE_SVG, 1.0, &empty_fonts()).unwrap()
        else {
            panic!("expected a raster image");
        };
        assert_eq!((width, height), (100, 50));

        let Decoded::Raster { width, height, .. } =
            rasterize(SQUARE_SVG, 2.0, &empty_fonts()).unwrap()
        else {
            panic!("expected a raster image");
        };
        assert_eq!((width, height), (200, 100));
    }

    #[test]
    fn a_scale_past_the_cap_is_refused() {
        let huge_scale = f32::from(u16::MAX);
        assert!(matches!(
            rasterize(SQUARE_SVG, huge_scale, &empty_fonts()),
            Err(RasterError::TooLarge)
        ));
    }

    #[test]
    fn invalid_svg_is_rejected() {
        assert!(matches!(
            rasterize("not an svg", 1.0, &empty_fonts()),
            Err(RasterError::InvalidSvg(_))
        ));
    }

    #[test]
    fn an_svg_referencing_a_local_file_draws_nothing_from_it() {
        let dir = crate::testutil::scratch_dir("raster-local-file");
        let target = dir.join("secret.png");
        image::RgbaImage::from_pixel(4, 4, image::Rgba([1, 2, 3, 255]))
            .save(&target)
            .unwrap();
        let svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="4" height="4"><image width="4" height="4" xlink:href="{}"/></svg>"#,
            target.display()
        );
        let Decoded::Raster { rgba, .. } = rasterize(&svg, 1.0, &empty_fonts()).unwrap() else {
            panic!("expected a raster image");
        };
        // Nothing from the referenced file (distinctive color [1, 2, 3]) made it into the
        // output: every pixel is fully transparent, since the <image> had nothing else to draw.
        assert!(
            rgba.as_chunks::<4>()
                .0
                .iter()
                .all(|pixel| pixel == &[0, 0, 0, 0]),
            "local file content leaked into the rasterized output: {rgba:?}"
        );
    }

    #[test]
    fn opaque_fill_demultiplies_to_the_source_color() {
        let Decoded::Raster { rgba, width, .. } =
            rasterize(SQUARE_SVG, 1.0, &empty_fonts()).unwrap()
        else {
            panic!("expected a raster image");
        };
        let middle = (width as usize / 2 + (25 * width as usize)) * 4;
        assert_eq!(&rgba[middle..middle + 4], &[255, 0, 0, 255]);
    }
}
