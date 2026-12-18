pub use crate::status::{Need, PerNeed};
pub use std::{ops::{Index, IndexMut}};


// different errors when assigning values with an agent
#[derive(Debug, Clone, PartialEq)]
pub enum TemperamentError {
    InvalidWeight { need: Need, value: f32},
    InvalidInterrupt { enter: f32, release: f32},
    InvalidSurplusHalfmark(f32)
}

impl std::fmt::Display for TemperamentError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidWeight { need, value } => {
                write!(f, 
                    "Weight for the Need {:?} must be finite and >= 0.0, got {}.", need, value) // There is no negative care, at least scoped out for now.
            }
            Self::InvalidInterrupt { enter, release } => {
                write!(f, "Interrupt threshold for a need must satisfy 0.0 <= release({}) < entry({}) <= 1.0", release, enter)
            }
            Self::InvalidSurplusHalfmark(h) => {
                write!(f,
                "Surplus halfmark must be finite and > 0.0, got {}", h)
            }
    
        }
    }
}

impl std::error::Error for TemperamentError {}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weights(PerNeed<f32>);

impl Weights {
    pub fn new(weights: PerNeed<f32>) -> Result<Self, TemperamentError> {
        for need in Need::ALL {
            let w = weights[need];
            if !w.is_finite() || w < 0.0 {
                return Err(TemperamentError::InvalidWeight { need, value: w})
            }
        }
        Ok(Self(weights))
    }

    pub const DEFAULT: Self = Weights(PerNeed::new(
        [1.0, 0.7, 0.5, 0.3]
    ));

    // Apply func f for each Need.
    pub fn from_fn(f: impl FnMut(Need) -> f32) -> Result<Self, TemperamentError> {
        Self::new(PerNeed::from_fn(f))
    }
}

impl Index<Need> for Weights {
    type Output = f32;
    fn index(&self, need: Need) -> &f32 {
        &self.0[need]
    }
}

impl IndexMut<Need> for Weights {
    fn index_mut(&mut self, need: Need) -> &mut f32 {
        &mut self.0[need]
    }
}

impl Default for Weights {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// @brief When the survival interrupt starts and stops, as deficits (1 - level).
/// Think of it as an abstracted version of a nervous system telling the agent that this specific need is necessary
/// 
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Interrupt {
    enter: f32, // threshold for entering the interrupt to meet a need urgently
    release: f32, // threshold for releasing the interrupt to go back to normal
}

impl Interrupt{
    pub fn new(enter: f32, release: f32) -> Result<Self, TemperamentError> {
        let valid_range = (0.0..=1.0).contains(&enter) && (0.0..=1.0).contains(&release);
        // remember its for Decifit = (1 - Need::Level) (0.0..=1.0), 
        // Deficit = 0.0 <= release < enter < 1.0.
        // 0.0 = Fulfilled 
        // 1.0 = Urgent, Need now
        if !valid_range || enter <= release {
            return Err(TemperamentError::InvalidInterrupt { enter, release })
        }
        Ok(Self { enter, release})
    }

    pub const DEFAULT: Self = Self {
        enter: 0.7,
        release: 0.4
    };

    pub fn enter(&self) -> f32 {
        self.enter
    }

    pub fn release(&self) -> f32 {
        self.release
    }
}

impl Default for Interrupt {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Temperament{
    weights: Weights,
    interrupt: Interrupt,
    surplus_halfmark: f32
}

impl Temperament {
    pub fn new(
        weights: Weights,
        interrupt: Interrupt,
        surplus_halfmark: f32
    ) -> Result<Self, TemperamentError> {
        if !surplus_halfmark.is_finite() || surplus_halfmark <= 0.0 {
            return Err(TemperamentError::InvalidSurplusHalfmark(surplus_halfmark));
        }
        Ok(Self {weights, interrupt, surplus_halfmark})
    }

    pub const DEFAULT: Self = Self {
        weights: Weights::DEFAULT,
        interrupt: Interrupt::DEFAULT,
        surplus_halfmark: 50.0, // An innocent baby do not need no coins, they don't know! So weight ought to be zero, but once an adult, default is 50.
    };

    pub fn weights(&self) -> &Weights {
        &self.weights
    }

    pub fn interrupt(&self) -> Interrupt {
        self.interrupt
    }

    pub fn surplus_halfmark(&self) -> f32 {
        self.surplus_halfmark
    }
}

impl Default for Temperament {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Values that must be rejected as a weight. NaN is checked with `matches!`
    /// because NaN != NaN, so `assert_eq!` on the error would always fail.
    const BAD_WEIGHTS: [f32; 6] = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -f32::MIN_POSITIVE,
        -0.1,
        -100.0,
    ];

    /// Values that must be accepted as a weight.
    const GOOD_WEIGHTS: [f32; 6] = [0.0, f32::MIN_POSITIVE, 0.5, 1.0, 100.0, f32::MAX];

    #[test]
    fn weights_reject_each_bad_value_for_each_need() {
        for need in Need::ALL {
            for bad in BAD_WEIGHTS {
                let result = Weights::from_fn(|n| if n == need { bad } else { 1.0 });
                match result {
                    Err(TemperamentError::InvalidWeight { need: got_need, value }) => {
                        assert_eq!(got_need, need, "wrong need reported for {bad}");
                        assert!(
                            value.to_bits() == bad.to_bits(),
                            "reported {value} instead of {bad}"
                        );
                    }
                    other => panic!("{need:?} = {bad} should be rejected, got {other:?}"),
                }
            }
        }
    }

    #[test]
    fn weights_accept_each_good_value_for_each_need() {
        for need in Need::ALL {
            for good in GOOD_WEIGHTS {
                let weights = Weights::from_fn(|n| if n == need { good } else { 1.0 })
                    .unwrap_or_else(|e| panic!("{need:?} = {good} should be accepted: {e}"));
                assert_eq!(weights[need], good);
            }
        }
    }

    #[test]
    fn weights_keep_every_entry_in_its_own_slot() {
        let weights = Weights::from_fn(|n| n as usize as f32 + 1.0).unwrap();
        for need in Need::ALL {
            assert_eq!(weights[need], need as usize as f32 + 1.0, "{need:?}");
        }
    }

    #[test]
    fn weights_report_the_first_bad_need_in_order() {
        let result = Weights::from_fn(|_| -1.0);
        assert!(matches!(
            result,
            Err(TemperamentError::InvalidWeight { need, .. }) if need == Need::ALL[0]
        ));
    }

    #[test]
    fn default_weights_are_valid() {
        let d = Weights::default();
        assert!(Weights::new(PerNeed::from_fn(|n| d[n])).is_ok());
    }

    /// (enter, release). Contract: 0 <= release < enter <= 1, all finite.
    /// release = 0.0 is left out on purpose: the code currently rejects it while the
    /// comment allows it. Decide, then add the row either way.
    const VALID_GATES: [(f32, f32); 7] = [
        (0.75, 0.25),
        (1.0, 0.5),
        (1.0, 0.01),
        (0.5, 0.1),
        (0.02, 0.01),
        (0.999, 0.998),
        (0.7, 0.4), // the 1b worked example
    ];

    const INVALID_GATES: [(f32, f32); 15] = [
        (0.5, 0.5),           // equal: no gap, so no hysteresis
        (0.3, 0.7),           // inverted
        (1.0, 1.0),           // equal at the top
        (0.0, 0.0),           // equal at the bottom
        (f32::NAN, 0.25),
        (0.75, f32::NAN),
        (f32::NAN, f32::NAN),
        (1.1, 0.25),          // enter above 1
        (f32::INFINITY, 0.25),
        (0.75, f32::NEG_INFINITY),
        (0.75, -0.1),         // release below 0
        (-0.1, -0.2),         // both below 0, correctly ordered
        (0.5, 1.5),           // release above 1
        (2.0, 1.5),           // both above 1, correctly ordered
        (f32::NEG_INFINITY, f32::NEG_INFINITY),
    ];

    #[test]
    fn interrupt_accepts_valid_gates_and_keeps_values() {
        for (enter, release) in VALID_GATES {
            let gate = Interrupt::new(enter, release)
                .unwrap_or_else(|e| panic!("({enter}, {release}) should be accepted: {e}"));
            assert_eq!(gate.enter(), enter);
            assert_eq!(gate.release(), release);
        }
    }

    #[test]
    fn interrupt_rejects_invalid_gates_and_reports_values() {
        for (enter, release) in INVALID_GATES {
            match Interrupt::new(enter, release) {
                Err(TemperamentError::InvalidInterrupt { enter: e, release: r }) => {
                    assert!(
                        e.to_bits() == enter.to_bits() && r.to_bits() == release.to_bits(),
                        "reported ({e}, {r}) instead of ({enter}, {release})"
                    );
                }
                other => panic!("({enter}, {release}) should be rejected, got {other:?}"),
            }
        }
    }

    #[test]
    fn interrupt_default_is_valid() {
        let d = Interrupt::default();
        assert!(Interrupt::new(d.enter(), d.release()).is_ok());
    }

    #[test]
    fn error_messages_name_the_offending_values() {
        let w = TemperamentError::InvalidWeight { need: Need::Standing, value: -2.0 };
        let text = w.to_string();
        assert!(text.contains("Standing") && text.contains("-2"), "{text}");

        let i = TemperamentError::InvalidInterrupt { enter: 0.3, release: 0.7 };
        let text = i.to_string();
        assert!(text.contains("0.3") && text.contains("0.7"), "{text}");
    }

    /// Halfmark must be finite and strictly above 0, or c / (c + k) is 0 / 0 at c = 0.
    const VALID_HALFMARKS: [f32; 6] = [f32::MIN_POSITIVE, 0.001, 1.0, 50.0, 500.0, f32::MAX];
    const INVALID_HALFMARKS: [f32; 8] = [
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.0,
        -0.0,
        -f32::MIN_POSITIVE,
        -1.0,
        f32::MIN,
    ];

    /// A Temperament with only the halfmark chosen.
    fn build(halfmark: f32) -> Result<Temperament, TemperamentError> {
        Temperament::new(Weights::default(), Interrupt::default(), halfmark)
    }

    #[test]
    fn temperament_accepts_each_valid_halfmark_and_keeps_it() {
        for halfmark in VALID_HALFMARKS {
            let t = build(halfmark)
                .unwrap_or_else(|e| panic!("halfmark {halfmark} should be accepted: {e}"));
            assert_eq!(t.surplus_halfmark(), halfmark);
        }
    }

    #[test]
    fn temperament_rejects_each_invalid_halfmark_and_reports_it() {
        for halfmark in INVALID_HALFMARKS {
            match build(halfmark) {
                Err(TemperamentError::InvalidSurplusHalfmark(got)) => assert!(
                    got.to_bits() == halfmark.to_bits(),
                    "reported {got} instead of {halfmark}"
                ),
                other => panic!("halfmark {halfmark} should be rejected, got {other:?}"),
            }
        }
    }

    #[test]
    fn temperament_passes_weights_and_interrupt_through_unchanged() {
        let weights = Weights::from_fn(|n| n as usize as f32 * 0.5).unwrap();
        let interrupt = Interrupt::new(0.9, 0.2).unwrap();
        let t = Temperament::new(weights, interrupt, 50.0).unwrap();
        assert_eq!(*t.weights(), weights);
        assert_eq!(t.interrupt(), interrupt);
    }

    #[test]
    fn default_temperament_is_valid_and_matches_its_parts() {
        let d: Temperament = Temperament::default();
        let rebuilt = Temperament::new(*d.weights(), d.interrupt(), d.surplus_halfmark());
        assert_eq!(rebuilt, Ok(d));
    }

    #[test]
    fn halfmark_error_message_names_the_value() {
        let text = TemperamentError::InvalidSurplusHalfmark(-3.0).to_string();
        assert!(text.contains("-3"), "{text}");
    }
}
