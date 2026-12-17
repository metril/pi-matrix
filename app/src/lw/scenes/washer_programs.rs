//! Washer cycle tables (REF `PROG` L2541, extended per design §13 A2).

/// One step: label and minutes.
pub type Step = (&'static str, f64);

const AUTOSOAK30: &[Step] = &[
    ("WASH", 3.0),
    ("SOAK", 12.0),
    ("WASH", 3.0),
    ("SOAK", 12.0),
    ("WASH", 15.0),
    ("RINSE", 15.0),
    ("SPIN", 10.0),
];
const AUTOSOAK15: &[Step] = &[
    ("WASH", 3.0),
    ("SOAK", 12.0),
    ("WASH", 15.0),
    ("RINSE", 15.0),
    ("SPIN", 10.0),
];
const HEAVY: &[Step] = &[("WASH", 15.0), ("RINSE", 15.0), ("SPIN", 10.0)];
const MEDIUM: &[Step] = &[("WASH", 11.0), ("RINSE", 14.0), ("SPIN", 10.0)];
const LIGHT: &[Step] = &[("WASH", 8.0), ("RINSE", 14.0), ("SPIN", 10.0)];

/// Table plus display name for a program string (case, spaces and punctuation ignored).
pub fn lookup(program: &str) -> Option<(&'static str, &'static [Step])> {
    let k: String = program
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    match k.as_str() {
        "autosoak30" => Some(("Autosoak 30", AUTOSOAK30)),
        "autosoak15" => Some(("Autosoak 15", AUTOSOAK15)),
        "cottonsheavy" => Some(("Cottons Heavy", HEAVY)),
        "cottonsmedium" | "cottonsmed" => Some(("Cottons Medium", MEDIUM)),
        "cottonslight" => Some(("Cottons Light", LIGHT)),
        _ => None,
    }
}

/// Owned segments scaled so they sum to `total_min`. Unknown program: one segment named after it.
pub fn segments(program: &str, total_min: f64) -> (String, Vec<(String, f64)>) {
    match lookup(program) {
        Some((name, steps)) => {
            let sum: f64 = steps.iter().map(|s| s.1).sum();
            let k = total_min / sum;
            (
                name.to_string(),
                steps.iter().map(|s| (s.0.to_string(), s.1 * k)).collect(),
            )
        }
        None => (
            program.to_string(),
            vec![(program.to_ascii_uppercase(), total_min)],
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totals() {
        let t = |p| lookup(p).unwrap().1.iter().map(|s| s.1).sum::<f64>();
        assert_eq!(t("Autosoak 30"), 70.0);
        assert_eq!(t("Autosoak 15"), 55.0);
        assert_eq!(t("Cottons Medium"), 35.0);
    }

    #[test]
    fn scaled_and_unknown() {
        let (_, s) = segments("Cottons Heavy", 80.0);
        assert_eq!(s.iter().map(|x| x.1).sum::<f64>(), 80.0);
        let (n, s) = segments("Quick Wash", 20.0);
        assert_eq!((n.as_str(), s.len(), s[0].1), ("Quick Wash", 1, 20.0));
        assert_eq!(s[0].0, "QUICK WASH");
    }
}
