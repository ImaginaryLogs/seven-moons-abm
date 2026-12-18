//! Write every scenario's run as CSV files for the Python notebooks in `analysis/`.

use crate::belief::Archetype;
use crate::planner::{Budget, WeightedWithInterrupt};
use crate::scenarios::{BANK, ScenarioError};
use crate::status::EmbodiedState;
use crate::trace::{HEADER, SignalRow};
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;

const BUDGET: Budget = Budget {
    max_expansions: 2000,
    horizon: 3,
};

/// Run each scenario for seeds `1..=seeds`, with framing on and off, and write
/// `decisions.csv`, `signals.csv`, `links.csv`, `truth.csv`, `bodies.csv` and
/// `deals.csv` into `dir`. Every
/// row starts with the scenario name and whether framing was on (1 or 0).
pub fn export(dir: &Path, seeds: u64, ticks: u64) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let create = |name: &str| File::create(dir.join(name)).map(BufWriter::new);
    let mut decisions = create("decisions.csv")?;
    let mut signals = create("signals.csv")?;
    let mut links = create("links.csv")?;
    let mut truth = create("truth.csv")?;
    let mut bodies = create("bodies.csv")?;
    let mut deals = create("deals.csv")?;
    let mut deaths = create("deaths.csv")?;
    writeln!(deaths, "scenario,framing,seed,tick,agent,cause")?;
    writeln!(bodies, "scenario,framing,seed,tick,agent,stress,food,coins,alive")?;
    writeln!(deals, "scenario,framing,seed,tick,buyer,seller,good,price")?;
    writeln!(decisions, "scenario,framing,{HEADER}")?;
    writeln!(signals, "scenario,framing,{}", SignalRow::HEADER)?;
    writeln!(
        links,
        "scenario,framing,seed,holder,other,frame,trust,cooperative,opportunistic,scarcity_stressed"
    )?;
    writeln!(truth, "scenario,sender,observer,kind")?;

    for scenario in BANK {
        let name = scenario.name;
        for s in scenario.sources {
            writeln!(truth, "{name},{},{},{:?}", s.from, s.to, s.kind)?;
        }
        for framing in [true, false] {
            let on = u8::from(framing);
            for seed in 1..=seeds {
                let mut world = scenario
                    .build(seed, WeightedWithInterrupt, BUDGET)
                    .map_err(|e: ScenarioError| io::Error::other(e.to_string()))?;
                world.set_framing(framing);
                for tick in 0..ticks {
                    for row in world.tick() {
                        write!(decisions, "{name},{on},")?;
                        row.write_csv(&mut decisions)?;
                    }
                    for row in world.signals() {
                        write!(signals, "{name},{on},")?;
                        row.write_csv(&mut signals)?;
                    }
                    for (agent, dwarf) in world.dwarves().iter().enumerate() {
                        writeln!(
                            bodies,
                            "{name},{on},{seed},{tick},{agent},{},{},{},{}",
                            world.stress(agent),
                            world.food(agent),
                            dwarf.status.get(EmbodiedState::LiquidCurrency),
                            dwarf.alive,
                        )?;
                    }
                    for d in world.deaths() {
                        writeln!(
                            deaths,
                            "{name},{on},{seed},{tick},{},{:?}",
                            d.agent, d.cause
                        )?;
                    }
                    for d in world.deals() {
                        writeln!(
                            deals,
                            "{name},{on},{seed},{tick},{},{},{:?},{}",
                            d.buyer, d.seller, d.good, d.price
                        )?;
                    }
                }
                for (holder, other, link) in world.links() {
                    writeln!(
                        links,
                        "{name},{on},{seed},{holder},{other},{:?},{},{},{},{}",
                        link.relation.frame,
                        link.relation.trust.get(),
                        link.belief[Archetype::Cooperative],
                        link.belief[Archetype::Opportunistic],
                        link.belief[Archetype::ScarcityStressed],
                    )?;
                }
            }
        }
    }
    // Flush here so that a full disk is reported, not ignored on drop.
    decisions.flush()?;
    signals.flush()?;
    links.flush()?;
    truth.flush()?;
    bodies.flush()?;
    deals.flush()?;
    deaths.flush()
}
