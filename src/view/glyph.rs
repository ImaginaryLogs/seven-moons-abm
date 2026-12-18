//! One character per dwarf: what is on its mind.

use crate::priority::urgencies;
use crate::status::{Need, Status};
use crate::temperament::Temperament;

/// Below this weighted urgency a dwarf looks calm.
const CALM: f32 = 0.05;

/// The letter used for a need in the view.
pub fn need_letter(need: Need) -> char {
    match need {
        Need::Survival => 'S',
        Need::Belonging => 'B',
        Need::Standing => 'T',
        Need::Surplus => '$',
    }
}

/// `!` while the survival interrupt is active, `.` when nothing weighs on the dwarf,
/// otherwise the lowercase letter of its most urgent need (`s`, `b`, `t` or `$`).
pub fn glyph(status: &Status, t: &Temperament, interrupted: bool) -> char {
    if interrupted {
        return '!';
    }
    let u = urgencies(status, t);
    let (index, max) = u
        .iter()
        .enumerate()
        .fold((0, 0.0), |best, (i, &v)| if v > best.1 { (i, v) } else { best });
    if max < CALM {
        '.'
    } else {
        need_letter(Need::ALL[index]).to_ascii_lowercase()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rich(vitality: f32, belonging: f32, standing: f32) -> Status {
        // 1e12 makes the surplus level exactly 1.
        Status::new(1.0, vitality, 1.0, belonging, standing, 1e12).unwrap()
    }

    #[test]
    fn the_interrupt_overrides_everything() {
        let t = Temperament::default();
        for status in [rich(1.0, 1.0, 1.0), rich(0.1, 0.0, 0.0), Status::default()] {
            assert_eq!(glyph(&status, &t, true), '!');
        }
    }

    #[test]
    fn a_dwarf_with_every_need_met_is_calm() {
        assert_eq!(glyph(&rich(1.0, 1.0, 1.0), &Temperament::default(), false), '.');
    }

    #[test]
    fn the_glyph_names_the_most_urgent_need() {
        let t = Temperament::default();
        assert_eq!(glyph(&rich(0.3, 1.0, 1.0), &t, false), 's');
        assert_eq!(glyph(&rich(1.0, 0.1, 1.0), &t, false), 'b');
        assert_eq!(glyph(&rich(1.0, 1.0, 0.05), &t, false), 't');
        // Default status has no money: surplus is the only unmet need.
        assert_eq!(glyph(&Status::default(), &t, false), '$');
    }

    #[test]
    fn need_letters_are_distinct() {
        let letters: Vec<char> = Need::ALL.iter().map(|n| need_letter(*n)).collect();
        for (i, a) in letters.iter().enumerate() {
            for b in &letters[i + 1..] {
                assert_ne!(a, b);
            }
        }
    }
}
