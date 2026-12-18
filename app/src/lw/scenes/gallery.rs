//! S12 gallery (REF L3101-3141): a 136x68 photo panned inside the 128x64 window by a slow
//! triangle drift, resolving in with a block transition. Captions are never drawn, so the scene
//! has no text and nothing can cross the seam. The strip is the bottom rows snapped to the
//! photo's palette. Parity: `gal-*`.

use super::{FrameCtx, Scene, SceneFlags};
use crate::lw::data::LwData;
use crate::lw::gfx::canvas::Canvas;
use crate::lw::gfx::color::Rgb;
use crate::lw::gfx::tween::tri;
use crate::lw::image::{Indexed, Slot, GAL_H, GAL_W};
use crate::lw::m;
use std::sync::Arc;
use std::time::Duration;

pub const NICE: u32 = 6;
/// An image older than this no longer earns a slot in the loop.
pub const FRESH: Duration = Duration::from_secs(12 * 3600);
/// Pan period reset (REF `st.ent`).
const CYCLE: f64 = 24.0;

#[derive(Clone, Debug, PartialEq)]
pub struct GalleryView {
    pub img: Arc<Indexed>,
    /// Photo treatment (tone curve, no lint/floor/boost). Off only for the REF parity renders.
    pub photo: bool,
}

impl GalleryView {
    /// The gallery slot, while it holds a fresh 136x68 image.
    pub fn from_data(d: &LwData) -> Option<Self> {
        let info = d.images.0.info(Slot::Gallery)?;
        if Duration::from_secs(info.age_s) > FRESH {
            return None;
        }
        let (_, img) = d.images.0.get(Slot::Gallery)?;
        (img.w == GAL_W && img.h == GAL_H).then_some(Self { img, photo: true })
    }
}

pub struct GalleryScene {
    view: GalleryView,
    ent: Option<f64>,
    ph: f64,
}

impl GalleryScene {
    pub fn new(view: GalleryView) -> Self {
        Self {
            view,
            ent: None,
            ph: 0.0,
        }
    }
}

fn dist2(a: Rgb, b: Rgb) -> i32 {
    (0..3)
        .map(|k| (i32::from(a[k]) - i32::from(b[k])).pow(2))
        .sum()
}

impl Scene for GalleryScene {
    fn id(&self) -> &'static str {
        "gallery"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            photo: self.view.photo,
            ..SceneFlags::default()
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        let mut ent = *self.ent.get_or_insert(c.t);
        if c.t - ent >= CYCLE {
            ent += CYCLE * m::floor((c.t - ent) / CYCLE);
        }
        self.ent = Some(ent);
        let ph = c.t - ent;
        self.ph = ph;
        let ox = m::round(tri(ph / 32.0) * 8.0) as usize;
        let oy = m::round(tri(ph / 48.0) * 3.0) as usize;
        let img = &self.view.img;
        for y in 0..64 {
            for x in 0..128 {
                cv.px(x as f64, y as f64, img.at(x + ox, y + oy), 1.0);
            }
        }
        cv.block_resolve(ph / 0.9);
    }
    fn strip(&self, cv: &Canvas) -> Vec<Rgb> {
        cv.sample_rows(61, 63)
            .into_iter()
            .map(|q| {
                self.view
                    .img
                    .pal
                    .iter()
                    .copied()
                    .min_by_key(|p| dist2(q, *p))
                    .unwrap_or(q)
            })
            .collect()
    }
}
