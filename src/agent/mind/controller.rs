//! A learned correction to what a choice costs. It adds a bounded bias to the
//! planner's edge cost and never replaces it. See docs/zettels/1l-controller.md.

use crate::action::Action;
use crate::framing::Frame;
use crate::scratchpad::Context;
use crate::status::{EmbodiedState, Status};
use std::collections::HashMap;

/// Ticks of urgency that make up the outcome of a decision.
pub const OUTCOME_TICKS: usize = 20;

/// One tick of a dwarf's life: its decision, if any, and the total urgency it
/// ended the tick with.
pub type Step = (Option<(Key, Action)>, f32);

/// Extra cost for taking `action` in this situation. Negative means preferred.
pub trait Controller {
    fn bias(&self, status: &Status, frame: Frame, action: Action) -> f32;
}

/// Always 0: a dwarf with no learned layer.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoController;

impl Controller for NoController {
    fn bias(&self, _: &Status, _: Frame, _: Action) -> f32 {
        0.0
    }
}

/// The coarse situation a table entry covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    context: Context,
    /// How much can be afforded: under 10, under 20, under 50, or more.
    coins: u8,
}

impl Key {
    pub fn of(status: &Status, frame: Frame) -> Self {
        let coins = match status.get(EmbodiedState::LiquidCurrency) {
            c if c < 10.0 => 0,
            c if c < 20.0 => 1,
            c if c < 50.0 => 2,
            _ => 3,
        };
        Self {
            context: Context::of(status, frame),
            coins,
        }
    }
}

/// Count and mean outcome.
#[derive(Debug, Clone, Copy, Default)]
struct Mean {
    n: u32,
    value: f32,
}

impl Mean {
    fn add(&mut self, x: f32) {
        self.n += 1;
        self.value += (x - self.value) / self.n as f32;
    }
}

/// Mean outcome for each situation and action. An outcome is total urgency summed
/// over the following ticks, so lower is better.
#[derive(Debug, Clone, Default)]
pub struct TableController {
    by_action: HashMap<(Key, Action), Mean>,
    by_key: HashMap<Key, Mean>,
}

/// Estimates from fewer samples than this are ignored.
const MIN_SAMPLES: u32 = 10;

impl TableController {
    pub fn record(&mut self, key: Key, action: Action, outcome: f32) {
        self.by_action.entry((key, action)).or_default().add(outcome);
        self.by_key.entry(key).or_default().add(outcome);
    }

    /// Learn from one dwarf's life, in order. Decisions too close to the end to have a full outcome are skipped.
    pub fn learn(&mut self, steps: &[Step]) {
        for window in steps.windows(OUTCOME_TICKS) {
            if let Some((key, action)) = window[0].0 {
                let outcome: f32 = window.iter().map(|(_, urgency)| urgency).sum();
                self.record(key, action, outcome);
            }
        }
    }

    /// Situation and action pairs with enough samples to be used.
    pub fn usable(&self) -> usize {
        self.by_action.values().filter(|m| m.n >= MIN_SAMPLES).count()
    }
}

impl Controller for TableController {
    /// How much worse than usual this action has turned out here. 0 when there is
    /// too little data.
    fn bias(&self, status: &Status, frame: Frame, action: Action) -> f32 {
        let key = Key::of(status, frame);
        match (self.by_action.get(&(key, action)), self.by_key.get(&key)) {
            (Some(this), Some(usual)) if this.n >= MIN_SAMPLES => this.value - usual.value,
            _ => 0.0,
        }
    }
}

/// Mean difference in outcome against foraging from the very same state. Built by
/// forcing each action in copies of one world, so it compares like with like.
#[derive(Debug, Clone, Default)]
pub struct PairedController {
    by_action: HashMap<(Key, Action), Mean>,
}

/// The action every other is compared with: it is always possible.
pub const REFERENCE: Action = Action::Forage;

impl PairedController {
    /// `difference` is this action's outcome minus the reference's.
    pub fn record(&mut self, key: Key, action: Action, difference: f32) {
        self.by_action.entry((key, action)).or_default().add(difference);
    }

    pub fn usable(&self) -> usize {
        self.by_action.values().filter(|m| m.n >= MIN_SAMPLES).count()
    }
}

impl Controller for PairedController {
    fn bias(&self, status: &Status, frame: Frame, action: Action) -> f32 {
        match self.by_action.get(&(Key::of(status, frame), action)) {
            Some(m) if m.n >= MIN_SAMPLES => m.value,
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn here() -> (Status, Key) {
        let s = Status::new(1.0, 0.5, 0.5, 0.5, 0.5, 30.0).unwrap();
        (s, Key::of(&s, Frame::Unframed))
    }

    #[test]
    fn a_worse_than_usual_action_gets_a_positive_bias() {
        let (s, key) = here();
        let mut table = TableController::default();
        for _ in 0..MIN_SAMPLES {
            table.record(key, Action::Forage, 1.0);
            table.record(key, Action::Rest, 3.0);
        }
        assert_eq!(table.bias(&s, Frame::Unframed, Action::Forage), -1.0);
        assert_eq!(table.bias(&s, Frame::Unframed, Action::Rest), 1.0);
        assert_eq!(table.bias(&s, Frame::Unframed, Action::Trade), 0.0);
        assert_eq!(table.bias(&s, Frame::SocialNorm, Action::Rest), 0.0);
    }

    #[test]
    fn too_few_samples_give_no_bias() {
        let (s, key) = here();
        let mut table = TableController::default();
        for _ in 0..MIN_SAMPLES - 1 {
            table.record(key, Action::Rest, 3.0);
        }
        assert_eq!(table.bias(&s, Frame::Unframed, Action::Rest), 0.0);
        assert_eq!(table.usable(), 0);
    }

    #[test]
    fn a_paired_bias_is_the_mean_difference() {
        let (s, key) = here();
        let mut table = PairedController::default();
        for i in 0..MIN_SAMPLES {
            let difference = if i % 2 == 0 { -1.0 } else { 3.0 };
            table.record(key, Action::Rest, difference);
        }
        assert_eq!(table.bias(&s, Frame::Unframed, Action::Rest), 1.0);
        assert_eq!(table.bias(&s, Frame::Unframed, REFERENCE), 0.0);
    }

    #[test]
    fn only_decisions_with_a_full_outcome_are_learned() {
        let (_, key) = here();
        let mut table = TableController::default();
        let life = vec![(Some((key, Action::Rest)), 0.5); OUTCOME_TICKS + 2];
        table.learn(&life);
        assert_eq!(table.by_key[&key].n, 3);
        assert_eq!(table.by_key[&key].value, 0.5 * OUTCOME_TICKS as f32);
    }
}
