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
use crate::models::LwMotion;
use std::sync::Arc;
use std::time::Duration;

pub const NICE: u32 = 6;
/// An image older than this no longer earns a slot in the loop.
pub const FRESH: Duration = Duration::from_secs(12 * 3600);
/// Pan period reset (REF `st.ent`); the REF parity renders only.
const CYCLE: f64 = 24.0;

#[derive(Clone, Debug, PartialEq)]
pub struct GalleryView {
    pub img: Arc<Indexed>,
    /// Photo treatment (tone curve, no lint/floor/boost). Off only for the REF parity renders.
    pub photo: bool,
    /// Photo motion (ignored for the REF parity renders, which keep the REF drift).
    pub mo: Motion,
}

/// How a held photo moves, and whether it resolves in (only when it is a new photo).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    /// Drift (Ken Burns) rather than a still, centred window.
    pub drift: bool,
    pub speed: f64,
    /// Play the block resolve-in.
    pub resolve: bool,
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            drift: false,
            speed: 1.0,
            resolve: false,
        }
    }
}

impl GalleryView {
    /// The gallery slot, while it holds a fresh 136x68 image.
    pub fn from_data(d: &LwData) -> Option<Self> {
        let info = d.images.0.info(Slot::Gallery)?;
        if Duration::from_secs(info.age_s) > FRESH {
            return None;
        }
        let (_, img) = d.images.0.get(Slot::Gallery)?;
        let o = d.images.0.gallery_opts();
        let drift = match o.motion {
            LwMotion::Off => false,
            LwMotion::KenBurns => true,
            LwMotion::FollowMosaic => d.images.0.mosaic_kb(),
        };
        let mo = Motion {
            drift,
            speed: o.motion_speed,
            resolve: false,
        };
        (img.w == GAL_W && img.h == GAL_H).then_some(Self {
            img,
            photo: true,
            mo,
        })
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

impl GalleryScene {
    /// A held photo: still unless drifting (the drift phase follows the clock, so it never
    /// jumps), and the resolve-in only for a newly installed photo.
    fn draw_photo(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        let ent = *self.ent.get_or_insert(c.t);
        let ph = c.t - ent;
        self.ph = ph;
        let mo = self.view.mo;
        let (ox, oy) = if mo.drift {
            let p = c.t * mo.speed;
            (
                m::round(tri(p / 32.0) * 8.0) as usize,
                m::round(tri(p / 48.0) * 3.0) as usize,
            )
        } else {
            (4, 2)
        };
        let img = &self.view.img;
        for y in 0..64 {
            for x in 0..128 {
                cv.px(x as f64, y as f64, img.at(x + ox, y + oy), 1.0);
            }
        }
        if mo.resolve {
            cv.block_resolve(ph / 0.9);
        }
    }
}

impl Scene for GalleryScene {
    fn id(&self) -> &'static str {
        "gallery"
    }
    fn flags(&self) -> SceneFlags {
        SceneFlags {
            photo: self.view.photo,
            strip_rows: Some((61, 63)),
            ..SceneFlags::default()
        }
    }
    fn draw(&mut self, cv: &mut Canvas, c: &mut FrameCtx) {
        if self.view.photo {
            return self.draw_photo(cv, c);
        }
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
    // The live strip is sampled by the engine (rows 61-63 by default) and snapped to
    // `strip_palette`; this plain version is the parity reference.
    fn strip_palette(&self) -> Option<&[Rgb]> {
        Some(&self.view.img.pal)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lw::image::swatches;
    use crate::lw::rng::Seq;

    fn view(mo: Motion) -> GalleryView {
        let pal: Vec<Rgb> = (0..8).map(|i| [i * 30, 255 - i * 30, i * 10]).collect();
        let px = (0..GAL_W * GAL_H)
            .map(|i| ((i * 7 + i / GAL_W) % 8) as u8)
            .collect();
        let sw = swatches(&pal);
        GalleryView {
            img: Arc::new(Indexed {
                w: GAL_W,
                h: GAL_H,
                px,
                pal,
                sw,
                rgb: Vec::new(),
            }),
            photo: true,
            mo,
        }
    }

    fn frame(sc: &mut GalleryScene, t: f64) -> Vec<u8> {
        let (mut ev, mut amb) = (Seq::new(1), Seq::new(2));
        let mut cv = Canvas::new();
        let mut c = FrameCtx {
            t,
            dt: 0.03,
            synced: true,
            ev: &mut ev,
            amb: &mut amb,
        };
        sc.draw(&mut cv, &mut c);
        cv.fb.clone()
    }

    #[test]
    fn motion_off_is_still_for_a_held_photo() {
        let mut sc = GalleryScene::new(view(Motion::default()));
        let a = frame(&mut sc, 100.0);
        for dt in [0.5, 12.0, 24.0, 30.0, 61.0] {
            assert_eq!(frame(&mut sc, 100.0 + dt), a, "t+{dt}");
        }
    }

    #[test]
    fn ken_burns_drifts_smoothly_and_speed_scales_it() {
        let mo = |speed| Motion {
            drift: true,
            speed,
            resolve: false,
        };
        let mut sc = GalleryScene::new(view(mo(1.0)));
        let a = frame(&mut sc, 0.0);
        assert_ne!(frame(&mut sc, 16.0), a);
        // No 24 s reset: the frame at 24 s equals a fresh scene's frame at the same clock.
        let at24 = frame(&mut sc, 24.0);
        let mut fresh = GalleryScene::new(view(mo(1.0)));
        assert_eq!(frame(&mut fresh, 24.0), at24);
        // Double speed at t reaches where speed 1 is at 2t.
        let mut fast = GalleryScene::new(view(mo(2.0)));
        let mut slow = GalleryScene::new(view(mo(1.0)));
        assert_eq!(frame(&mut fast, 8.0), frame(&mut slow, 16.0));
    }

    #[test]
    fn resolve_plays_only_for_a_new_photo() {
        let mut held = GalleryScene::new(view(Motion::default()));
        let settled = frame(&mut held, 50.0);
        assert_eq!(frame(&mut held, 50.2), settled);
        let mut new = GalleryScene::new(view(Motion {
            resolve: true,
            ..Motion::default()
        }));
        let first = frame(&mut new, 50.0);
        assert_ne!(first, settled);
        assert_eq!(frame(&mut new, 55.0), settled);
        // Never again on a timer.
        assert_eq!(frame(&mut new, 80.0), settled);
    }
}
