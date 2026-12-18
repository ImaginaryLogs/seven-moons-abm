use seven_moons_abm::controller::Controller;
use seven_moons_abm::experiment::{compare, train, train_forced, TEST_SEEDS, TRAIN_SEEDS};
use seven_moons_abm::export::export;
use seven_moons_abm::planner::{Budget, WeightedWithInterrupt};
use seven_moons_abm::scenarios::{self, BANK};
use seven_moons_abm::view::{draw, render, ViewOptions};
use std::io::{self, BufWriter, Write};
use std::rc::Rc;
use std::time::Duration;

/// `cargo run -- [csv|watch|social|symbols|learn|export|list] [seed] [ticks] [--scenario NAME] [--no-framing] [--no-scratchpad]
///   [--no-market] [--no-exposure] [--no-stress] [--no-death]`
/// - `csv` (default) writes the decision trace as CSV to stdout.
/// - `social` writes every signal between dwarves as CSV.
/// - `watch` redraws the world in the terminal after every tick.
/// - `symbols` runs, then writes what each dwarf's scratchpad holds, as CSV.
/// - `learn` trains a controller and compares it with none. Ignores the seed; the
///   second number is still the tick count.
/// - `export [seeds] [ticks]` runs every scenario into `analysis/data/`.
/// - `list` names the scenarios.
fn main() -> io::Result<()> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let bad = |msg: String| io::Error::new(io::ErrorKind::InvalidInput, msg);

    let framing = match args.iter().position(|a| a == "--no-framing") {
        Some(i) => {
            args.remove(i);
            false
        }
        None => true,
    };
    let scratchpad = match args.iter().position(|a| a == "--no-scratchpad") {
        Some(i) => {
            args.remove(i);
            false
        }
        None => true,
    };
    let mut off = |flag: &str| {
        let found = args.iter().position(|a| a == flag);
        found.map(|i| args.remove(i)).is_some()
    };
    let (no_market, no_exposure, no_stress) =
        (off("--no-market"), off("--no-exposure"), off("--no-stress"));
    let no_death = off("--no-death");
    let name = match args.iter().position(|a| a == "--scenario") {
        Some(i) => {
            args.remove(i);
            if i >= args.len() {
                return Err(bad("--scenario needs a name".into()));
            }
            args.remove(i)
        }
        None => "default".to_string(),
    };
    let mode = match args.first().map(String::as_str) {
        Some(m @ ("csv" | "watch" | "social" | "symbols" | "learn" | "export" | "list")) => {
            let m = m.to_string();
            args.remove(0);
            m
        }
        _ => "csv".to_string(),
    };
    if mode == "list" {
        for s in BANK {
            println!("{:<20} {}", s.name, s.about);
        }
        return Ok(());
    }
    if mode == "export" {
        let seeds = args.first().and_then(|s| s.parse().ok()).unwrap_or(30);
        let ticks = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(80);
        let dir = std::path::Path::new("analysis/data");
        export(dir, seeds, ticks)?;
        println!("wrote {} ({seeds} seeds, {ticks} ticks)", dir.display());
        return Ok(());
    }
    let seed: u64 = args.first().and_then(|s| s.parse().ok()).unwrap_or(42);
    let ticks: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(80);

    let budget = Budget { max_expansions: 2000, horizon: 3 };
    let scenario = scenarios::find(&name)
        .ok_or_else(|| bad(format!("unknown scenario {name:?}; try `list`")))?;
    if mode == "learn" {
        let failed = |e: seven_moons_abm::scenarios::ScenarioError| bad(e.to_string());
        let ticks = ticks as usize;
        let seen = train(scenario, TRAIN_SEEDS, ticks).map_err(failed)?;
        let forced = train_forced(scenario, TRAIN_SEEDS, ticks).map_err(failed)?;
        println!(
            "scenario {name}, {ticks} ticks, usable entries: observed {}, forced {}",
            seen.usable(),
            forced.usable()
        );
        println!("training  limit  without  with     spread   better  changed");
        let tables: [(&str, Rc<dyn Controller>); 2] =
            [("observed", Rc::new(seen)), ("forced", Rc::new(forced))];
        for (label, table) in &tables {
            for limit in [0.02, 0.05, 0.1] {
                let c = compare(scenario, table, limit, TEST_SEEDS, ticks).map_err(failed)?;
                println!(
                    "{label:<9} {limit:<6} {:<8.4} {:<8.4} {:<8.4} {:>2}/{:<4} {:.1}%",
                    c.without,
                    c.with,
                    c.spread,
                    c.better,
                    c.seeds,
                    c.changed * 100.0
                );
            }
        }
        return Ok(());
    }
    let mut world = scenario
        .build(seed, WeightedWithInterrupt, budget)
        .map_err(|e| bad(e.to_string()))?;
    let mut rules = world.rules();
    rules.market &= !no_market;
    rules.exposure &= !no_exposure;
    rules.stress &= !no_stress;
    rules.immortal = no_death;
    world.set_rules(rules);
    world.set_framing(framing);
    world.set_scratchpad(scratchpad);

    let stdout = io::stdout();
    match mode.as_str() {
        "watch" => {
            let opts = ViewOptions { color: true, ..ViewOptions::default() };
            let mut out = stdout.lock();
            draw(&mut out, &render(&world, &[], &opts), true)?;
            for _ in 0..ticks {
                std::thread::sleep(Duration::from_millis(250));
                let rows = world.tick();
                draw(&mut out, &render(&world, &rows, &opts), true)?;
            }
            out.flush()
        }
        "symbols" => {
            for _ in 0..ticks {
                world.tick();
            }
            let mut out = stdout.lock();
            writeln!(out, "agent,chain,seen,weight,last_used,health,satiety,shelter,belonging,standing,currency")?;
            for agent in 0..world.dwarves().len() {
                for s in world.scratchpad(agent).symbols() {
                    let chain: Vec<String> =
                        s.chain.actions().iter().map(|a| format!("{a:?}")).collect();
                    let outcome: Vec<String> = s.outcome.iter().map(f32::to_string).collect();
                    writeln!(
                        out,
                        "{agent},{},{},{},{},{}",
                        chain.join(">"),
                        s.seen,
                        s.weight,
                        s.last_used,
                        outcome.join(",")
                    )?;
                }
            }
            Ok(())
        }
        "social" => world.run_social(ticks, &mut BufWriter::new(stdout.lock())),
        _ => world.run(ticks, &mut BufWriter::new(stdout.lock())),
    }
}
