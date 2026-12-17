//! Panel timing and FM6126A register tuning, with optional on-device overrides.

use serde::{Deserialize, Deserializer};
use std::path::Path;

/// File under `$PI_MATRIX_DATA` that overrides the defaults.
pub const TUNING_FILE: &str = "panel-tuning.json";

/// A 16-bit register given as a number or a hex string ("0x0400").
fn reg<'de, D: Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum V {
        N(u16),
        S(String),
    }
    match V::deserialize(d)? {
        V::N(n) => Ok(n),
        V::S(s) => {
            let t = s.trim();
            let t = t
                .strip_prefix("0x")
                .or_else(|| t.strip_prefix("0X"))
                .unwrap_or(t);
            u16::from_str_radix(t, 16).map_err(serde::de::Error::custom)
        }
    }
}

#[derive(Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct PanelTuning {
    /// Bit planes (1..=11); the output curve fills all 11.
    pub pwm_bits: u8,
    /// Temporal dither bits (`--led-pwm-dither-bits`); unset keeps the library default.
    pub pwm_dither_bits: Option<u8>,
    pub lsb_ns: u32,
    pub slowdown: u8,
    pub slowdown_data: Option<u8>,
    pub slowdown_clock: Option<u8>,
    #[serde(deserialize_with = "reg")]
    pub reg12: u16,
    #[serde(deserialize_with = "reg")]
    pub reg13: u16,
    /// Seconds between panel config re-sends (0 = never).
    pub reinit_interval_s: u32,
}

impl Default for PanelTuning {
    fn default() -> Self {
        Self {
            pwm_bits: 11,
            pwm_dither_bits: None,
            lsb_ns: 130,
            slowdown: 5,
            slowdown_data: None,
            slowdown_clock: None,
            reg12: 0xFFFE,
            reg13: 0x0200,
            reinit_interval_s: 60,
        }
    }
}

impl PanelTuning {
    /// Flags for the hzeller matrix library (the output curve is set separately).
    pub fn flags(&self) -> Vec<String> {
        let mut f: Vec<String> = [
            "--led-gpio-mapping=regular",
            "--led-rows=64",
            "--led-cols=64",
            "--led-chain=2",
            "--led-panel-type=FM6126A",
            "--led-no-drop-privs",
        ]
        .map(String::from)
        .to_vec();
        f.push(format!("--led-slowdown-gpio={}", self.slowdown));
        f.push(format!("--led-pwm-bits={}", self.pwm_bits));
        f.push(format!("--led-pwm-lsb-nanoseconds={}", self.lsb_ns));
        if let Some(n) = self.pwm_dither_bits {
            f.push(format!("--led-pwm-dither-bits={n}"));
        }
        if let Some(n) = self.slowdown_data {
            f.push(format!("--led-slowdown-data={n}"));
        }
        if let Some(n) = self.slowdown_clock {
            f.push(format!("--led-slowdown-clock={n}"));
        }
        f
    }

    pub fn parse(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| e.to_string())
    }

    /// Defaults overlaid with `dir/panel-tuning.json`; absent or invalid gives defaults.
    pub fn load(dir: &Path) -> Self {
        let p = dir.join(TUNING_FILE);
        let Ok(s) = std::fs::read_to_string(&p) else {
            return Self::default();
        };
        Self::parse(&s).unwrap_or_else(|e| {
            eprintln!("pi-matrix: ignoring {}: {e}", p.display());
            Self::default()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_keep_current_behaviour() {
        let f = PanelTuning::default().flags();
        for want in [
            "--led-slowdown-gpio=5",
            "--led-pwm-lsb-nanoseconds=130",
            "--led-pwm-bits=11",
            "--led-panel-type=FM6126A",
            "--led-chain=2",
            "--led-no-drop-privs",
        ] {
            assert!(f.contains(&want.to_string()), "{want}");
        }
        assert!(!f.iter().any(|a| a.contains("dither")));
        assert!(!f.iter().any(|a| a.contains("slowdown-data")));
        assert!(!f.iter().any(|a| a.contains("slowdown-clock")));
    }

    #[test]
    fn overrides_apply() {
        let t = PanelTuning::parse(
            r#"{"lsb_ns":200,"pwm_bits":9,"slowdown_data":2,"slowdown_clock":3,"pwm_dither_bits":1,"reg13":"0x0400","reg12":65534,"reinit_interval_s":0}"#,
        )
        .unwrap();
        assert_eq!(
            (t.reg12, t.reg13, t.slowdown, t.reinit_interval_s),
            (0xFFFE, 0x0400, 5, 0)
        );
        let f = t.flags();
        for want in [
            "--led-pwm-lsb-nanoseconds=200",
            "--led-pwm-bits=9",
            "--led-pwm-dither-bits=1",
            "--led-slowdown-data=2",
            "--led-slowdown-clock=3",
        ] {
            assert!(f.contains(&want.to_string()), "{want}");
        }
    }

    #[test]
    fn partial_and_invalid() {
        assert_eq!(PanelTuning::parse("{}").unwrap(), PanelTuning::default());
        assert!(PanelTuning::parse("{\"reg13\":\"zz\"}").is_err());
        assert!(PanelTuning::parse("nope").is_err());
    }

    #[test]
    fn load_falls_back() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(PanelTuning::load(d.path()), PanelTuning::default());
        std::fs::write(d.path().join(TUNING_FILE), "{bad").unwrap();
        assert_eq!(PanelTuning::load(d.path()), PanelTuning::default());
        std::fs::write(d.path().join(TUNING_FILE), r#"{"lsb_ns":180}"#).unwrap();
        assert_eq!(PanelTuning::load(d.path()).lsb_ns, 180);
    }
}
