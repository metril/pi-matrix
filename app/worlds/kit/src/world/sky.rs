//! The twelve weather scenes. Worlds that draw only the five `Wx` states ignore them.

use super::Wx;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sky {
    Clear,
    Partly,
    Windy,
    Cloudy,
    Fog,
    Rain,
    Downpour,
    Hail,
    Sleet,
    Snow,
    Lightning,
    Storm,
}

impl Sky {
    pub const ALL: [Sky; 12] = [
        Sky::Clear,
        Sky::Partly,
        Sky::Windy,
        Sky::Cloudy,
        Sky::Fog,
        Sky::Rain,
        Sky::Downpour,
        Sky::Hail,
        Sky::Sleet,
        Sky::Snow,
        Sky::Lightning,
        Sky::Storm,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Sky::Clear => "clear",
            Sky::Partly => "partly",
            Sky::Windy => "windy",
            Sky::Cloudy => "cloudy",
            Sky::Fog => "fog",
            Sky::Rain => "rain",
            Sky::Downpour => "downpour",
            Sky::Hail => "hail",
            Sky::Sleet => "sleet",
            Sky::Snow => "snow",
            Sky::Lightning => "lightning",
            Sky::Storm => "storm",
        }
    }

    pub fn parse(s: &str) -> Option<Sky> {
        Sky::ALL.into_iter().find(|k| k.name() == s)
    }

    /// The five-state weather closest to this scene.
    pub fn wx(self) -> Wx {
        match self {
            Sky::Clear | Sky::Partly | Sky::Windy => Wx::Clear,
            Sky::Cloudy | Sky::Fog => Wx::Cloudy,
            Sky::Rain | Sky::Downpour | Sky::Hail => Wx::Rain,
            Sky::Sleet | Sky::Snow => Wx::Snow,
            Sky::Lightning | Sky::Storm => Wx::Storm,
        }
    }

    /// The scene for a sender that only knows `Wx` (clear with wind from 20 mph is windy).
    pub fn from_wx(wx: Wx, wind: f64) -> Sky {
        match wx {
            Wx::Clear if wind >= 20.0 => Sky::Windy,
            Wx::Clear => Sky::Clear,
            Wx::Cloudy => Sky::Cloudy,
            Wx::Rain => Sky::Rain,
            Wx::Snow => Sky::Snow,
            Wx::Storm => Sky::Storm,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip_and_reduce_to_wx() {
        use Wx::*;
        let wx = [
            Clear, Clear, Clear, Cloudy, Cloudy, Rain, Rain, Rain, Snow, Snow, Storm, Storm,
        ];
        for (k, w) in Sky::ALL.into_iter().zip(wx) {
            assert_eq!(Sky::parse(k.name()), Some(k));
            assert_eq!(k.wx(), w, "{k:?}");
        }
        assert_eq!(Sky::parse("sunny"), None);
        assert_eq!(Sky::from_wx(Clear, 20.0), Sky::Windy);
        assert_eq!(Sky::from_wx(Clear, 19.9), Sky::Clear);
        assert_eq!(Sky::from_wx(Cloudy, 30.0), Sky::Cloudy);
    }
}
