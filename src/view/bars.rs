//! Level bars and colour. Pure string building.

const FULL: char = '█';
const EMPTY: char = '░';

/// A bar `width` characters wide, filled in proportion to `level` (clamped to 0..=1;
/// NaN draws as empty).
pub fn bar(level: f32, width: usize) -> String {
    let filled = if level.is_nan() {
        0
    } else {
        ((level.clamp(0.0, 1.0) * width as f32).round() as usize).min(width)
    };
    let mut s = String::with_capacity(width * 3);
    s.extend(std::iter::repeat_n(FULL, filled));
    s.extend(std::iter::repeat_n(EMPTY, width - filled));
    s
}

const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RED: &str = "\x1b[31m";
const RESET: &str = "\x1b[0m";

/// Wrap `text` in the colour for a need level: green when well met, yellow when
/// getting thin, red when low.
pub fn colored(text: &str, level: f32) -> String {
    let code = if level >= 0.6 {
        GREEN
    } else if level >= 0.3 {
        YELLOW
    } else {
        RED
    };
    format!("{code}{text}{RESET}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ends_and_the_middle_fill_as_expected() {
        assert_eq!(bar(0.0, 10), "░░░░░░░░░░");
        assert_eq!(bar(1.0, 10), "██████████");
        assert_eq!(bar(0.5, 10), "█████░░░░░");
    }

    #[test]
    fn out_of_range_and_nan_levels_are_clamped_not_panicked() {
        assert_eq!(bar(-3.0, 4), "░░░░");
        assert_eq!(bar(7.0, 4), "████");
        assert_eq!(bar(f32::NAN, 4), "░░░░");
        assert_eq!(bar(f32::INFINITY, 4), "████");
        assert_eq!(bar(f32::NEG_INFINITY, 4), "░░░░");
    }

    #[test]
    fn a_bar_is_always_exactly_width_characters_and_never_shrinks_as_level_rises() {
        for width in [0, 1, 2, 5, 10, 33] {
            let mut previous = 0;
            for step in 0..=100 {
                let b = bar(step as f32 / 100.0, width);
                assert_eq!(b.chars().count(), width, "width {width}");
                let filled = b.chars().filter(|c| *c == FULL).count();
                assert!(filled >= previous, "width {width}, step {step}");
                previous = filled;
            }
        }
    }

    #[test]
    fn colour_changes_at_the_thresholds_and_always_resets() {
        assert!(colored("x", 1.0).starts_with(GREEN));
        assert!(colored("x", 0.6).starts_with(GREEN));
        assert!(colored("x", 0.59).starts_with(YELLOW));
        assert!(colored("x", 0.3).starts_with(YELLOW));
        assert!(colored("x", 0.29).starts_with(RED));
        assert!(colored("x", 0.0).starts_with(RED));
        for level in [0.0, 0.4, 0.9] {
            assert!(colored("x", level).ends_with(RESET));
            assert!(colored("x", level).contains('x'));
        }
    }
}
