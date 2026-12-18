//! A read-only terminal view of a `World`. It takes shared references only, so looking
//! cannot change a run. Rendering is pure string building: the same world and rows
//! always give the same text.

pub mod bars;
pub mod glyph;

use crate::planner::NeedPolicy;
use crate::status::{EmbodiedState, Need};
use crate::trace::TraceRow;
use crate::world::World;
use std::io::{self, Write};

pub use bars::{bar, colored};
pub use glyph::{glyph, need_letter};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ViewOptions {
    /// Width of each need bar, in characters.
    pub bar_width: usize,
    /// Colour the bars with ANSI escapes.
    pub color: bool,
}

impl Default for ViewOptions {
    fn default() -> Self {
        Self { bar_width: 10, color: false }
    }
}

const ACTION_WIDTH: usize = 12;

/// Draw the world as text: a header, one glyph per dwarf, then a line per dwarf with
/// its need levels and last action.
///
/// `rows` is what the last `World::tick` returned, and supplies each dwarf's last
/// action; pass `&[]` to show none.
pub fn render<P: NeedPolicy>(world: &World<P>, rows: &[TraceRow], opts: &ViewOptions) -> String {
    let dwarves = world.dwarves();
    let glyphs: String = dwarves
        .iter()
        .map(|d| if d.alive { glyph(&d.status, &d.temperament, d.interrupted) } else { 'x' })
        .collect();

    let mut out = String::new();
    out.push_str(&format!(
        "seven moons  seed {}  tick {}  dwarves {}\n",
        world.seed(),
        world.tick_count(),
        dwarves.len()
    ));
    out.push_str(&format!("view  {glyphs}\n\n"));

    for (id, d) in dwarves.iter().enumerate() {
        let action = rows
            .iter()
            .find(|r| r.agent == id)
            .and_then(|r| r.action)
            .map_or("-".to_string(), |a| format!("{a:?}"));
        out.push_str(&format!(
            "#{id:<2} {} {action:<ACTION_WIDTH$}",
            if d.alive { glyph(&d.status, &d.temperament, d.interrupted) } else { 'x' }
        ));
        for need in Need::ALL {
            let level = d
                .status
                .level(need, &d.temperament)
                .map_or(0.0, |u| u.get());
            let b = bar(level, opts.bar_width);
            let b = if opts.color { colored(&b, level) } else { b };
            out.push_str(&format!(" {} [{b}] {level:.2}", need_letter(need)));
        }
        out.push_str(&format!(
            "  coins {:.1}\n",
            d.status.get(EmbodiedState::LiquidCurrency)
        ));
    }

    out.push_str("\nx dead   ! interrupted   . calm   s b t $ most urgent need   S survival  B belonging  T standing  $ surplus\n");
    out
}

/// Clear the terminal and move the cursor to the top left.
pub const CLEAR: &str = "\x1b[2J\x1b[H";

/// Write one frame, optionally replacing the previous one, and flush.
pub fn draw(out: &mut impl Write, frame: &str, clear: bool) -> io::Result<()> {
    if clear {
        out.write_all(CLEAR.as_bytes())?;
    }
    out.write_all(frame.as_bytes())?;
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::planner::{Budget, WeightedWithInterrupt};
    use crate::status::Status;
    use crate::temperament::Temperament;

    const BUDGET: Budget = Budget { max_expansions: 500, horizon: 2 };

    fn world(dwarves: usize) -> World<WeightedWithInterrupt> {
        let mut w = World::new(42, WeightedWithInterrupt, BUDGET);
        for i in 0..dwarves {
            let status = if i == 0 {
                Status::new(1.0, 0.15, 0.9, 0.8, 0.8, 100.0).unwrap()
            } else {
                Status::new(1.0, 0.9, 0.9, 0.9, 0.9, 30.0).unwrap()
            };
            w.add_dwarf(status, Temperament::default());
        }
        w
    }

    fn glyph_strip(text: &str) -> &str {
        text.lines().nth(1).unwrap().trim_start_matches("view").trim()
    }

    #[test]
    fn the_header_shows_seed_tick_and_dwarf_count() {
        let mut w = world(3);
        w.tick();
        w.tick();
        let text = render(&w, &[], &ViewOptions::default());
        assert_eq!(
            text.lines().next().unwrap(),
            "seven moons  seed 42  tick 2  dwarves 3"
        );
    }

    #[test]
    fn there_is_one_glyph_and_one_line_per_dwarf() {
        for n in [0, 1, 2, 7] {
            let w = world(n);
            let text = render(&w, &[], &ViewOptions::default());
            assert_eq!(glyph_strip(&text).chars().count(), n, "{n} dwarves");
            let lines = text.lines().filter(|l| l.starts_with('#')).count();
            assert_eq!(lines, n);
        }
    }

    #[test]
    fn the_interrupted_dwarf_is_marked_and_the_calm_one_is_not() {
        let mut w = world(2);
        let rows = w.tick();
        let text = render(&w, &rows, &ViewOptions::default());
        let strip = glyph_strip(&text);
        assert_eq!(strip.chars().next(), Some('!'), "{strip}");
        assert_ne!(strip.chars().nth(1), Some('!'), "{strip}");
    }

    #[test]
    fn each_dwarf_line_shows_every_need_its_action_and_its_coins() {
        let mut w = world(2);
        let rows = w.tick();
        let text = render(&w, &rows, &ViewOptions::default());
        for (id, line) in text.lines().filter(|l| l.starts_with('#')).enumerate() {
            for need in Need::ALL {
                assert!(line.contains(&format!("{} [", need_letter(need))), "{line}");
            }
            assert!(line.contains("coins"), "{line}");
            let want = rows[id].action.map_or("-".to_string(), |a| format!("{a:?}"));
            assert!(line.contains(&want), "{line} lacks {want}");
        }
        assert!(
            matches!(rows[0].action, Some(Action::Forage | Action::Rest | Action::Trade)),
            "scenario changed"
        );
    }

    #[test]
    fn with_no_rows_the_action_column_shows_a_dash() {
        let w = world(1);
        let text = render(&w, &[], &ViewOptions::default());
        let line = text.lines().find(|l| l.starts_with('#')).unwrap();
        assert!(line.starts_with("#0  ") && line.contains(" - "), "{line}");
    }

    #[test]
    fn colour_adds_escapes_only_when_asked() {
        let w = world(2);
        let plain = render(&w, &[], &ViewOptions { color: false, ..Default::default() });
        let colour = render(&w, &[], &ViewOptions { color: true, ..Default::default() });
        assert!(!plain.contains('\x1b'));
        assert!(colour.contains("\x1b[0m"));
        assert_ne!(plain, colour);
        // Stripping the escapes gives the plain text back.
        let mut stripped = String::new();
        let mut chars = colour.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                for e in chars.by_ref() {
                    if e == 'm' {
                        break;
                    }
                }
            } else {
                stripped.push(c);
            }
        }
        assert_eq!(stripped, plain);
    }

    #[test]
    fn bar_width_changes_the_bars_and_nothing_else() {
        let w = world(1);
        for width in [1, 4, 10, 20] {
            let text = render(&w, &[], &ViewOptions { bar_width: width, color: false });
            let line = text.lines().find(|l| l.starts_with('#')).unwrap();
            let bar_chars = line.chars().filter(|c| matches!(c, '█' | '░')).count();
            assert_eq!(bar_chars, width * Need::ALL.len(), "width {width}");
        }
    }

    #[test]
    fn rendering_is_pure_and_leaves_the_world_alone() {
        let mut w = world(2);
        let rows = w.tick();
        let before: Vec<_> = w.dwarves().to_vec();
        let a = render(&w, &rows, &ViewOptions::default());
        let b = render(&w, &rows, &ViewOptions::default());
        assert_eq!(a, b);
        assert_eq!(w.dwarves(), before.as_slice());
        assert_eq!(w.tick_count(), 1);
    }

    #[test]
    fn an_empty_world_renders_without_panicking() {
        let text = render(&world(0), &[], &ViewOptions::default());
        assert!(text.contains("dwarves 0"));
    }

    #[test]
    fn draw_clears_only_when_asked_and_always_writes_the_frame() {
        let mut with = Vec::new();
        draw(&mut with, "frame\n", true).unwrap();
        assert_eq!(String::from_utf8(with).unwrap(), format!("{CLEAR}frame\n"));

        let mut without = Vec::new();
        draw(&mut without, "frame\n", false).unwrap();
        assert_eq!(String::from_utf8(without).unwrap(), "frame\n");
    }
}
