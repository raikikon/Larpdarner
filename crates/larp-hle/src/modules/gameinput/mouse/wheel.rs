//! Wheel key pulses adapted from Darner's modules/mnk.rs (TrustNo1,
//! GPL-3.0-or-later), revision 33ff92cc441cd04c5657cda07d37f7d503b35647.
use std::collections::VecDeque;

pub(super) const UP: u8 = 0x0E;
pub(super) const DOWN: u8 = 0x0F;

#[derive(Default)]
pub(super) struct Wheel {
    rest: i32,
    queue: VecDeque<u8>,
    pressed: Option<(u8, u64)>,
    free_at: u64,
}

impl Wheel {
    pub(super) fn scroll(&mut self, delta: i32) {
        if delta != 0 && self.rest != 0 && (delta < 0) != (self.rest < 0) {
            self.rest = 0;
        }
        self.rest = self.rest.saturating_add(delta);
        let key = if self.rest > 0 { UP } else { DOWN };
        let n = (self.rest / 120).unsigned_abs() as usize;
        self.rest %= 120;
        self.queue.extend(std::iter::repeat_n(key, n.min(16 - self.queue.len())));
    }

    pub(super) fn poll(&mut self, ms: u64) -> Option<u8> {
        if let Some((key, until)) = self.pressed {
            if ms < until { return Some(key); }
            self.pressed = None;
            self.free_at = until + 40;
        }
        if ms >= self.free_at && let Some(key) = self.queue.pop_front() {
            self.pressed = Some((key, ms + 70));
            return Some(key);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fractional_notches_queue_distinct_presses() {
        let mut w = Wheel::default();
        w.scroll(60);
        assert_eq!(w.poll(0), None);
        w.scroll(180);
        assert_eq!(w.poll(0), Some(UP));
        assert_eq!(w.poll(69), Some(UP));
        assert_eq!(w.poll(70), None);
        assert_eq!(w.poll(109), None);
        assert_eq!(w.poll(110), Some(UP));
        assert_eq!(w.poll(180), None);
    }
    #[test]
    fn reverse_fraction_does_not_cancel_new_direction() {
        let mut w = Wheel::default();
        w.scroll(60);
        w.scroll(-120);
        assert_eq!(w.poll(0), Some(DOWN));
    }
}
