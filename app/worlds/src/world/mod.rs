//! World layer: the registry of every backdrop. The 20 classic worlds live here, converted
//! styles in their own crates under `app/worlds/styles/`, the shared types in the kit.

pub use pi_matrix_worlds_kit::world::*;

pub mod alpine;
pub mod aurora;
pub mod coast;
pub mod common;
pub mod coral;
pub mod desert;
pub mod evfx;
pub mod farm;
pub mod flow;
pub mod forest;
pub mod harbor;
pub mod lakeside;
pub mod lamp;
pub mod marsh;
pub mod orbit;
pub mod rail;
pub mod reef;
pub mod skyline;
pub mod snowvillage;
pub mod terrace;
pub mod tide;
pub mod weave;

pub const CLASSIC_IDS: [&str; 20] = [
    "skyline",
    "lakeside",
    "coast",
    "forest",
    "desert",
    "snowvillage",
    "harbor",
    "farm",
    "orbit",
    "reef",
    "tide",
    "coral",
    "weave",
    "flow",
    "lamp",
    "alpine",
    "rail",
    "terrace",
    "marsh",
    "aurora",
];

const fn meta(id: &'static str, name: &'static str, how: &'static str) -> WorldMeta {
    WorldMeta {
        id,
        name,
        how,
        style: "classic",
    }
}

const CLASSIC_META: [WorldMeta; 20] = [
    meta("skyline", "Skyline", "Wind slants the rain and bends chimney smoke; windows glow when lights are on"),
    meta("lakeside", "Lakeside", "Rain rings the lake, wind ruffles the mirror, the cabin window glows"),
    meta("coast", "Coast", "Wind builds the waves; the lighthouse beam sweeps at night; gulls by day"),
    meta("forest", "Forest", "Chimney smoke leans with the wind; fireflies drift on warm, clear nights"),
    meta("desert", "Desert", "Heat shimmer by day, milky way by night; wind rolls the tumbleweed"),
    meta("snowvillage", "Snow village", "Snow piles up on the roofs; windows glow and chimney puffs lean downwind"),
    meta("harbor", "Harbor", "Rain dimples the water; the bridge light string reflects at night"),
    meta("farm", "Farm", "Wind turns the windmill and ripples the wheat; barn lights come on at dusk"),
    meta("orbit", "Orbit", "The terminator follows the time of day; storms flash, cities glow on the night side"),
    meta("reef", "Reef", "Sun rays follow the sun; rain rings the surface, wind bends the kelp, plankton glows at night"),
    meta("tide", "Plasma Tide", "Wind sets plasma speed and scale; clouds lift the bands; rain and snow fall through it"),
    meta("coral", "Reaction Script", "Weather picks the pattern (spots, labyrinth, worms, holes); wind leans the stripes"),
    meta("weave", "Truchet Weave", "Wind flips the tiles; weather sets tile style and size; three dots run the paths"),
    meta("flow", "Wind Field", "Particles ride a curl-noise wind; speed tracks wind, weather adds streaks or flakes"),
    meta("lamp", "Glow Lamp", "Metaballs rise and fall; wind speeds and splits them; lights add an ember bed"),
    meta("alpine", "Alpine Pass", "Alpenglow lights the peaks at dusk; wind sways the gondola, snow blows off the ridges"),
    meta("rail", "Prairie Line", "Wind ripples the wheat and sways the wires; anvil clouds build ahead of rain"),
    meta("terrace", "Rice Terraces", "Paddies mirror the sky; wind ripples them, rain makes rings, cloud fills the valley"),
    meta("marsh", "Boardwalk Marsh", "Reeds bend with the wind, rain rings the channel, the lantern reflects in the water"),
    meta("aurora", "Taiga Aurora", "Aurora shows below -6 degrees of sun; wind speeds the folds, overcast hides it"),
];

/// One converted style: its worlds and how to make one. Adding a style is one line here.
struct Style {
    meta: &'static [WorldMeta],
    make: fn(&str) -> Option<Box<dyn World>>,
}

const STYLES: [Style; 8] = [
    Style {
        meta: &pi_matrix_worlds_cycled::META,
        make: pi_matrix_worlds_cycled::make,
    },
    Style {
        meta: &pi_matrix_worlds_painted::META,
        make: pi_matrix_worlds_painted::make,
    },
    Style {
        meta: &pi_matrix_worlds_inside::META,
        make: pi_matrix_worlds_inside::make,
    },
    Style {
        meta: &pi_matrix_worlds_journeys::META,
        make: pi_matrix_worlds_journeys::make,
    },
    Style {
        meta: &pi_matrix_worlds_papercut::META,
        make: pi_matrix_worlds_papercut::make,
    },
    Style {
        meta: &pi_matrix_worlds_space::META,
        make: pi_matrix_worlds_space::make,
    },
    Style {
        meta: &pi_matrix_worlds_tiny::META,
        make: pi_matrix_worlds_tiny::make,
    },
    Style {
        meta: &pi_matrix_worlds_woodblock::META,
        make: pi_matrix_worlds_woodblock::make,
    },
];

const fn count() -> usize {
    let (mut n, mut i) = (CLASSIC_META.len(), 0);
    while i < STYLES.len() {
        n += STYLES[i].meta.len();
        i += 1;
    }
    n
}

const fn all_meta() -> [WorldMeta; count()] {
    let mut out = [CLASSIC_META[0]; count()];
    let mut n = 0;
    while n < CLASSIC_META.len() {
        out[n] = CLASSIC_META[n];
        n += 1;
    }
    let mut s = 0;
    while s < STYLES.len() {
        let mut i = 0;
        while i < STYLES[s].meta.len() {
            out[n] = STYLES[s].meta[i];
            n += 1;
            i += 1;
        }
        s += 1;
    }
    out
}

/// Every world: the classic ones first, then style by style.
pub const WORLD_META: [WorldMeta; count()] = all_meta();

const fn all_ids() -> [&'static str; count()] {
    let mut out = [""; count()];
    let mut i = 0;
    while i < out.len() {
        out[i] = WORLD_META[i].id;
        i += 1;
    }
    out
}

pub const WORLD_IDS: [&str; count()] = all_ids();

/// A fresh instance of world `id`.
pub fn make_world(id: &str) -> Option<Box<dyn World>> {
    Some(match id {
        "skyline" => Box::new(skyline::Skyline::new()),
        "lakeside" => Box::new(lakeside::Lakeside::new()),
        "coast" => Box::new(coast::Coast::new()),
        "forest" => Box::new(forest::Forest::new()),
        "desert" => Box::new(desert::Desert::new()),
        "snowvillage" => Box::new(snowvillage::Snowvillage::new()),
        "harbor" => Box::new(harbor::Harbor::new()),
        "farm" => Box::new(farm::Farm::new()),
        "orbit" => Box::new(orbit::Orbit::new()),
        "reef" => Box::new(reef::Reef::new()),
        "tide" => Box::new(tide::Tide::new()),
        "coral" => Box::new(coral::Coral::new()),
        "weave" => Box::new(weave::Weave::new()),
        "flow" => Box::new(flow::Flow::new()),
        "lamp" => Box::new(lamp::Lamp::new()),
        "alpine" => Box::new(alpine::Alpine::new()),
        "rail" => Box::new(rail::Rail::new()),
        "terrace" => Box::new(terrace::Terrace::new()),
        "marsh" => Box::new(marsh::Marsh::new()),
        "aurora" => Box::new(aurora::Aurora::new()),
        _ => return STYLES.iter().find_map(|s| (s.make)(id)),
    })
}

/// The registry as the kit's [`Factory`].
pub struct Registry;

impl Factory for Registry {
    fn make(id: &str) -> Option<Box<dyn World>> {
        make_world(id)
    }
    fn fallback() -> Box<dyn World> {
        Box::new(skyline::Skyline::new())
    }
}

/// One mounted world of this registry.
pub type WorldState = pi_matrix_worlds_kit::world::WorldState<Registry>;

/// Event ids of one world (empty for unknown ids and for worlds not ported yet).
pub fn world_events(id: &str) -> Vec<&'static str> {
    make_world(id).map_or_else(Vec::new, |w| w.events().iter().map(|d| d.id).collect())
}

/// Every event id of every world, in world order.
pub fn event_ids() -> Vec<&'static str> {
    WORLD_IDS.iter().flat_map(|w| world_events(w)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::canvas::Canvas;
    use crate::rng::Seq;

    fn frames(st: &mut WorldState, s: &WorldIn) -> Vec<u8> {
        let mut cv = Canvas::new();
        let (mut ev, mut amb) = (Seq::new(1), Seq::new(2));
        let ctx = WorldCtx::default();
        for i in 0..3 {
            world_frame(
                &mut cv,
                f64::from(i) * 0.05,
                0.05,
                st,
                &ctx,
                &wnorm(s),
                &mut ev,
                &mut amb,
            );
        }
        cv.fb.to_vec()
    }

    #[test]
    fn five_state_worlds_ignore_the_sky() {
        for id in CLASSIC_IDS {
            let base = WorldIn {
                wx: Some(Wx::Clear),
                wind: Some(24.0),
                future: Some(Wx::Rain),
                ..WorldIn::default()
            };
            let skied = WorldIn {
                sky: Some(Sky::Hail),
                ..base
            };
            let (mut a, mut b) = (WorldState::new(id), WorldState::new(id));
            assert!(!a.world.all_skies(), "{id}");
            assert!(frames(&mut a, &base) == frames(&mut b, &skied), "{id}");
            assert_eq!(a.floor_cap(), 1.0, "{id}");
        }
    }

    #[test]
    fn every_world_has_complete_metadata() {
        let mut seen = std::collections::HashSet::new();
        for (m, id) in WORLD_META.iter().zip(WORLD_IDS) {
            assert_eq!(m.id, id);
            assert!(seen.insert(id), "duplicate id {id}");
            assert!(
                !m.name.is_empty() && !m.how.is_empty() && !m.style.is_empty(),
                "{id}"
            );
            let w = make_world(id).unwrap_or_else(|| panic!("{id} does not build"));
            assert_eq!(w.id(), id);
            assert_eq!(w.all_skies(), m.style != "classic", "{id}");
        }
        assert!(make_world("nope").is_none());
    }

    /// One test per style, so that nextest runs them side by side.
    fn draws_every_sky(style: &str) {
        for m in WORLD_META.iter().filter(|m| m.style == style) {
            let mut st = WorldState::new(m.id);
            for tod in [Tod::Day, Tod::Dusk, Tod::Night] {
                for sky in Sky::ALL {
                    frames(
                        &mut st,
                        &WorldIn {
                            tod: Some(tod),
                            sky: Some(sky),
                            wx: Some(sky.wx()),
                            ..WorldIn::default()
                        },
                    );
                }
            }
        }
    }

    #[test]
    fn classic_draws_every_sky() {
        draws_every_sky("classic");
    }

    #[test]
    fn cycled_draws_every_sky() {
        draws_every_sky("cycled");
    }

    #[test]
    fn painted_draws_every_sky() {
        draws_every_sky("painted");
    }

    #[test]
    fn inside_draws_every_sky() {
        draws_every_sky("inside");
    }

    #[test]
    fn journeys_draws_every_sky() {
        draws_every_sky("journeys");
    }

    #[test]
    fn papercut_draws_every_sky() {
        draws_every_sky("papercut");
    }

    #[test]
    fn space_draws_every_sky() {
        draws_every_sky("space");
    }

    #[test]
    fn tiny_draws_every_sky() {
        draws_every_sky("tiny");
    }

    #[test]
    fn woodblock_draws_every_sky() {
        draws_every_sky("woodblock");
    }
}
