//! Forest (REF L778-815) and `EVD.forest`.

use super::common::{
    pine, sky_fill, smoke, w_body, w_clouds, w_haze, w_precip, w_stars, w_tone, wk, Wk,
};
use super::evfx::{dir_of, env, ep, er, esp, sil};
use super::{hsh, Act, EvDef, EvQ, Fx, World, WorldOpts};
use crate::lw::gfx::canvas::{Canvas, H, W};
use crate::lw::gfx::color::{clamp, hex, mix, p, scl};
use crate::lw::m;
use crate::lw::rng::{r_i, r_r, Rand};

#[derive(Default)]
pub struct Forest {
    wk: Wk,
}

impl Forest {
    pub fn new() -> Self {
        Self::default()
    }
}

static EVD: [EvDef; 4] = [
    EvDef::new("deer", 1200.0, 25.0).night().ok(|q| q.dusk),
    EvDef::new("owl", 720.0, 3.0).night().nat().ok(|q| q.night),
    EvDef::new("squirrel", 480.0, 4.0).ok(|q| q.day),
    EvDef::new("leaf", 300.0, 10.0).ok(|q| q.wind > 5.0),
];

impl World for Forest {
    fn id(&self) -> &'static str {
        "forest"
    }

    fn draw(&mut self, cv: &mut Canvas, f: &mut Fx, o: &WorldOpts) {
        let k = wk(&mut self.wk, f, o);
        let t = k.t;
        let hy = 46.0;
        sky_fill(cv, &k, 0.0, hy, 8, None);
        w_stars(cv, &k, 0.0, 34.0, 40, 11, None);
        w_body(cv, &k, Some(hy));
        w_clouds(cv, &k, -2.0, None);
        let fh = mix(
            mix(hex("#4a6a8a"), hex("#1e2e56"), k.night_f),
            hex("#7a5a7a"),
            k.dusk_f * 0.4,
        );
        for xi in 0..W {
            let x = xi as f64;
            let h = m::round(5.0 + 3.0 * m::sin(x * 0.06 + 1.0) + 2.0 * m::sin(x * 0.17));
            cv.vl(x, 44.0 - h, (h + 6.0) as i32, fh, 1.0);
        }
        let sn = if k.sa > 0.25 {
            Some(hex("#e8f0ff"))
        } else {
            None
        };
        let back_c = mix(w_tone(&k, hex("#2a6a52")), k.sky[2], 0.18);
        let mid_c = w_tone(&k, hex("#1a5238"));
        let front_c = w_tone(&k, hex("#0e3a2a"));
        let mut x = 0.0;
        while x < W as f64 + 5.0 {
            pine(
                cv,
                x + m::floor(hsh(x) * 3.0),
                51.0,
                12 + m::floor(hsh(x * 2.0) * 6.0) as i32,
                back_c,
                None,
                m::sin(k.sw + x) * k.wf * 1.2,
                sn,
            );
            x += 5.0;
        }
        w_haze(cv, &k, 48, 7, None, Some(0.9));
        let mut x = 3.0;
        while x < W as f64 + 8.0 {
            pine(
                cv,
                x + m::floor(hsh(x + 4.0) * 3.0),
                56.0,
                19 + m::floor(hsh(x * 3.0) * 7.0) as i32,
                mid_c,
                None,
                m::sin(k.sw + x * 0.7) * (0.3 + k.wf * 1.8),
                sn,
            );
            x += 9.0;
        }
        cv.rect(0.0, 56.0, W as i32, 8, w_tone(&k, hex("#2a6232")), 1.0);
        for xi in 0..W {
            let x = xi as f64;
            for yi in 56..H {
                let y = yi as f64;
                if hsh(x * 3.0 + y * 11.0) > 0.82 {
                    cv.px(x, y, w_tone(&k, hex("#4a8a42")), 1.0);
                }
            }
        }
        if k.sa > 0.25 {
            for xi in 0..W {
                let x = xi as f64;
                for yi in 56..H {
                    let y = yi as f64;
                    if hsh(x + y * 5.0) < k.sa * 0.9 {
                        cv.px(x, y, hex("#dfe8f8"), 0.8);
                    }
                }
            }
        }
        // cabin
        let wall = w_tone(&k, hex("#7a4a2c"));
        let roof = w_tone(&k, hex("#3e2a3a"));
        for y in 53..59 {
            cv.hl(
                68.0,
                y as f64,
                12,
                if y % 2 == 1 { scl(wall, 0.82) } else { wall },
                1.0,
            );
        }
        for i in 0..6 {
            let fi = i as f64;
            cv.hl(73.0 - fi, 47.0 + fi, 2 * i + 3, roof, 1.0);
        }
        if let Some(sc) = sn {
            for i in 0..6 {
                let fi = i as f64;
                cv.px(73.0 - fi, 47.0 + fi, sc, 1.0);
                cv.px(75.0 + fi, 47.0 + fi, sc, 1.0);
            }
        }
        cv.rect(77.0, 44.0, 2, 5, hex("#4a3a42"), 1.0);
        cv.px(77.0, 44.0, hex("#6a5a62"), 1.0);
        let wc = if k.lights { p::GLOW } else { hex("#1e2e4a") };
        cv.rect(70.0, 54.0, 2, 2, wc, 1.0);
        cv.rect(76.0, 54.0, 2, 2, wc, 1.0);
        cv.rect(73.0, 55.0, 2, 4, hex("#2a1a14"), 1.0);
        if k.lights {
            cv.halo(71.0, 55.0, 4.0, hex("#ff9a30"), 0.35);
            cv.halo(77.0, 55.0, 4.0, hex("#ff9a30"), 0.35);
            for x in 66..82 {
                for y in 59..62 {
                    cv.addpx(
                        x as f64,
                        y as f64,
                        hex("#ffa040"),
                        0.12 * (1.0 - (y - 59) as f64 / 3.0),
                    );
                }
            }
        }
        smoke(
            cv,
            &k,
            &mut self.wk,
            78.0,
            43.0,
            mix(hex("#e0e4ee"), hex("#6a7090"), k.night_f),
        );
        // fireflies
        let fa = clamp(k.night_f * 1.5 + k.dusk_f * 0.8, 0.0, 1.0)
            * (if k.wx == super::Wx::Clear { 1.0 } else { 0.0 })
            * (1.0 - k.wf * 0.9);
        if fa > 0.05 {
            for i in 0..16 {
                let fi = i as f64;
                let fx = 10.0 + fi * 7.3 + 8.0 * m::sin(t * 0.35 + fi * 1.7);
                let fy = 42.0 + 12.0 * m::sin(t * 0.27 + fi * 2.3) + ((i % 3) * 3) as f64;
                let bl = m::pow(f64::max(0.0, m::sin(t * 1.7 + fi * 2.1)), 3.0) * fa;
                cv.px(fx, fy, hex("#e8ff70"), bl);
                cv.halo(m::round(fx), m::round(fy), 2.0, hex("#b0ff50"), 0.3 * bl);
            }
        }
        let sw = m::sin(k.sw) * k.wf * 2.6;
        pine(cv, 7.0, 63.0, 31, front_c, None, sw, sn);
        pine(cv, 23.0, 63.0, 25, front_c, None, sw * 0.9, sn);
        pine(cv, 113.0, 63.0, 33, front_c, None, sw, sn);
        pine(cv, 123.0, 63.0, 26, front_c, None, sw * 0.8, sn);
        w_precip(cv, &k, &mut self.wk, f.amb, 54.0, 62.0, false);
    }

    fn events(&self) -> &'static [EvDef] {
        &EVD
    }

    fn ev_start(&mut self, a: &mut Act, _q: &EvQ, ev: &mut dyn Rand) {
        match a.id {
            "deer" => {
                dir_of(a, ev);
                a.x = if a.dir > 0.0 {
                    r_i(ev, 0.0, 12.0)
                } else {
                    r_i(ev, 52.0, 64.0)
                };
            }
            "owl" => a.x = r_i(ev, 20.0, 28.0),
            "squirrel" => {
                dir_of(a, ev);
                a.x = if a.dir > 0.0 {
                    r_i(ev, 4.0, 30.0)
                } else {
                    r_i(ev, 50.0, 80.0)
                };
            }
            "leaf" => {
                a.x = r_r(ev, 66.0, 90.0);
                a.y = r_r(ev, 0.0, 6.0);
            }
            _ => {}
        }
    }

    fn ev_draw(&mut self, cv: &mut Canvas, a: &mut Act, q: &EvQ, _f: &mut Fx) {
        let pr = a.p;
        match a.id {
            "deer" => {
                let x = m::round(a.x + a.dir * 62.0 * pr);
                let al = env(pr, 0.05, 0.95);
                let fl = (m::floor(a.tt * 4.0) as i64) % 2 == 1;
                let col = sil(q);
                esp(
                    cv,
                    &[
                        "......#.#",
                        ".....###.",
                        ".######..",
                        ".######..",
                        if fl { ".#.#.#..." } else { "..#.#.#.." },
                    ],
                    &[('#', col)],
                    x - 4.0,
                    53.0,
                    a.dir < 0.0,
                    al,
                );
                ep(cv, x + 3.0 * a.dir, 53.0, hex("#7a5a40"), al);
            }
            "owl" => {
                let al = env(pr, 0.1, 0.9);
                let (x, y) = (a.x, 46.0);
                let closed = (a.tt > 0.6 && a.tt < 1.1) || (a.tt > 1.9 && a.tt < 2.4);
                er(cv, x, y, 5, 5, hex("#6a5a50"), al);
                ep(cv, x, y - 1.0, hex("#6a5a50"), al);
                ep(cv, x + 4.0, y - 1.0, hex("#6a5a50"), al);
                let eye = if closed {
                    hex("#3a2a28")
                } else {
                    hex("#ffe060")
                };
                er(cv, x + 1.0, y + 1.0, 1, 1, eye, al);
                er(cv, x + 3.0, y + 1.0, 1, 1, eye, al);
                ep(cv, x + 2.0, y + 2.0, hex("#c8a060"), al);
            }
            "squirrel" => {
                let x = m::round(a.x + a.dir * 48.0 * pr);
                let fl = ((m::floor(a.tt * 8.0) as i64) % 2) as f64;
                let d = a.dir;
                er(cv, x - 1.0, 58.0 - fl, 3, 2, hex("#a0602a"), 1.0);
                ep(cv, x + 2.0 * d, 57.0 - fl, hex("#a0602a"), 1.0);
                er(cv, x - 3.0 * d, 56.0 - fl, 2, 2, hex("#c8803a"), 1.0);
                ep(cv, x - 3.0 * d, 55.0 - fl, hex("#c8803a"), 1.0);
                ep(cv, x + 1.0, 60.0, hex("#6a3a1a"), 1.0);
            }
            "leaf" => {
                let y = -2.0 + pr * 58.0;
                let x = a.x + m::sin(a.tt * 1.3 + a.y) * 5.0 + a.tt * q.wf * 6.0;
                ep(cv, x, y, hex("#e0702a"), 1.0);
                ep(
                    cv,
                    x + ((m::floor(a.tt * 2.0) as i64) % 2) as f64,
                    y + 1.0,
                    hex("#c04a1a"),
                    1.0,
                );
            }
            _ => {}
        }
    }
}
