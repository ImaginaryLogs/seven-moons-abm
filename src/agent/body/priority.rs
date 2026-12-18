
pub use crate::temperament::{Interrupt, Temperament, Weights};
pub use crate::status::{Unit, EmbodiedState, Need, Status, StatusError};
pub use strum::EnumCount;
pub use strum_macros::EnumCount as EnumCountMacro;

const EPS: f32 = 0.01;
/// Urgency of one need: log of the level against a floor, 0 when met, 1 at or below `EPS`.
pub fn urgency(bodily_state: Unit) -> f32 {
    bodily_state.get().max(EPS).ln() / EPS.ln()
}

pub fn urgencies(status: &Status, t: &Temperament) -> [f32; Need::COUNT]{
    std::array::from_fn(|i| {
        let need = Need::ALL[i];
        let level = status.level(need, t).unwrap_or(Unit::new( 0.0).unwrap());
        urgency(level) * t.weights()[need]
    })
}

/// The parts of the body and home that survival is the worst of.
pub const SURVIVAL_STATES: [EmbodiedState; 3] = [
    EmbodiedState::Health,
    EmbodiedState::Satiety,
    EmbodiedState::ShelterSecurity,
];

/// How much the parts that are not the worst still count.
const LESSER_SHORTFALL: f32 = 0.25;

/// Every need's weighted urgency, plus a little for each survival shortfall behind
/// the worst one. Without that, a dwarf with no roof would see no point in eating.
pub fn total_urgency(status: &Status, t: &Temperament) -> f32 {
    let parts = SURVIVAL_STATES.map(|s| Unit::new(status.get(s)).map_or(1.0, urgency));
    let worst = parts.iter().copied().fold(0.0, f32::max);
    let lesser = parts.iter().sum::<f32>() - worst;
    urgencies(status, t).iter().sum::<f32>()
        + LESSER_SHORTFALL * t.weights()[Need::Survival] * lesser
}

pub fn interrupted_survival(status: &Status, t: &Temperament, was_active: bool) -> Result<bool, StatusError>{
    let curr = 1.0 - status.level(Need::Survival, &t)?.get();
    let has_entered = !was_active && t.interrupt().enter() <= curr;
    let has_release = was_active && t.interrupt().release() < curr;

    Ok(has_entered || has_release)
}

pub fn score(before: &Status, after: &Status, t: &Temperament) -> f32 {
    let before_urges = urgencies(before, t);
    let after_urge = urgencies(after, t);

    before_urges.iter()
        .zip(after_urge.iter())
        .map(|(i, f)| i - f)
        .sum()
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::status::PerNeed;

    const TIMESERIES_SIZE: usize = 5;
    static HEALTHY_TEMPERAMENT: Temperament = Temperament::DEFAULT;
    const CANON_INTERRUPT_TIMESERIES: [bool; TIMESERIES_SIZE] = [false,  true,   true,   false,  false];
    const CANON_SURVIVAL_BODILY_STATE: [f32; TIMESERIES_SIZE] = [ 0.5,    0.29,   0.55,   0.80,   0.55];


    #[test]
    pub fn survival_urgency_interrupt_test() {
        
        let create_vitality_status = |vitality| Status::from_fn(
            |need| match need {
                EmbodiedState::Health => vitality,
                EmbodiedState::LiquidCurrency => 0.0,
                _ => 1.0
        });
        
        let status_timeseries = CANON_SURVIVAL_BODILY_STATE.map(create_vitality_status);
        let unhealty_status = status_timeseries
            .get(1)
            .unwrap();

        let k = unhealty_status.level(Need::Survival, &HEALTHY_TEMPERAMENT).unwrap();
        assert!(k.get() < 1.0 - 0.71); // Deficit_survival = 1.0 - survival
        assert!(interrupted_survival(unhealty_status, &HEALTHY_TEMPERAMENT, false).unwrap());
    }   
    #[test]
    pub fn survival_timeseries_test(){

        let create_vitality_status = |vitality| Status::from_fn(|need| match need {
            EmbodiedState::Health => vitality,
            EmbodiedState::LiquidCurrency => 0.0,
            _ => 1.0
        });
        
        let status_timeseries = CANON_SURVIVAL_BODILY_STATE.map(create_vitality_status);
        let b = status_timeseries
            .get(1)
            .unwrap()
            .level(Need::Survival, &HEALTHY_TEMPERAMENT)
            .unwrap();

        assert_eq!(b.get(), 0.29);

        let mut was_interrupted = false;
        let interrupt_timeseries = status_timeseries
            .each_ref()
            .map(|s| {
                let k = interrupted_survival(s, &HEALTHY_TEMPERAMENT, was_interrupted);
                was_interrupted = k.unwrap();
                was_interrupted
            });

        assert_eq!(interrupt_timeseries, CANON_INTERRUPT_TIMESERIES);
    }

    // ---- helpers for the sweeps and tables below ----

    const HALFMARK: f32 = 50.0;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    /// Temperament with chosen weights; default interrupt, halfmark 50.
    fn temp(weights: [f32; Need::COUNT]) -> Temperament {
        Temperament::new(
            Weights::new(PerNeed::new(weights)).unwrap(),
            Interrupt::default(),
            HALFMARK,
        )
        .unwrap()
    }

    /// Status whose needs sit at the given levels, in `Need::ALL` order.
    /// Surplus must be below 1.0 (the currency for level 1.0 is infinite).
    fn status_at(levels: [f32; Need::COUNT]) -> Status {
        let [survival, belonging, standing, surplus] = levels;
        let currency = HALFMARK * surplus / (1.0 - surplus);
        Status::new(1.0, survival, 1.0, belonging, standing, currency).unwrap()
    }

    /// Survival-only status: vitality chosen, everything else full, no money.
    fn vitality_status(vitality: f32) -> Status {
        Status::new(1.0, vitality, 1.0, 1.0, 1.0, 0.0).unwrap()
    }

    /// The formula restated, so the tests do not depend on `urgency` to check itself.
    fn log_urgency(level: f32) -> f32 {
        level.max(EPS).ln() / EPS.ln()
    }

    // ---- urgency ----

    #[test]
    fn urgency_is_zero_when_met_and_one_at_or_below_the_floor() {
        assert_eq!(urgency(Unit::new(1.0).unwrap()), 0.0);
        assert_eq!(urgency(Unit::new(EPS).unwrap()), 1.0);
        assert_eq!(urgency(Unit::new(0.0).unwrap()), 1.0);
        assert_eq!(urgency(Unit::new(EPS / 2.0).unwrap()), 1.0);
    }

    #[test]
    fn urgency_follows_the_log_and_never_rises_with_level() {
        let mut previous = f32::INFINITY;
        for step in 0..=1000 {
            let level = step as f32 / 1000.0;
            let u = urgency(Unit::new(level).unwrap());
            assert!(close(u, log_urgency(level)), "level {level}: {u}");
            assert!((0.0..=1.0).contains(&u), "level {level}: {u}");
            assert!(u <= previous, "rose at level {level}");
            previous = u;
        }
    }

    #[test]
    fn equal_ratios_cost_the_same_above_the_floor() {
        // Halving the level costs ln 2 / |ln EPS| wherever it happens (Weber-Fechner).
        let at = |l: f32| urgency(Unit::new(l).unwrap());
        let halving = 2.0_f32.ln() / EPS.ln().abs();
        for from in [1.0, 0.8, 0.5, 0.2, 0.08, 0.04, 0.02] {
            assert!(close(at(from / 2.0) - at(from), halving), "from {from}");
        }
    }

    // ---- urgencies ----

    #[test]
    fn met_needs_cost_nothing_whatever_the_weights() {
        // 1e12 makes currency / (currency + 50) round to exactly 1.0 in f32.
        let full = Status::new(1.0, 1.0, 1.0, 1.0, 1.0, 1e12).unwrap();
        for w in [0.0, 0.3, 1.0, 100.0] {
            assert_eq!(urgencies(&full, &temp([w; Need::COUNT])), [0.0; Need::COUNT], "weight {w}");
        }
    }

    #[test]
    fn urgencies_come_back_in_need_order() {
        // All levels 0.5: every unweighted urgency is the same.
        let s = status_at([0.5; Need::COUNT]);
        let each = log_urgency(0.5);
        for need in Need::ALL {
            let mut w = [0.0; Need::COUNT];
            w[need as usize] = 1.0;
            let u = urgencies(&s, &temp(w));
            for other in Need::ALL {
                let expected = if other == need { each } else { 0.0 };
                assert!(close(u[other as usize], expected), "{need:?} slot {other:?}: {u:?}");
            }
        }
    }

    #[test]
    fn doubling_a_weight_doubles_only_that_urgency() {
        let s = status_at([0.3, 0.5, 0.9, 0.5]);
        let base = urgencies(&s, &temp([1.0; Need::COUNT]));
        for need in Need::ALL {
            let mut w = [1.0; Need::COUNT];
            w[need as usize] = 2.0;
            let doubled = urgencies(&s, &temp(w));
            for other in Need::ALL {
                let i = other as usize;
                let expected = if other == need { 2.0 * base[i] } else { base[i] };
                assert_eq!(doubled[i], expected, "{need:?} doubled, slot {other:?}");
            }
        }
    }

    #[test]
    fn urgencies_match_the_log_for_a_mixed_status() {
        let levels = [0.3, 0.5, 0.9, 0.5];
        let u = urgencies(&status_at(levels), &temp([1.0; Need::COUNT]));
        for (got, level) in u.iter().zip(levels) {
            assert!(close(*got, log_urgency(level)), "{u:?}");
        }
    }

    // ---- score ----

    #[test]
    fn score_is_zero_for_no_change_and_flips_sign_when_reversed() {
        let a = status_at([0.3, 0.5, 0.9, 0.5]);
        let b = status_at([0.6, 0.4, 0.9, 0.7]);
        let t = temp([1.0, 0.7, 0.5, 0.3]);
        assert_eq!(score(&a, &a, &t), 0.0);
        assert!(close(score(&a, &b, &t), -score(&b, &a, &t)));
    }

    #[test]
    fn raising_any_single_need_scores_positive_and_lowering_it_negative() {
        let t = temp([1.0; Need::COUNT]);
        for need in Need::ALL {
            for base in [0.2, 0.5, 0.8] {
                let before = [base; Need::COUNT];
                let mut after = before;
                after[need as usize] = base + 0.1;
                let up = score(&status_at(before), &status_at(after), &t);
                let down = score(&status_at(after), &status_at(before), &t);
                assert!(up > 0.0, "{need:?} {base}: {up}");
                assert!(down < 0.0, "{need:?} {base}: {down}");
            }
        }
    }

    #[test]
    fn helping_two_needs_beats_helping_one_with_equal_weights_and_levels() {
        let t = temp([1.0; Need::COUNT]);
        for base in [0.2, 0.5, 0.8] {
            let start = status_at([base; Need::COUNT]);
            let helped = |needs: &[Need]| {
                let mut levels = [base; Need::COUNT];
                for n in needs {
                    levels[*n as usize] = base + 0.1;
                }
                score(&start, &status_at(levels), &t)
            };
            for a in Need::ALL {
                for b in Need::ALL {
                    if a == b {
                        continue;
                    }
                    let both = helped(&[a, b]);
                    assert!(both > helped(&[a]), "{a:?}+{b:?} vs {a:?}, base {base}");
                    assert!(both > helped(&[b]), "{a:?}+{b:?} vs {b:?}, base {base}");
                }
            }
        }
    }

    #[test]
    fn the_preferred_action_flips_with_the_survival_weight() {
        // Forage: survival 0.3 -> 0.5. Share a meal: survival -> 0.4, belonging 0.5 -> 0.7.
        let before = status_at([0.3, 0.5, 0.9, 0.5]);
        let forage = status_at([0.5, 0.5, 0.9, 0.5]);
        let share = status_at([0.4, 0.7, 0.9, 0.5]);

        let equal = temp([1.0; Need::COUNT]);
        assert!(close(
            score(&before, &forage, &equal),
            log_urgency(0.3) - log_urgency(0.5)
        ));
        assert!(close(
            score(&before, &share, &equal),
            (log_urgency(0.3) - log_urgency(0.4)) + (log_urgency(0.5) - log_urgency(0.7))
        ));
        assert!(score(&before, &share, &equal) > score(&before, &forage, &equal));

        let survival_heavy = temp([3.0, 1.0, 1.0, 1.0]);
        assert!(score(&before, &forage, &survival_heavy) > score(&before, &share, &survival_heavy));
    }

    // ---- interrupted_survival ----

    #[test]
    fn canon_timeseries_gives_the_canon_interrupts() {
        let mut active = false;
        let got = CANON_SURVIVAL_BODILY_STATE.map(|v| {
            active = interrupted_survival(&vitality_status(v), &HEALTHY_TEMPERAMENT, active).unwrap();
            active
        });
        assert_eq!(got, CANON_INTERRUPT_TIMESERIES);
    }

    #[test]
    fn between_the_thresholds_the_previous_answer_is_kept() {
        // Default gate: enter at deficit 0.7, release at 0.4. Points within 1e-3
        // of a threshold are skipped; the exact edges are pinned in the next test.
        for step in 0..=100 {
            let deficit = step as f32 / 100.0;
            if (deficit - 0.7).abs() < 1e-3 || (deficit - 0.4).abs() < 1e-3 {
                continue;
            }
            let s = vitality_status(1.0 - deficit);
            let from_idle = interrupted_survival(&s, &HEALTHY_TEMPERAMENT, false).unwrap();
            let from_active = interrupted_survival(&s, &HEALTHY_TEMPERAMENT, true).unwrap();
            if deficit > 0.7 {
                assert!(from_idle && from_active, "deficit {deficit}");
            } else if deficit < 0.4 {
                assert!(!from_idle && !from_active, "deficit {deficit}");
            } else {
                assert!(!from_idle && from_active, "deficit {deficit}");
            }
        }
    }

    #[test]
    fn interrupt_edges_enter_is_inclusive_and_release_is_exclusive() {
        // 0.75 and 0.25 are exact in binary, so the edges are hit exactly.
        let t = Temperament::new(
            Weights::default(),
            Interrupt::new(0.75, 0.25).unwrap(),
            HALFMARK,
        )
        .unwrap();
        let at_enter = vitality_status(0.25); // deficit 0.75
        let at_release = vitality_status(0.75); // deficit 0.25
        assert!(interrupted_survival(&at_enter, &t, false).unwrap());
        assert!(!interrupted_survival(&at_release, &t, true).unwrap());
    }

    #[test]
    fn interrupt_watches_survival_only_and_counts_shelter_too() {
        let t = &HEALTHY_TEMPERAMENT;
        // Starved of belonging, standing and money, but survival is met.
        let lonely = Status::new(1.0, 1.0, 1.0, 0.0, 0.0, 0.0).unwrap();
        assert!(!interrupted_survival(&lonely, t, false).unwrap());
        // Survival is the lower of vitality and shelter, so shelter alone can trigger it.
        let exposed = Status::new(1.0, 1.0, 0.1, 1.0, 1.0, 0.0).unwrap();
        assert!(interrupted_survival(&exposed, t, false).unwrap());
    }

}
