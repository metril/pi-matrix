//! S2 almanac scene (REF L2298-2318).

/// Data the almanac draws. `reference()` is REF's literals.
#[derive(Clone, Debug, PartialEq)]
pub struct AlmanacView {
    /// Sun position along the arc, 0..1 (sunrise to sunset).
    pub u0: f64,
    /// Moon phase 0..1 (0 = new).
    pub moon_phase: f64,
    pub illum_pct: i32,
    /// Local minutes since midnight.
    pub rise: i32,
    pub set: i32,
    /// Day length in minutes.
    pub len: i32,
}

impl AlmanacView {
    pub fn reference() -> Self {
        Self {
            u0: 0.58,
            moon_phase: 0.29,
            illum_pct: 62,
            rise: 6 * 60 + 41,
            set: 17 * 60 + 43,
            len: 11 * 60 + 2,
        }
    }
}
