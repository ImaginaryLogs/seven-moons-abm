//! A fixed number of proto-symbols: "in this kind of situation, these actions led
//! to this". Surprise mints them, repetition strengthens them, time removes them.
//! See docs/zettels/1j-jepa-scratchpad.md.

use crate::action::Action;
use crate::framing::Frame;
use crate::status::{EmbodiedState, Status};

/// Longest action chain a symbol holds.
pub const CHAIN_LEN: usize = 3;
/// Slots per dwarf.
pub const SLOTS: usize = 24;
/// Coins that count as a difference of 1.0 in surprise and outcome.
const CURRENCY_SCALE: f32 = 100.0;

const STATES: [EmbodiedState; 6] = [
    EmbodiedState::Health,
    EmbodiedState::Satiety,
    EmbodiedState::ShelterSecurity,
    EmbodiedState::KinshipBelonging,
    EmbodiedState::ReciprocityStanding,
    EmbodiedState::LiquidCurrency,
];

/// Placeholder numbers: tune them here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    /// Mint only when surprise is above this. Keep it above the decay noise.
    pub tau_novelty: f32,
    /// Weight is multiplied by `exp(-lambda_forget)` each tick.
    pub lambda_forget: f32,
    /// Symbols lighter than this are evicted.
    pub epsilon: f32,
    /// Symbols at least this heavy are offered to the planner.
    pub theta_crystal: f32,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            tau_novelty: 0.03,
            lambda_forget: 0.02,
            epsilon: 0.05,
            theta_crystal: 3.0,
        }
    }
}

/// The last few actions, oldest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chain {
    actions: [Action; CHAIN_LEN],
    len: usize,
}

impl Default for Chain {
    fn default() -> Self {
        Self {
            actions: [Action::Forage; CHAIN_LEN],
            len: 0,
        }
    }
}

impl Chain {
    pub fn actions(&self) -> &[Action] {
        &self.actions[..self.len]
    }

    /// Append an action, dropping the oldest when full.
    pub fn push(&mut self, action: Action) {
        if self.len == CHAIN_LEN {
            self.actions.rotate_left(1);
            self.len -= 1;
        }
        self.actions[self.len] = action;
        self.len += 1;
    }
}

/// A coarse description of a situation, so that similar ones match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Context {
    /// Health, satiety, shelter, belonging, standing: 0 low, 1 middle, 2 high.
    levels: [u8; 5],
    frame: Frame,
}

impl Context {
    pub fn of(status: &Status, frame: Frame) -> Self {
        let levels = std::array::from_fn(|i| match status.get(STATES[i]) {
            v if v < 0.3 => 0,
            v if v < 0.7 => 1,
            _ => 2,
        });
        Self { levels, frame }
    }
}

/// The change from `before` to `after`, in `STATES` order, currency scaled.
pub fn delta(before: &Status, after: &Status) -> [f32; 6] {
    std::array::from_fn(|i| {
        let d = after.get(STATES[i]) - before.get(STATES[i]);
        if STATES[i] == EmbodiedState::LiquidCurrency {
            d / CURRENCY_SCALE
        } else {
            d
        }
    })
}

/// How far what happened is from what was expected (Euclidean).
pub fn surprise(predicted: &Status, observed: &Status) -> f32 {
    delta(predicted, observed)
        .iter()
        .map(|d| d * d)
        .sum::<f32>()
        .sqrt()
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProtoSymbol {
    pub context: Context,
    pub chain: Chain,
    /// Average change seen over the last step of the chain.
    pub outcome: [f32; 6],
    pub weight: f32,
    pub seen: u32,
    pub last_used: u64,
}

/// `N` slots and no heap. `N = 0` holds nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scratchpad<const N: usize> {
    slots: [Option<ProtoSymbol>; N],
}

impl<const N: usize> Default for Scratchpad<N> {
    fn default() -> Self {
        Self { slots: [None; N] }
    }
}

impl<const N: usize> Scratchpad<N> {
    pub fn symbols(&self) -> impl Iterator<Item = &ProtoSymbol> {
        self.slots.iter().flatten()
    }

    /// Weaken every symbol by one tick and evict the faint ones.
    pub fn decay(&mut self, params: &Params) {
        let keep = (-params.lambda_forget).exp();
        for slot in &mut self.slots {
            if let Some(s) = slot {
                s.weight *= keep;
                if s.weight < params.epsilon {
                    *slot = None;
                }
            }
        }
    }

    /// Record one step. A known context and chain is strengthened whether or not it
    /// surprised; a new one is minted only if it did, replacing the lightest symbol
    /// when full.
    pub fn observe(
        &mut self,
        context: Context,
        chain: Chain,
        outcome: [f32; 6],
        surprise: f32,
        tick: u64,
        params: &Params,
    ) {
        let known = self
            .slots
            .iter_mut()
            .flatten()
            .find(|s| s.context == context && s.chain == chain);
        if let Some(s) = known {
            s.seen += 1;
            let share = 1.0 / s.seen as f32;
            for (mean, new) in s.outcome.iter_mut().zip(outcome) {
                *mean += (new - *mean) * share;
            }
            s.weight += 1.0;
            s.last_used = tick;
            return;
        }
        if surprise <= params.tau_novelty {
            return;
        }
        // Empty slots weigh less than any symbol.
        let slot = self.slots.iter_mut().min_by(|a, b| {
            let weight = |s: &Option<ProtoSymbol>| s.map_or(-1.0, |s| s.weight);
            weight(a).total_cmp(&weight(b))
        });
        if let Some(slot) = slot {
            *slot = Some(ProtoSymbol {
                context,
                chain,
                outcome,
                weight: 1.0,
                seen: 1,
                last_used: tick,
            });
        }
    }

    /// Chains worth offering to the planner as one step: heavy enough, and longer
    /// than one action.
    pub fn crystallised(&self, params: &Params) -> Vec<Chain> {
        self.symbols()
            .filter(|s| s.weight >= params.theta_crystal && s.chain.len > 1)
            .map(|s| s.chain)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain(actions: &[Action]) -> Chain {
        let mut c = Chain::default();
        actions.iter().for_each(|&a| c.push(a));
        c
    }

    fn here() -> Context {
        Context::of(&Status::default(), Frame::Unframed)
    }

    fn see<const N: usize>(pad: &mut Scratchpad<N>, actions: &[Action], surprise: f32) {
        pad.observe(here(), chain(actions), [0.0; 6], surprise, 0, &Params::default());
    }

    #[test]
    fn a_chain_keeps_only_the_newest_actions() {
        use Action::*;
        let c = chain(&[Forage, Rest, Trade, ShareSurplus]);
        assert_eq!(c.actions(), [Rest, Trade, ShareSurplus]);
    }

    #[test]
    fn only_surprise_mints_but_any_repeat_strengthens() {
        let mut pad = Scratchpad::<4>::default();
        see(&mut pad, &[Action::Rest], 0.01);
        assert_eq!(pad.symbols().count(), 0);
        see(&mut pad, &[Action::Rest], 0.2);
        see(&mut pad, &[Action::Rest], 0.0);
        let s = pad.symbols().next().unwrap();
        assert_eq!((pad.symbols().count(), s.seen, s.weight), (1, 2, 2.0));
    }

    #[test]
    fn an_unused_symbol_fades_and_is_evicted() {
        let mut pad = Scratchpad::<4>::default();
        see(&mut pad, &[Action::Rest], 0.2);
        let params = Params::default();
        // ln(0.05) / -0.02 is just under 150 ticks.
        for _ in 0..149 {
            pad.decay(&params);
        }
        assert_eq!(pad.symbols().count(), 1);
        pad.decay(&params);
        assert_eq!(pad.symbols().count(), 0);
    }

    #[test]
    fn a_full_pad_replaces_its_lightest_symbol() {
        let mut pad = Scratchpad::<2>::default();
        see(&mut pad, &[Action::Rest], 0.2);
        see(&mut pad, &[Action::Rest], 0.2);
        see(&mut pad, &[Action::Trade], 0.2);
        see(&mut pad, &[Action::Forage], 0.2);
        let kept: Vec<_> = pad.symbols().map(|s| s.chain.actions()[0]).collect();
        assert_eq!(kept, [Action::Rest, Action::Forage]);
    }

    #[test]
    fn a_pad_with_no_slots_holds_nothing() {
        let mut pad = Scratchpad::<0>::default();
        see(&mut pad, &[Action::Rest], 1.0);
        assert_eq!(pad.symbols().count(), 0);
    }

    #[test]
    fn only_heavy_chains_of_two_or_more_crystallise() {
        let mut pad = Scratchpad::<4>::default();
        for _ in 0..3 {
            see(&mut pad, &[Action::Rest], 0.2);
            see(&mut pad, &[Action::Rest, Action::Trade], 0.2);
        }
        see(&mut pad, &[Action::Forage, Action::Trade], 0.2);
        let got = pad.crystallised(&Params::default());
        assert_eq!(got, [chain(&[Action::Rest, Action::Trade])]);
    }
}
