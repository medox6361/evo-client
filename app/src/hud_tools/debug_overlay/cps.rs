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
                    ordered
                        .events()
                        .iter()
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
            .is_some_and(|time| now.saturating_sub(*time) >= WINDOW)
        {
            self.clicks.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semantic_input::{ActionPhase, InputMode};
    use std::num::NonZeroU64;

    fn identity(generation: u64, sequence: u64) -> (InputAuthorityGeneration, InputSequence) {
        (
            InputAuthorityGeneration::new(NonZeroU64::new(generation).unwrap()),
            InputSequence::new(sequence),
        )
    }

    fn snapshot(generation: u64, sequence: u64, attack_pressed: bool) -> ActionSnapshot {
        let mut phases = [ActionPhase::default(); Action::COUNT];
        phases[Action::Attack as usize].pressed = attack_pressed;
        ActionSnapshot {
            ordered: None,
            admitted_desktop: Vec::new(),
            frame_sequence: InputSequence::new(sequence),
            authority_generation: InputAuthorityGeneration::new(
                NonZeroU64::new(generation).unwrap(),
            ),
            movement: [0.0; 2],
            raw_movement: [0.0; 2],
            analogue_movement: [0.0; 2],
            movement_buttons: Default::default(),
            look_delta: [0.0; 2],
            input_mode: InputMode::KeyboardMouse,
            phases,
            release_reasons: [None; Action::COUNT],
            authority_released: false,
        }
    }

    #[test]
    fn duplicate_finalized_frame_is_not_counted_twice() {
        let mut cps = CpsCounter::default();
        let frame = snapshot(1, 1, true);
        assert_eq!(cps.observe(Some(&frame), Duration::ZERO), 1);
        assert_eq!(cps.observe(Some(&frame), Duration::from_millis(10)), 1);
    }

    #[test]
    fn frames_without_an_attack_press_do_not_increment_the_counter() {
        let mut cps = CpsCounter::default();
        let frame = snapshot(1, 1, false);
        assert_eq!(cps.observe(Some(&frame), Duration::ZERO), 0);
    }

    #[test]
    fn a_new_authority_can_reuse_the_same_sequence() {
        let mut cps = CpsCounter::default();
        let first = snapshot(1, 1, true);
        let replacement = snapshot(2, 1, true);
        assert_eq!(cps.observe(Some(&first), Duration::ZERO), 1);
        assert_eq!(
            cps.observe(Some(&replacement), Duration::from_millis(10)),
            2
        );
    }

    #[test]
    fn supports_multiple_attack_press_edges_in_one_input_frame() {
        let mut cps = CpsCounter::default();
        cps.record(identity(1, 1), 3, Duration::ZERO);
        assert_eq!(cps.clicks.len(), 3);
    }

    #[test]
    fn expires_presses_outside_the_one_second_window() {
        let mut cps = CpsCounter::default();
        cps.record(identity(1, 1), 2, Duration::ZERO);
        assert_eq!(cps.observe(None, Duration::from_millis(999)), 2);
        assert_eq!(cps.observe(None, Duration::from_millis(1000)), 0);
    }

    #[test]
    fn sample_history_is_bounded() {
        let mut cps = CpsCounter::default();
        cps.record(identity(1, 1), usize::MAX, Duration::ZERO);
        assert_eq!(cps.clicks.len(), MAX_SAMPLES);
    }
}
