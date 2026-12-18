pub use crate::status::{EmbodiedState, Status, StatusError};
use crate::somatic::STARVING;
pub use strum::EnumCount;
pub use strum_macros::EnumCount as EnumCountMacro;

/// What a dwarf can do. A bare tag: what it does lives in `EFFECTS`.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumCountMacro)]
pub enum Action {
    Forage,
    Rest,
    BuildShelter,
    ShareSurplus,
    Trade,
}

impl Action {
    pub const ALL: [Action; Action::COUNT] = [
        Action::Forage,
        Action::Rest,
        Action::BuildShelter,
        Action::ShareSurplus,
        Action::Trade,
    ];
}

/// One value of type T for each action, indexed by `Action`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PerAction<T>([T; Action::COUNT]);

impl<T> PerAction<T> {
    pub const fn new(values: [T; Action::COUNT]) -> Self {
        Self(values)
    }

    pub fn from_fn(mut f: impl FnMut(Action) -> T) -> Self {
        PerAction(std::array::from_fn(|i| f(Action::ALL[i])))
    }
}

impl<T> std::ops::Index<Action> for PerAction<T> {
    type Output = T;
    fn index(&self, a: Action) -> &T {
        &self.0[a as usize]
    }
}

impl<T> std::ops::IndexMut<Action> for PerAction<T> {
    fn index_mut(&mut self, a: Action) -> &mut T {
        &mut self.0[a as usize]
    }
}

/// What one action changes (added to the current value, then clamped by
/// `Status::new`) and the currency balance needed to attempt it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Effect {
    pub health: f32,
    pub satiety: f32,
    pub shelter: f32,
    pub belonging: f32,
    pub standing: f32,
    pub currency: f32,
    pub min_currency: f32,
}

impl Effect {
    pub const NONE: Effect = Effect {
        health: 0.0,
        satiety: 0.0,
        shelter: 0.0,
        belonging: 0.0,
        standing: 0.0,
        currency: 0.0,
        min_currency: 0.0,
    };

    pub fn change(&self, state: EmbodiedState) -> f32 {
        match state {
            EmbodiedState::Health => self.health,
            EmbodiedState::Satiety => self.satiety,
            EmbodiedState::ShelterSecurity => self.shelter,
            EmbodiedState::KinshipBelonging => self.belonging,
            EmbodiedState::ReciprocityStanding => self.standing,
            EmbodiedState::LiquidCurrency => self.currency,
        }
    }
}

/// The effect of every action. Placeholder numbers: tune them here, not in `apply`.
pub const EFFECTS: PerAction<Effect> = PerAction::new([
    // Forage
    Effect { satiety: 0.25, ..Effect::NONE },
    // Rest
    Effect { health: 0.10, ..Effect::NONE },
    // BuildShelter
    Effect { satiety: -0.10, shelter: 0.30, currency: -10.0, min_currency: 10.0, ..Effect::NONE },
    // ShareSurplus
    Effect { belonging: 0.20, standing: 0.10, currency: -20.0, min_currency: 20.0, ..Effect::NONE },
    // Trade
    Effect { satiety: 0.15, standing: 0.10, currency: -10.0, min_currency: 10.0, ..Effect::NONE },
]);

/// What shapes an action's effect beyond the table: relationships, skills and,
/// when there is a market, what is on offer. `Means::default()` changes nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Means {
    /// Multiplier on what sharing gives: see `Relation::bond`.
    pub bond: f32,
    pub market: bool,
    /// Multiplier on the satiety foraging gives. Market only.
    pub forage: f32,
    /// Multiplier on the shelter a dwarf builds itself. Market only.
    pub build: f32,
    /// Someone else has a meal for sale.
    pub meal: bool,
    /// Someone else offers repair work.
    pub repair: bool,
    /// The patch is empty, so foraging finds nothing.
    pub barren: bool,
}

/// Satiety from a bought meal.
const MEAL_SATIETY: f32 = 0.30;

impl From<f32> for Means {
    fn from(bond: f32) -> Self {
        Means { bond, ..Means::default() }
    }
}

impl Default for Means {
    fn default() -> Self {
        Means {
            bond: 1.0,
            market: false,
            forage: 1.0,
            build: 1.0,
            meal: false,
            repair: false,
            barren: false,
        }
    }
}

impl Means {
    /// Whether `BuildShelter` would pay a builder rather than build alone.
    pub fn hires(&self, status: &Status) -> bool {
        self.market
            && self.repair
            && status.get(EmbodiedState::LiquidCurrency) >= EFFECTS[Action::BuildShelter].min_currency
    }

    fn effect(&self, status: &Status, action: Action) -> Result<Effect, ActionError> {
        let mut effect = EFFECTS[action];
        if action == Action::ShareSurplus {
            effect.belonging *= self.bond;
            effect.standing *= self.bond;
        }
        // Rest does not heal an empty stomach.
        if action == Action::Rest && status.get(EmbodiedState::Satiety) < STARVING {
            effect.health = 0.0;
        }
        if self.barren && action == Action::Forage {
            effect.satiety = 0.0;
        }
        // With no market, traded food comes from the patch too.
        if self.barren && !self.market && action == Action::Trade {
            effect.satiety = 0.0;
        }
        if !self.market {
            return Ok(effect);
        }
        match action {
            Action::Forage => effect.satiety *= self.forage,
            // Hired work: the builder does the labour.
            Action::BuildShelter if self.hires(status) => effect.satiety = 0.0,
            Action::BuildShelter => {
                effect.shelter *= self.build;
                effect.currency = 0.0;
                effect.min_currency = 0.0;
            }
            Action::Trade if !self.meal => return Err(ActionError::NoOffer),
            Action::Trade => effect.satiety = MEAL_SATIETY,
            Action::Rest | Action::ShareSurplus => {}
        }
        Ok(effect)
    }
}

#[derive(Debug, PartialEq)]
pub enum ActionError {
    /// Nothing on the noticeboard to buy.
    NoOffer,
    InsufficientCurrency { needed: f32, have: f32 },
    InvalidState(StatusError),
}

impl std::fmt::Display for ActionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InsufficientCurrency { needed, have } => {
                write!(f, "Action needs {} currency, but only {} is available.", needed, have)
            }
            Self::NoOffer => write!(f, "Nothing is on offer."),
            Self::InvalidState(e) => write!(f, "Action produced an invalid state: {}", e),
        }
    }
}

impl std::error::Error for ActionError {}

/// The state after an action, or why it is impossible. `status` is taken by value;
/// `Status` is `Copy`, so the caller keeps theirs.
pub fn apply(status: Status, action: Action) -> Result<Status, ActionError> {
    apply_with(status, action, 1.0)
}

/// `apply`, shaped by `means`.
pub fn apply_with(
    status: Status,
    action: Action,
    means: impl Into<Means>,
) -> Result<Status, ActionError> {
    let effect = means.into().effect(&status, action)?;
    let have = status.get(EmbodiedState::LiquidCurrency);
    if have < effect.min_currency {
        return Err(ActionError::InsufficientCurrency { needed: effect.min_currency, have });
    }
    let after = |state: EmbodiedState| status.get(state) + effect.change(state);
    Status::new(
        after(EmbodiedState::Health),
        after(EmbodiedState::Satiety),
        after(EmbodiedState::ShelterSecurity),
        after(EmbodiedState::KinshipBelonging),
        after(EmbodiedState::ReciprocityStanding),
        after(EmbodiedState::LiquidCurrency),
    )
    .map_err(ActionError::InvalidState)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::priority::score;
    use crate::temperament::Temperament;

    const STATES: [EmbodiedState; 6] = [
        EmbodiedState::Health,
        EmbodiedState::Satiety,
        EmbodiedState::ShelterSecurity,
        EmbodiedState::KinshipBelonging,
        EmbodiedState::ReciprocityStanding,
        EmbodiedState::LiquidCurrency,
    ];

    /// A spread of starting points: healthy, empty, mixed, rich, on the edge of broke.
    fn samples() -> Vec<Status> {
        vec![
            Status::new(1.0, 1.0, 1.0, 1.0, 1.0, 0.0).unwrap(),
            Status::new(1.0, 0.0, 0.0, 0.0, 0.0, 0.0).unwrap(),
            Status::new(1.0, 0.3, 0.9, 0.5, 0.1, 15.0).unwrap(),
            Status::new(1.0, 0.6, 0.6, 0.6, 0.6, 1e6).unwrap(),
            Status::new(1.0, 0.5, 0.5, 0.5, 0.5, 9.999).unwrap(),
        ]
    }

    fn with_currency(c: f32) -> Status {
        Status::new(1.0, 0.5, 0.5, 0.5, 0.5, c).unwrap()
    }

    // ---- basic ----

    #[test]
    fn foraging_raises_vitality_and_never_past_one() {
        let hurt = Status::new(1.0, 0.5, 1.0, 1.0, 1.0, 0.0).unwrap();
        let after = apply(hurt, Action::Forage).unwrap();
        assert!(after.get(EmbodiedState::Satiety) > 0.5);

        let nearly_full = Status::new(1.0, 0.95, 1.0, 1.0, 1.0, 0.0).unwrap();
        let full = apply(nearly_full, Action::Forage).unwrap();
        assert_eq!(full.get(EmbodiedState::Satiety), 1.0);
    }

    #[test]
    fn trading_with_too_little_currency_returns_an_error() {
        let needed = EFFECTS[Action::Trade].min_currency;
        let result = apply(with_currency(needed - 1.0), Action::Trade);
        assert_eq!(
            result,
            Err(ActionError::InsufficientCurrency { needed, have: needed - 1.0 })
        );
    }

    #[test]
    fn the_original_status_is_unchanged_after_apply() {
        for s in samples() {
            let copy = s;
            for a in Action::ALL {
                let _ = apply(s, a);
                assert_eq!(s, copy, "{a:?}");
            }
        }
    }

    // ---- sweeps ----

    #[test]
    fn every_action_on_every_sample_stays_in_range_or_fails_cleanly() {
        for s in samples() {
            for a in Action::ALL {
                match apply(s, a) {
                    Ok(after) => {
                        for e in STATES {
                            let v = after.get(e);
                            assert!(!v.is_nan(), "{a:?} {e:?}");
                            assert!(v >= 0.0, "{a:?} {e:?}: {v}");
                            if e != EmbodiedState::LiquidCurrency {
                                assert!(v <= 1.0, "{a:?} {e:?}: {v}");
                            }
                        }
                    }
                    Err(ActionError::InsufficientCurrency { .. }) => {}
                    Err(other) => panic!("{a:?} gave {other:?}"),
                }
            }
        }
    }

    #[test]
    fn the_currency_boundary_is_inclusive_for_every_action() {
        for a in Action::ALL {
            let min = EFFECTS[a].min_currency;
            for have in [min, min + 0.5, min + 1.0, min * 2.0, min + 1000.0] {
                assert!(apply(with_currency(have), a).is_ok(), "{a:?} with {have}");
            }
            for have in [min - 0.001, min - 0.5, min - 1.0, 0.0] {
                if have < 0.0 || have >= min {
                    continue;
                }
                assert!(
                    matches!(
                        apply(with_currency(have), a),
                        Err(ActionError::InsufficientCurrency { .. })
                    ),
                    "{a:?} with {have}"
                );
            }
        }
    }

    #[test]
    fn the_error_reports_what_was_needed_and_what_there_was() {
        for a in Action::ALL {
            let min = EFFECTS[a].min_currency;
            if min <= 0.0 {
                continue;
            }
            match apply(with_currency(0.0), a) {
                Err(ActionError::InsufficientCurrency { needed, have }) => {
                    assert_eq!((needed, have), (min, 0.0), "{a:?}");
                }
                other => panic!("{a:?}: {other:?}"),
            }
        }
    }

    #[test]
    fn spending_actions_are_covered_by_their_minimum() {
        // Otherwise currency would silently floor at 0 and the action would be free.
        for a in Action::ALL {
            let e = EFFECTS[a];
            assert!(e.min_currency >= -e.currency, "{a:?}: {e:?}");
            assert!(e.min_currency >= 0.0, "{a:?}");
        }
    }

    #[test]
    fn every_effect_is_finite_and_the_table_is_in_index_order() {
        for (i, a) in Action::ALL.into_iter().enumerate() {
            assert_eq!(a as usize, i, "{a:?}");
            let e = EFFECTS[a];
            for v in [e.health, e.satiety, e.shelter, e.belonging, e.standing, e.currency, e.min_currency] {
                assert!(v.is_finite(), "{a:?}: {e:?}");
            }
        }
    }

    #[test]
    fn per_action_from_fn_visits_every_action_once_in_order() {
        let mut seen = Vec::new();
        let table = PerAction::from_fn(|a| {
            seen.push(a);
            a as usize * 10
        });
        assert_eq!(seen, Action::ALL);
        for a in Action::ALL {
            assert_eq!(table[a], a as usize * 10);
        }
    }

    #[test]
    fn each_action_changes_exactly_what_its_effect_says() {
        // Mid-range start with plenty of money, so nothing clamps.
        let start = Status::new(0.5, 0.5, 0.5, 0.5, 0.5, 100.0).unwrap();
        for a in Action::ALL {
            let after = apply(start, a).unwrap();
            for e in STATES {
                let want = start.get(e) + EFFECTS[a].change(e);
                assert!((after.get(e) - want).abs() < 1e-6, "{a:?} {e:?}");
            }
        }
    }

    // ---- with priority ----

    #[test]
    fn foraging_and_resting_help_a_hurt_dwarf_by_score() {
        let t = Temperament::default();
        let hungry = Status::new(1.0, 0.3, 1.0, 1.0, 1.0, 0.0).unwrap();
        let hurt = Status::new(0.3, 1.0, 1.0, 1.0, 1.0, 0.0).unwrap();
        for (start, a) in [(hungry, Action::Forage), (hurt, Action::Rest)] {
            let after = apply(start, a).unwrap();
            assert!(score(&start, &after, &t) > 0.0, "{a:?}");
        }
    }

    #[test]
    fn resting_does_not_heal_a_starving_dwarf() {
        let starving = Status::new(0.3, 0.0, 1.0, 1.0, 1.0, 0.0).unwrap();
        let after = apply(starving, Action::Rest).unwrap();
        assert_eq!(after, starving);
    }
}
