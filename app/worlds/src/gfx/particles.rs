//! Rain/snow particles as structure-of-arrays. Order matches REF's JS array (splice keeps order).

/// REF trims the oldest beyond 520 (`s.p.splice(0, len - 520)`).
pub const CAP: usize = 520;

#[derive(Default)]
pub struct Particles {
    pub x: Vec<f64>,
    pub y: Vec<f64>,
    pub v: Vec<f64>,
    pub ph: Vec<f64>,
}

impl Particles {
    pub fn len(&self) -> usize {
        self.x.len()
    }
    pub fn is_empty(&self) -> bool {
        self.x.is_empty()
    }
    pub fn push(&mut self, x: f64, y: f64, v: f64, ph: f64) {
        self.x.push(x);
        self.y.push(y);
        self.v.push(v);
        self.ph.push(ph);
    }
    /// JS `splice(i, 1)`: later entries shift down, order preserved.
    pub fn remove(&mut self, i: usize) {
        self.x.remove(i);
        self.y.remove(i);
        self.v.remove(i);
        self.ph.remove(i);
    }
    pub fn clear(&mut self) {
        self.x.clear();
        self.y.clear();
        self.v.clear();
        self.ph.clear();
    }
    /// JS `splice(0, n)`.
    pub fn drop_front(&mut self, n: usize) {
        self.x.drain(..n);
        self.y.drain(..n);
        self.v.drain(..n);
        self.ph.drain(..n);
    }
    pub fn trim(&mut self) {
        if self.len() > CAP {
            self.drop_front(self.len() - CAP);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remove_keeps_order_and_trim() {
        let mut p = Particles::default();
        for i in 0..CAP + 3 {
            p.push(i as f64, 0.0, 0.0, 0.0);
        }
        p.remove(1);
        assert_eq!(p.x[1], 2.0);
        p.trim();
        assert_eq!(p.len(), CAP);
        assert_eq!(p.x[0], 3.0);
    }
}
