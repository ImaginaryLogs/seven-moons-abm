//! The frame of one relationship and how signals change it. No beliefs here.
//! Template: docs/zettels/1h-framing.md.

use crate::status::Unit;
use strum_macros::EnumCount;

/// What one dwarf does towards another. Separate from `Action` until the planner
/// can aim an action at someone.
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumCount)]
pub enum Signal {
    RequestFavor,
    ShareSurplus,
    QuotePrice,
    Leave,
}

impl Signal {
    pub const ALL: [Signal; 4] = [
        Signal::RequestFavor,
        Signal::ShareSurplus,
        Signal::QuotePrice,
        Signal::Leave,
    ];
}

/// The basis of a relationship.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, EnumCount)]
pub enum Frame {
    /// No history yet.
    #[default]
    Unframed,
    SocialNorm,
    MonetaryNorm,
    DefensiveExit,
}

impl Frame {
    pub const ALL: [Frame; 4] = [
        Frame::Unframed,
        Frame::SocialNorm,
        Frame::MonetaryNorm,
        Frame::DefensiveExit,
    ];
}

/// Trust gained by one social signal. Placeholder: tune here.
const TRUST_GAIN: f32 = 0.2;
/// Share of trust kept when a social relationship turns monetary. Placeholder.
const TRUST_KEPT_ON_COLLAPSE: f32 = 0.5;

/// One directed edge: how A sees the relationship with B.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Relation {
    pub frame: Frame,
    pub trust: Unit,
}

impl Default for Relation {
    fn default() -> Self {
        Self {
            frame: Frame::Unframed,
            trust: trust(0.0),
        }
    }
}

fn trust(raw: f32) -> Unit {
    Unit::new(raw).expect("trust is computed from finite values")
}

impl Relation {
    /// The relation after a signal. Pure: same input, same output.
    ///
    /// The order effect is written into this table, so it is not evidence that
    /// order effects emerge.
    pub fn after(self, signal: Signal) -> Relation {
        use Frame::*;
        use Signal::*;

        let held = self.trust.get();
        let (frame, held) = match (self.frame, signal) {
            (Unframed | SocialNorm, RequestFavor | ShareSurplus) => (SocialNorm, held + TRUST_GAIN),
            (Unframed, QuotePrice) => (MonetaryNorm, held),
            (SocialNorm, QuotePrice) => (MonetaryNorm, held * TRUST_KEPT_ON_COLLAPSE),
            (MonetaryNorm, RequestFavor | ShareSurplus | QuotePrice) => (MonetaryNorm, held),
            (Unframed | SocialNorm | MonetaryNorm, Leave) => (DefensiveExit, held),
            (DefensiveExit, RequestFavor | ShareSurplus | QuotePrice | Leave) => {
                (DefensiveExit, held)
            }
        };
        Relation {
            frame,
            trust: trust(held),
        }
    }

    /// How much sharing with the other dwarf is worth, as a multiplier on the
    /// belonging and standing it gives. 1.0 for a stranger. Placeholders: tune here.
    pub fn bond(self) -> f32 {
        let trust = self.trust.get();
        match self.frame {
            Frame::Unframed => 1.0,
            Frame::SocialNorm => 1.0 + trust,
            Frame::MonetaryNorm => 0.5 + trust,
            Frame::DefensiveExit => 0.0,
        }
    }

    /// `after`, with a switch to measure what framing contributes. When off, the
    /// relation never changes.
    pub fn observe(self, signal: Signal, framing_enabled: bool) -> Relation {
        if framing_enabled {
            self.after(signal)
        } else {
            self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strum::EnumCount;

    fn run(signals: &[Signal]) -> Relation {
        signals.iter().fold(Relation::default(), |r, &s| r.after(s))
    }

    #[test]
    fn a_favour_then_a_price_differs_from_the_reverse() {
        let ab = run(&[Signal::RequestFavor, Signal::QuotePrice]);
        let ba = run(&[Signal::QuotePrice, Signal::RequestFavor]);
        assert_eq!(ab.frame, Frame::MonetaryNorm);
        assert_eq!(ba.frame, Frame::MonetaryNorm);
        assert!(ab.trust.get() > 0.0);
        assert_eq!(ba.trust.get(), 0.0);
    }

    #[test]
    fn every_frame_and_signal_pair_matches_the_table() {
        use Frame::{DefensiveExit as X, MonetaryNorm as M, SocialNorm as S, Unframed as U};
        // Rows follow Frame::ALL, columns Signal::ALL.
        let want = [[S, S, M, X], [S, S, M, X], [M, M, M, X], [X, X, X, X]];
        assert_eq!(Frame::ALL[0], U);
        for (frame, row) in Frame::ALL.into_iter().zip(want) {
            for (signal, next) in Signal::ALL.into_iter().zip(row) {
                let start = Relation {
                    frame,
                    trust: trust(0.4),
                };
                assert_eq!(start.after(signal).frame, next, "{frame:?} {signal:?}");
            }
        }
    }

    #[test]
    fn trust_stays_in_range_over_every_sequence_of_six_signals() {
        for mut code in 0..4_usize.pow(6) {
            let mut r = Relation::default();
            for _ in 0..6 {
                r = r.after(Signal::ALL[code % 4]);
                code /= 4;
                assert!((0.0..=1.0).contains(&r.trust.get()), "{r:?}");
            }
        }
        assert_eq!(run(&[Signal::ShareSurplus; 20]).trust.get(), 1.0);
    }

    #[test]
    fn framing_switched_off_leaves_the_relation_alone() {
        let r = Relation::default();
        for signal in Signal::ALL {
            assert_eq!(r.observe(signal, false), r);
            assert_eq!(r.observe(signal, true), r.after(signal));
        }
    }

    #[test]
    fn the_all_lists_cover_every_variant_in_order() {
        assert_eq!(Signal::ALL.len(), Signal::COUNT);
        assert_eq!(Frame::ALL.len(), Frame::COUNT);
        for (i, s) in Signal::ALL.into_iter().enumerate() {
            assert_eq!(s as usize, i);
        }
        for (i, f) in Frame::ALL.into_iter().enumerate() {
            assert_eq!(f as usize, i);
        }
    }
}
