pub use crate::temperament::{Temperament};
pub use strum::EnumCount;
pub use strum_macros::EnumCount as EnumCountMacro;



#[derive(Debug, PartialEq)]
pub enum UnitError {
    NaNError
}

impl std::error::Error for UnitError {}

impl std::fmt::Display for UnitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NaNError => write!(
                f,
                "Invalid NaN value for Unit as it must be between 0 to 1."
            ),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, PartialOrd)]
// Measured range of how much an agent likes a need
pub struct Unit{
    val: f32
}

impl Unit {
    pub fn new(raw: f32) -> Result<Self, UnitError> {
       if raw.is_nan() {
        Err(UnitError::NaNError)
       } else {
        Ok(Self {
            val: raw.clamp(0.0, 1.0)
        })
    }
    }

    pub fn get(self)-> f32 {
        self.val
    }
}

// Broad kinds of states 
#[derive(Debug, Clone, Copy, PartialEq, Eq, EnumCountMacro)]
pub enum Need {
    Survival,
    Belonging,
    Standing,
    Surplus
}


impl Need {
    pub const ALL: [Need; Need::COUNT] = [Need::Survival, Need::Belonging, Need::Standing, Need::Surplus];

}


// necessary generic wrapper to assign scores regardless of how the `Need` struct is changing
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PerNeed<T>([T; Need::COUNT]);

impl<T> PerNeed<T>{
    pub fn from_fn(mut f: impl FnMut(Need) -> T) -> Self {
       PerNeed( std::array::from_fn(|i| f(Need::ALL[i])))
    }

    pub const fn new(values: [T; Need::COUNT]) -> Self{
        Self(values)
    }
}
// impl for ergonomics, necessary for accessing by type directly by array `score[Need::Survival]`instead of map 
impl<T> std::ops::Index<Need> for PerNeed<T>{
    type Output = T;
    fn index(&self, c: Need) -> &T {
        &self.0[c as usize]
    }
}

impl<T> std::ops::IndexMut<Need> for PerNeed<T>{
    fn index_mut(&mut self, c: Need) -> &mut T {
        &mut self.0[c as usize]
    }
}



// I'll revisit the metaprogramming later once its like 10+ states,
// I'd like to learn the painful lesson now... but eh

// Specific types of states an agent may feel
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbodiedState {
    Health,
    /// Hunger: 1 is full, 0 is starving.
    Satiety,
    ShelterSecurity,
    KinshipBelonging,
    ReciprocityStanding,
    LiquidCurrency
}

impl std::fmt::Display for EmbodiedState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Health => write!(f, "[Health]"),
            Self::Satiety => write!(f, "[Satiety]"),
            Self::ShelterSecurity => write!(f, "[Shelter Security]"),
            Self::KinshipBelonging => write!(f, "[Kinship Belonging]"),
            Self::ReciprocityStanding  => write!(f, "[Reciprocity Standing]"),
            Self::LiquidCurrency => write!(f, "[Liquid Currency]"),
        }
    }
}



#[derive(Debug, PartialEq)]
pub enum StatusError {
    NaNError(EmbodiedState, f32),
    TemperamentError
}

impl std::error::Error for StatusError {}

impl std::fmt::Display for StatusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NaNError(emb, n) => write!(
                f,
                "Invalid NaN value for {}, got {}.",
                emb, n
            ),
            Self::TemperamentError => write!(
                f,
                "Given temperament for the agent is 0, will lead to division error."
            )
        }
    }
}


// Embodied numerical states that an agent has poession of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Status {
    health: Unit,
    satiety: Unit,
    shelter_security: Unit,
    kinship_belonging: Unit,
    reciprocity_standing: Unit,
    liquid_currency: f32
}



impl Default for Status {
    fn default() -> Self {
        Status {
            health: Unit::new(1.0).unwrap(),
            satiety: Unit::new(1.0).unwrap(),
            shelter_security: Unit::new(1.0).unwrap(),
            kinship_belonging: Unit::new(1.0).unwrap(),
            reciprocity_standing: Unit::new(1.0).unwrap(),
            liquid_currency: 0.0
        }
    }
}



impl Status {
    pub fn new(
        raw_health: f32,
        raw_satiety: f32,
        raw_security: f32,
        raw_belonging: f32,
        raw_standing: f32,
        raw_currency: f32
    ) -> Result<Self, StatusError> {

        let check = |state: EmbodiedState, val: f32| -> Result<f32, StatusError> {
            if val.is_nan() {
                Err(StatusError::NaNError(state, val))
            } else {
                Ok(val)
            }
        };

        let make_unit = |state: EmbodiedState, val: f32| -> Result<Unit, StatusError> {
            let v = check(state, val)?;
            Ok(Unit::new(v).unwrap())
        };

        Ok(Status {
            health: make_unit(EmbodiedState::Health, raw_health)?,
            satiety:                make_unit(EmbodiedState::Satiety, raw_satiety)?,
            shelter_security:       make_unit(EmbodiedState::ShelterSecurity, raw_security)?,
            kinship_belonging:      make_unit(EmbodiedState::KinshipBelonging, raw_belonging)?,
            reciprocity_standing:   make_unit(EmbodiedState::ReciprocityStanding, raw_standing)?,
            liquid_currency:        check(EmbodiedState::LiquidCurrency, raw_currency)?.max(0.0),
        })
    }

    pub fn level(&self, need: Need, temperament: &Temperament) -> Result<Unit, StatusError> {
        match need {
            Need::Survival => Ok(Unit {
                val: self.health.val.min(self.satiety.val).min(self.shelter_security.val),
            }),
            Need::Belonging => Ok(self.kinship_belonging),
            Need::Standing => Ok(self.reciprocity_standing),
            Need::Surplus => {
                if self.liquid_currency.is_nan() {
                    return Err(StatusError::NaNError(EmbodiedState::LiquidCurrency, self.liquid_currency))
                }

                if self.liquid_currency + temperament.surplus_halfmark() == 0.0{
                    return Err(StatusError::TemperamentError)
                }

                Ok(Unit{ val: self.liquid_currency / (self.liquid_currency + temperament.surplus_halfmark()) })
            }
            // surplus_halfmark is a variable determining when a creature feels halfway satisfied with a surplus need.
        }
    }

    /// Raw value of one embodied state: units in [0, 1], currency unbounded above.
    pub fn get(&self, state: EmbodiedState) -> f32 {
        match state {
            EmbodiedState::Health => self.health.get(),
            EmbodiedState::Satiety => self.satiety.get(),
            EmbodiedState::ShelterSecurity => self.shelter_security.get(),
            EmbodiedState::KinshipBelonging => self.kinship_belonging.get(),
            EmbodiedState::ReciprocityStanding => self.reciprocity_standing.get(),
            EmbodiedState::LiquidCurrency => self.liquid_currency,
        }
    }

    pub fn from_fn(mut f: impl FnMut(EmbodiedState) -> f32) -> Self {
        Status {
            health: Unit::new(f(EmbodiedState::Health)).unwrap(),
            satiety: Unit::new(f(EmbodiedState::Satiety)).unwrap(),
            shelter_security: Unit::new(f(EmbodiedState::ShelterSecurity)).unwrap(),
            kinship_belonging: Unit::new(f(EmbodiedState::KinshipBelonging)).unwrap(),
            reciprocity_standing: Unit::new(f(EmbodiedState::ReciprocityStanding)).unwrap(),
            liquid_currency: f(EmbodiedState::LiquidCurrency).max(0.0)
        }

    }
}



#[cfg(test)]
mod tests {
use super::*;

    #[test]
    fn unit_bounds() {
        assert_eq!(Unit::new(0.0).unwrap(), Unit::new(-1.0).unwrap());
        assert_eq!(Unit::new(1.0).unwrap(), Unit::new(2.0).unwrap());
        let inputted_nan = Unit::new(f32::NAN).unwrap_err();
        let error= UnitError::NaNError;
        assert_eq!(inputted_nan, error);
    }
    #[test]
    fn survival_test() {
        const FULFILLED_DESIRE: Unit = Unit { val: 1.0 };
        const UNFULFILLED_DESIRE: Unit = Unit { val: 0.0 };

        assert_eq!(FULFILLED_DESIRE.get(), 1.0);
        assert_ne!(UNFULFILLED_DESIRE.get(), 1.0);

        let full_body = Status::default();
        let good_temperament = Temperament::default();

        assert_eq!(full_body.level(Need::Survival, &good_temperament).unwrap(), FULFILLED_DESIRE);

        let no_vitality: Status = Status::new(1.0, 0.0, 1.0, 1.0, 1.0, 0.0).unwrap();
        let no_shelter = Status::from_fn(|emb| match emb {
            EmbodiedState::ShelterSecurity => 0.0,
            EmbodiedState::LiquidCurrency => 0.0,
            _ => 1.0
        });

        assert_eq!(
            no_vitality.level(Need::Survival, &good_temperament).unwrap(), 
            UNFULFILLED_DESIRE
        );
        assert_eq!(
            no_shelter.level(Need::Survival, &good_temperament).unwrap(), 
            UNFULFILLED_DESIRE
        );
        assert_eq!(
            no_vitality.level(Need::Survival, &good_temperament), 
            no_shelter.level(Need::Survival, &good_temperament)
        );

    }

    #[test]
    fn currency_test() {
        const CLOSE_SATISFIED: Unit = Unit { val: 0.5 };
        const UNFULFILLED: Unit = Unit { val: 0.0 };

        let no_money = Status::from_fn(|emb|  match emb {
            EmbodiedState::LiquidCurrency => 0.0,
            _ => 1.0
        });
        let many_money = Status::from_fn(|emb|  match emb {
            EmbodiedState::LiquidCurrency => 200.0,
            _ => 1.0
        });
        let negative_many_money = Status::from_fn(|emb|  match emb {
            EmbodiedState::LiquidCurrency => -200.0,
            _ => 1.0
        });

        let good_temperament = Temperament::default();

        assert_eq!(no_money.level(Need::Surplus, &good_temperament).unwrap(), UNFULFILLED);
        assert!(many_money.level(Need::Surplus, &good_temperament).unwrap() >= CLOSE_SATISFIED);
        assert_eq!(negative_many_money.level(Need::Surplus, &good_temperament).unwrap(), UNFULFILLED);
    }
}
