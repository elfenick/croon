//! Cuántas veces se recarga una vista que se ha cerrado por un fallo.

const LIMIT: usize = 3;
const WINDOW: f64 = 600.0;

#[derive(Debug, Default)]
pub struct Limiter(Vec<f64>);

impl Limiter {
    /// `clock` es un reloj monótono en segundos. False: ya se ha intentado bastante.
    pub fn allow(&mut self, clock: f64) -> bool {
        self.0.retain(|at| clock - at < WINDOW);
        let ok = self.0.len() < LIMIT;
        if ok {
            self.0.push(clock);
        }
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_reloads_in_ten_minutes() {
        let mut l = Limiter::default();
        assert!(l.allow(0.0) && l.allow(1.0) && l.allow(2.0));
        assert!(!l.allow(3.0) && !l.allow(599.0));
        assert!(l.allow(600.0));
        assert!(!l.allow(600.5));
    }
}
