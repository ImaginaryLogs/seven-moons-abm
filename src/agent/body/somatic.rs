//! The body and its stress. Embodied: what a lack does to the body (damage).
//! Somatic: how stress shifts the way a dwarf decides, without saying what to do.

use crate::temperament::{Interrupt, Temperament};

/// Placeholder numbers: tune them here.
/// How fast stress climbs towards a higher target.
const RISE: f32 = 0.3;
/// How fast it falls: slower, so a dwarf stays shaken after the trouble ends.
const FALL: f32 = 0.05;
/// Total urgency that alone calls for full stress.
const FULL_URGENCY: f32 = 1.5;
/// Stress added per unit of unpleasant surprise.
const SURPRISE_GAIN: f32 = 2.0;
/// Share of the planning budget lost at full stress (V2 section 5).
const BUDGET_CUT: f32 = 0.7;
/// How much earlier survival interrupts at full stress.
const INTERRUPT_SHIFT: f32 = 0.2;
/// Below this satiety a dwarf is starving.
pub const STARVING: f32 = 0.1;
/// Health lost per tick of starving.
const STARVATION_DAMAGE: f32 = 0.1;
/// Health lost per tick with no shelter at all.
const EXPOSURE_DAMAGE: f32 = 0.03;

/// Health lost this tick to hunger and, when `exposure` is on, to the elements.
pub fn damage(satiety: f32, shelter: f32, exposure: bool) -> f32 {
    let hunger = if satiety < STARVING { STARVATION_DAMAGE } else { 0.0 };
    let cold = if exposure {
        EXPOSURE_DAMAGE * (1.0 - shelter.clamp(0.0, 1.0))
    } else {
        0.0
    };
    hunger + cold
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Somatic {
    stress: f32,
}

impl Somatic {
    /// In [0, 1].
    pub fn stress(self) -> f32 {
        self.stress
    }

    /// Move towards what this tick calls for. `unpleasant` is how much more urgent
    /// things turned out than expected, 0 if no worse.
    pub fn update(self, urgency: f32, unpleasant: f32) -> Somatic {
        let target = (urgency / FULL_URGENCY + SURPRISE_GAIN * unpleasant).clamp(0.0, 1.0);
        let rate = if target > self.stress { RISE } else { FALL };
        Somatic {
            stress: self.stress + rate * (target - self.stress),
        }
    }

    /// Expansions left out of `base`; never fewer than 2.
    pub fn budget(self, base: usize) -> usize {
        ((base as f32 * (1.0 - BUDGET_CUT * self.stress)) as usize).max(2)
    }

    /// `t` with the survival interrupt entering earlier.
    pub fn temperament(self, t: &Temperament) -> Temperament {
        let gate = t.interrupt();
        let enter = (gate.enter() - INTERRUPT_SHIFT * self.stress)
            .max(gate.release() + 0.05)
            .min(gate.enter());
        Interrupt::new(enter, gate.release())
            .and_then(|i| Temperament::new(*t.weights(), i, t.surplus_halfmark()))
            .unwrap_or(*t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(start: Somatic, urgency: f32, ticks: usize) -> Somatic {
        (0..ticks).fold(start, |s, _| s.update(urgency, 0.0))
    }

    #[test]
    fn stress_rises_faster_than_it_falls() {
        let calm = Somatic::default();
        let tense = after(calm, 10.0, 5);
        let recovering = after(tense, 0.0, 5);
        assert!(tense.stress() > 0.8, "{tense:?}");
        assert!(recovering.stress() > 0.5, "{recovering:?}");
        assert!(recovering.stress() < tense.stress());
    }

    #[test]
    fn stress_shrinks_the_budget_and_lowers_the_gate_within_bounds() {
        let t = Temperament::default();
        let calm = Somatic::default();
        let tense = after(calm, 10.0, 100);
        assert_eq!((calm.budget(12), tense.budget(12), tense.budget(1)), (12, 3, 2));
        assert_eq!(calm.temperament(&t), t);
        let gate = tense.temperament(&t).interrupt();
        assert!(gate.enter() < t.interrupt().enter() && gate.enter() > gate.release());
    }

    #[test]
    fn only_hunger_and_missing_shelter_do_damage() {
        assert_eq!(damage(1.0, 1.0, true), 0.0);
        assert_eq!(damage(0.0, 0.0, false), STARVATION_DAMAGE);
        assert_eq!(damage(1.0, 0.0, true), EXPOSURE_DAMAGE);
    }
}
