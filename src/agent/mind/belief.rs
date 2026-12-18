//! First-order belief about another dwarf's type, updated by Bayes' rule.
//! Template: docs/zettels/1h-framing.md.

use crate::framing::{Frame, Signal};
use strum_macros::EnumCount;

#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumCount)]
pub enum Archetype {
    Cooperative,
    Opportunistic,
    ScarcityStressed,
}

impl Archetype {
    pub const ALL: [Archetype; 3] = [
        Archetype::Cooperative,
        Archetype::Opportunistic,
        Archetype::ScarcityStressed,
    ];
}

/// P(signal | archetype, frame), indexed `[frame][archetype][signal]`. Every entry
/// is above 0, so one signal never rules a type out. Placeholders: tune here.
const LIKELIHOOD: [[[f32; 4]; 3]; 4] = [
    // Unframed: RequestFavor, ShareSurplus, QuotePrice, Leave
    [
        [0.40, 0.40, 0.15, 0.05],
        [0.20, 0.15, 0.50, 0.15],
        [0.35, 0.10, 0.30, 0.25],
    ],
    // SocialNorm
    [
        [0.40, 0.45, 0.10, 0.05],
        [0.35, 0.10, 0.35, 0.20],
        [0.45, 0.10, 0.20, 0.25],
    ],
    // MonetaryNorm
    [
        [0.30, 0.25, 0.40, 0.05],
        [0.20, 0.05, 0.55, 0.20],
        [0.35, 0.05, 0.30, 0.30],
    ],
    // DefensiveExit: the same for every type, so nothing more is learned.
    [[0.25; 4]; 3],
];

pub fn likelihood(signal: Signal, who: Archetype, frame: Frame) -> f32 {
    LIKELIHOOD[frame as usize][who as usize][signal as usize]
}

/// A probability for each archetype. None is negative and they sum to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Belief([f32; 3]);

impl Default for Belief {
    fn default() -> Self {
        Belief([1.0 / 3.0; 3])
    }
}

impl std::ops::Index<Archetype> for Belief {
    type Output = f32;
    fn index(&self, who: Archetype) -> &f32 {
        &self.0[who as usize]
    }
}

impl Belief {
    /// Posterior after seeing `signal` while the relation was in `frame`, which is
    /// the frame from before the signal.
    pub fn update(self, signal: Signal, frame: Frame) -> Belief {
        let joint = Archetype::ALL.map(|who| self[who] * likelihood(signal, who, frame));
        let total: f32 = joint.iter().sum();
        Belief(joint.map(|p| p / total))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framing::Relation;

    fn close(a: Belief, b: Belief) -> bool {
        Archetype::ALL
            .into_iter()
            .all(|w| (a[w] - b[w]).abs() < 1e-5)
    }

    fn total(b: Belief) -> f32 {
        Archetype::ALL.into_iter().map(|w| b[w]).sum()
    }

    /// Feed signals to a relation and a belief together.
    fn run(signals: &[Signal]) -> Belief {
        let start = (Relation::default(), Belief::default());
        let (_, belief) = signals
            .iter()
            .fold(start, |(r, b), &s| (r.after(s), b.update(s, r.frame)));
        belief
    }

    #[test]
    fn every_likelihood_row_is_positive_and_sums_to_one() {
        for frame in Frame::ALL {
            for who in Archetype::ALL {
                let row = Signal::ALL.map(|s| likelihood(s, who, frame));
                assert!(row.iter().all(|&p| p > 0.0), "{frame:?} {who:?}");
                assert!(
                    (row.iter().sum::<f32>() - 1.0).abs() < 1e-6,
                    "{frame:?} {who:?}"
                );
            }
        }
    }

    #[test]
    fn a_belief_still_sums_to_one_after_many_updates() {
        for frame in Frame::ALL {
            for signal in Signal::ALL {
                let mut b = Belief::default();
                for _ in 0..50 {
                    b = b.update(signal, frame);
                    assert!((total(b) - 1.0).abs() < 1e-5, "{b:?}");
                    assert!(Archetype::ALL.into_iter().all(|w| b[w] >= 0.0), "{b:?}");
                }
            }
        }
    }

    #[test]
    fn within_one_frame_the_order_of_signals_does_not_matter() {
        for frame in Frame::ALL {
            for a in Signal::ALL {
                for b in Signal::ALL {
                    let ab = Belief::default().update(a, frame).update(b, frame);
                    let ba = Belief::default().update(b, frame).update(a, frame);
                    assert!(close(ab, ba), "{frame:?} {a:?} {b:?}");
                }
            }
        }
    }

    #[test]
    fn when_the_frame_follows_the_signals_order_matters() {
        let ab = run(&[Signal::RequestFavor, Signal::QuotePrice]);
        let ba = run(&[Signal::QuotePrice, Signal::RequestFavor]);
        assert!(!close(ab, ba), "{ab:?} {ba:?}");
    }
}
