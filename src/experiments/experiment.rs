//! Train a table controller on some seeds and compare it with no controller on
//! others.

use crate::controller::{
    Controller, Key, OUTCOME_TICKS, PairedController, REFERENCE, Step, TableController,
};
use crate::action::Action;
use crate::world::World;
use crate::planner::{Budget, WeightedWithInterrupt};
use crate::priority::total_urgency;
use crate::scenarios::{Scenario, ScenarioError};
use std::rc::Rc;

pub const TRAIN_SEEDS: std::ops::RangeInclusive<u64> = 1..=200;
/// Not looked at while the method was being worked out.
pub const TEST_SEEDS: std::ops::RangeInclusive<u64> = 2001..=2030;
/// Forced-choice training forks the world on every this-many ticks.
const FORK_EVERY: usize = 5;
/// Share of training decisions taken at random.
const EXPLORE: f32 = 0.2;
const BUDGET: Budget = Budget {
    max_expansions: 2000,
    horizon: 3,
};

/// One table shared by every dwarf in the scenario.
pub fn train(
    scenario: &Scenario,
    seeds: impl IntoIterator<Item = u64>,
    ticks: usize,
) -> Result<TableController, ScenarioError> {
    let mut table = TableController::default();
    for seed in seeds {
        let mut world = scenario.build(seed, WeightedWithInterrupt, BUDGET)?;
        world.set_exploration(EXPLORE);
        let mut lives: Vec<Vec<Step>> = vec![Vec::new(); scenario.dwarves.len()];
        for _ in 0..ticks {
            let rows = world.tick();
            for (row, dwarf) in rows.iter().zip(world.dwarves()) {
                let decision = row
                    .action
                    .map(|a| (Key::of(&row.status, world.frame_seen(row.agent)), a));
                let urgency = total_urgency(&dwarf.status, &dwarf.temperament);
                lives[row.agent].push((decision, urgency));
            }
        }
        for life in &lives {
            table.learn(life);
        }
    }
    Ok(table)
}

/// Force `action` in a copy of `world` and follow the planner from there. Returns
/// the situation decided in and the dwarf's urgency summed over the outcome ticks.
fn outcome(
    world: &World<WeightedWithInterrupt>,
    agent: usize,
    action: Action,
) -> (Key, f32) {
    let mut fork = world.clone();
    fork.force(agent, action);
    let mut key = None;
    let mut total = 0.0;
    for _ in 0..OUTCOME_TICKS {
        let rows = fork.tick();
        key.get_or_insert_with(|| Key::of(&rows[agent].status, fork.frame_seen(agent)));
        let dwarf = &fork.dwarves()[agent];
        total += total_urgency(&dwarf.status, &dwarf.temperament);
    }
    (key.expect("at least one outcome tick"), total)
}

/// Like `train`, but from each sampled state every allowed action is tried in its
/// own copy of the world, with the same random draws.
pub fn train_forced(
    scenario: &Scenario,
    seeds: impl IntoIterator<Item = u64>,
    ticks: usize,
) -> Result<PairedController, ScenarioError> {
    let mut table = PairedController::default();
    for seed in seeds {
        let mut world = scenario.build(seed, WeightedWithInterrupt, BUDGET)?;
        for tick in 0..ticks {
            // Offset by seed, so that all ticks get sampled.
            if (tick + seed as usize).is_multiple_of(FORK_EVERY) {
                for agent in 0..scenario.dwarves.len() {
                    let (key, reference) = outcome(&world, agent, REFERENCE);
                    for action in world.options(agent) {
                        if action != REFERENCE {
                            let (_, total) = outcome(&world, agent, action);
                            table.record(key, action, total - reference);
                        }
                    }
                }
            }
            world.tick();
        }
    }
    Ok(table)
}

/// Results over the test seeds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Comparison {
    /// Mean total urgency per dwarf per tick, without the controller. Lower is better.
    pub without: f32,
    /// The same with it.
    pub with: f32,
    /// Standard deviation over seeds of (with - without).
    pub spread: f32,
    /// Seeds where the controller did better.
    pub better: usize,
    pub seeds: usize,
    /// Share of decisions where the bias changed the chosen action.
    pub changed: f32,
}

pub fn compare(
    scenario: &Scenario,
    table: &Rc<dyn Controller>,
    limit: f32,
    seeds: impl IntoIterator<Item = u64>,
    ticks: usize,
) -> Result<Comparison, ScenarioError> {
    let decisions = ticks * scenario.dwarves.len();
    let mut pairs = Vec::new();
    let mut changed = 0;
    for seed in seeds {
        let mut mean = [0.0_f32; 2];
        for (arm, limit) in [0.0, limit].into_iter().enumerate() {
            let mut world = scenario.build(seed, WeightedWithInterrupt, BUDGET)?;
            world.set_controller(Rc::clone(table), limit);
            for _ in 0..ticks {
                world.tick();
                mean[arm] += world
                    .dwarves()
                    .iter()
                    .map(|d| total_urgency(&d.status, &d.temperament))
                    .sum::<f32>();
            }
            mean[arm] /= decisions as f32;
            changed += world.changed_choices();
        }
        pairs.push(mean);
    }
    let n = pairs.len() as f32;
    let without = pairs.iter().map(|p| p[0]).sum::<f32>() / n;
    let with = pairs.iter().map(|p| p[1]).sum::<f32>() / n;
    let gap = with - without;
    let spread = (pairs.iter().map(|p| (p[1] - p[0] - gap).powi(2)).sum::<f32>() / n).sqrt();
    Ok(Comparison {
        without,
        with,
        spread,
        better: pairs.iter().filter(|p| p[1] < p[0]).count(),
        seeds: pairs.len(),
        changed: changed as f32 / (n * decisions as f32),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenarios::find;

    #[test]
    fn a_limit_of_zero_changes_nothing() {
        let s = find("default").unwrap();
        let table = train(s, 1..=5, 60).unwrap();
        assert!(table.usable() > 0);
        let table: Rc<dyn Controller> = Rc::new(table);
        let got = compare(s, &table, 0.0, 100..=103, 40).unwrap();
        assert_eq!((got.without, got.changed, got.better), (got.with, 0.0, 0));
    }

    #[test]
    fn forced_training_finds_something_to_compare() {
        let table = train_forced(find("default").unwrap(), 1..=10, 60).unwrap();
        assert!(table.usable() > 0);
    }

    #[test]
    fn training_twice_gives_the_same_result() {
        let s = find("default").unwrap();
        let run = || {
            let table: Rc<dyn Controller> = Rc::new(train_forced(s, 1..=5, 60).unwrap());
            compare(s, &table, 0.05, 100..=102, 40).unwrap()
        };
        assert_eq!(run(), run());
    }
}
