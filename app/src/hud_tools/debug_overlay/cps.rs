//! Attack-press rate for the developer overlay.

use std::{collections::VecDeque, time::Duration};

use semantic_input::{
    identity::{InputAuthorityGeneration, InputSequence},
    Action, ActionSnapshot,
};

const WINDOW: Duration = Duration::from_secs(1);
/// Keeps malformed or synthetic input bursts from growing the overlay's history without bound.
const MAX_SAMPLES: usize = 256;

#[derive(Default)]
pub(super) struct CpsCounter {
    last_frame: Option<(InputAuthorityGeneration, InputSequence)>,
    clicks: VecDeque<Duration>,
}

impl CpsCounter {
    /// Adds each attack press once per finalized input frame and returns the rolling one-second rate.
    pub(super) fn observe(&mut self, snapshot: Option<&ActionSnapshot>, now: Duration) -> usize {
        if let Some(snapshot) = snapshot {
            let identity = (snapshot.authority_generation, snapshot.frame_sequence);
            if self.last_frame != Some(identity) {
                let ordered_presses = snapshot.ordered.as_ref().map_or(0, |ordered| {
                    ordered.events().iter()
                        .filter(|event| event.action == Action::Attack && event.pressed)
                        .count()
                });
                let phase_press = usize::from(snapshot.phases[Action::Attack as usize].pressed);
                self.record(identity, ordered_presses.max(phase_press), now);
            }
        }
        self.expire(now);
        self.clicks.len()
    }

    fn record(
        &mut self,
        identity: (InputAuthorityGeneration, InputSequence),
        presses: usize,
        now: Duration,
    ) {
        if self.last_frame == Some(identity) {
            return;
        }
        self.last_frame = Some(identity);
        for _ in 0..presses.min(MAX_SAMPLES) {
            if self.clicks.len() == MAX_SAMPLES {
                self.clicks.pop_front();
            }
            self.clicks.push_back(now);
        }
    }

    pub(super) fn value(&self) -> usize {
        self.clicks.len()
    }

    fn expire(&mut self, now: Duration) {
        while self
            .clicks
            .front()
            .is_some_and(|time| now.saturating_sub(*time) > WINDOW)
        {
            self.clicks.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroU64;

    fn identity(sequence: u64) -> (InputAuthorityGeneration, InputSequence) {
        (
            InputAuthorityGeneration::new(NonZeroU64::new(1).unwrap()),
            InputSequence::new(sequence),
        )
    }

    #[test]
    fn duplicate_finalized_frame_is_not_counted_twice() {
        let mut cps = CpsCounter::default();
        let id = identity(1);
        cps.record(id, 2, Duration::ZERO);
        cps.record(id, 2, Duration::from_millis(10));
        assert_eq!(cps.clicks.len(), 2);
    }

    #[test]
    fn counts_multiple_attack_presses_in_one_ordered_frame() {
        let mut cps = CpsCounter::default();
        cps.record(identity(1), 3, Duration::ZERO);
        assert_eq!(cps.clicks.len(), 3);
    }

    #[test]
    fn expires_presses_outside_the_one_second_window() {
        let mut cps = CpsCounter::default();
        cps.record(identity(1), 2, Duration::ZERO);
        assert_eq!(cps.observe(None, Duration::from_millis(999)), 2);
        assert_eq!(cps.observe(None, Duration::from_millis(1001)), 0);
    }

    #[test]
    fn sample_history_is_bounded() {
        let mut cps = CpsCounter::default();
        cps.record(identity(1), usize::MAX, Duration::ZERO);
        assert_eq!(cps.clicks.len(), MAX_SAMPLES);
    }
}
