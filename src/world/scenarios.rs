//! A bank of named starting worlds. Each is plain data (numbers and names), so the
//! same shape can later be read from a file: see docs/zettels/1i-scenarios.md.

use crate::belief::Archetype;
use crate::framing::Signal;
use crate::planner::{Budget, NeedPolicy};
use crate::status::{PerNeed, Status, StatusError};
use crate::temperament::{Interrupt, Temperament, TemperamentError, Weights};
use crate::world::{Event, PatchRule, Rules, Skills, Source, World};

/// One dwarf as raw numbers, checked when the world is built.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DwarfSpec {
    /// health, satiety, shelter, belonging, standing, currency
    pub status: [f32; 6],
    /// survival, belonging, standing, surplus
    pub weights: [f32; 4],
    /// (enter, release)
    pub interrupt: (f32, f32),
    pub surplus_halfmark: f32,
    pub skills: Skills,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scenario {
    pub name: &'static str,
    pub about: &'static str,
    pub dwarves: &'static [DwarfSpec],
    /// Scripted signals, on top of the ones the dwarves' own actions send.
    pub events: &'static [Event],
    /// Senders with a hidden true type.
    pub sources: &'static [Source],
    pub rules: Rules,
}

#[derive(Debug, PartialEq)]
pub enum ScenarioError {
    Status(StatusError),
    Temperament(TemperamentError),
    /// A scripted event names a missing dwarf, or a dwarf signalling itself.
    BadEvent(Event),
    BadSource(Source),
}

impl std::fmt::Display for ScenarioError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Status(e) => write!(f, "bad status: {e}"),
            Self::Temperament(e) => write!(f, "bad temperament: {e}"),
            Self::BadEvent(e) => write!(f, "bad event: {e:?}"),
            Self::BadSource(s) => write!(f, "bad source: {s:?}"),
        }
    }
}

impl std::error::Error for ScenarioError {}

impl DwarfSpec {
    const fn with_status(status: [f32; 6]) -> Self {
        Self {
            status,
            weights: [1.0, 0.7, 0.5, 0.3],
            interrupt: (0.7, 0.4),
            surplus_halfmark: 50.0,
            skills: Skills::PLAIN,
        }
    }

    fn build(&self) -> Result<(Status, Temperament), ScenarioError> {
        let [health, satiety, shelter, belonging, standing, currency] = self.status;
        let status = Status::new(health, satiety, shelter, belonging, standing, currency)
            .map_err(ScenarioError::Status)?;
        let temperament = Weights::new(PerNeed::new(self.weights))
            .and_then(|w| {
                let (enter, release) = self.interrupt;
                Temperament::new(w, Interrupt::new(enter, release)?, self.surplus_halfmark)
            })
            .map_err(ScenarioError::Temperament)?;
        Ok((status, temperament))
    }
}

impl Scenario {
    /// A new world in this starting state.
    pub fn build<P: NeedPolicy>(
        &self,
        seed: u64,
        policy: P,
        budget: Budget,
    ) -> Result<World<P>, ScenarioError> {
        let mut world = World::new(seed, policy, budget);
        for spec in self.dwarves {
            let (status, temperament) = spec.build()?;
            let id = world.add_dwarf(status, temperament);
            world.set_skills(id, spec.skills);
        }
        world.set_rules(self.rules);
        let n = self.dwarves.len();
        for &event in self.events {
            if event.from >= n || event.to >= n || event.from == event.to {
                return Err(ScenarioError::BadEvent(event));
            }
            world.schedule(event);
        }
        for &source in self.sources {
            if source.from >= n || source.to >= n || source.from == source.to {
                return Err(ScenarioError::BadSource(source));
            }
            world.add_source(source);
        }
        Ok(world)
    }
}

const STARVING_RICH: DwarfSpec = DwarfSpec::with_status([1.0, 0.15, 0.9, 0.8, 0.8, 100.0]);
const COMFORTABLE: DwarfSpec = DwarfSpec::with_status([1.0, 0.9, 0.9, 0.9, 0.9, 30.0]);
/// Cannot trade or share, so only scripted signals reach these dwarves.
const BROKE: DwarfSpec = DwarfSpec::with_status([1.0, 0.9, 0.9, 0.8, 0.8, 0.0]);
const ASOCIAL: DwarfSpec = DwarfSpec {
    weights: [1.0, 0.0, 0.0, 0.0],
    ..STARVING_RICH
};

const fn signal(tick: u64, signal: Signal) -> Event {
    Event { tick, from: 0, to: 1, signal }
}

/// Low on company, with coins to spend on it.
const LONELY_RICH: DwarfSpec = DwarfSpec::with_status([1.0, 0.9, 0.9, 0.2, 0.2, 200.0]);

const TORN: DwarfSpec = DwarfSpec::with_status([1.0, 0.9, 0.35, 0.3, 0.6, 30.0]);
const NEARLY_STARVING: DwarfSpec = DwarfSpec::with_status([1.0, 0.32, 0.9, 0.3, 0.3, 60.0]);

const fn event(tick: u64, from: usize, to: usize, signal: Signal) -> Event {
    Event { tick, from, to, signal }
}

const fn source(from: usize, to: usize, kind: Archetype) -> Source {
    Source { from, to, kind }
}

const MARKET: Rules = Rules {
    market: true,
    ..Rules::NONE
};
/// Less grows back each tick than four dwarves try to take.
const LEAN_PATCH: PatchRule = PatchRule {
    capacity: 12,
    regrow: 1,
};
const FORAGER: DwarfSpec = DwarfSpec {
    skills: Skills {
        forage: 1.0,
        catch: 1,
        build: 0.3,
    },
    ..DwarfSpec::with_status([1.0, 0.8, 0.6, 0.6, 0.6, 40.0])
};
const BUILDER: DwarfSpec = DwarfSpec {
    skills: Skills {
        forage: 0.3,
        catch: 0,
        build: 1.5,
    },
    ..DwarfSpec::with_status([1.0, 0.8, 0.6, 0.6, 0.6, 40.0])
};
const HOMELESS: DwarfSpec = DwarfSpec::with_status([1.0, 0.8, 0.2, 0.6, 0.6, 20.0]);

pub const BANK: &[Scenario] = &[
    Scenario {
        name: "default",
        about: "A starving dwarf with money, and a comfortable one.",
        dwarves: &[STARVING_RICH, COMFORTABLE],
        events: &[],
        sources: &[],
        rules: Rules::NONE,
    },
    Scenario {
        name: "asocial",
        about: "The default, but both dwarves care only about survival.",
        dwarves: &[
            ASOCIAL,
            DwarfSpec {
                weights: [1.0, 0.0, 0.0, 0.0],
                ..COMFORTABLE
            },
        ],
        events: &[],
        sources: &[],
        rules: Rules::NONE,
    },
    Scenario {
        name: "favour-then-price",
        about: "Dwarf 0 asks a favour of dwarf 1, then quotes a price.",
        dwarves: &[BROKE, BROKE],
        events: &[signal(0, Signal::RequestFavor), signal(1, Signal::QuotePrice)],
        sources: &[],
        rules: Rules::NONE,
    },
    Scenario {
        name: "price-then-favour",
        about: "Dwarf 0 quotes a price to dwarf 1, then asks a favour.",
        dwarves: &[BROKE, BROKE],
        events: &[signal(0, Signal::QuotePrice), signal(1, Signal::RequestFavor)],
        sources: &[],
        rules: Rules::NONE,
    },
    Scenario {
        name: "lonely-friends",
        about: "Old friends with money who have lost touch.",
        dwarves: &[LONELY_RICH, LONELY_RICH],
        events: &[
            signal(0, Signal::RequestFavor),
            signal(0, Signal::RequestFavor),
            signal(0, Signal::RequestFavor),
        ],
        sources: &[],
        rules: Rules::NONE,
    },
    // ---- hidden types: is the belief right? ----
    Scenario {
        name: "hidden-cooperative",
        about: "Dwarf 0 is secretly cooperative; dwarf 1 watches.",
        dwarves: &[BROKE, BROKE],
        events: &[],
        sources: &[source(0, 1, Archetype::Cooperative)],
        rules: Rules::NONE,
    },
    Scenario {
        name: "hidden-opportunist",
        about: "Dwarf 0 is secretly opportunistic; dwarf 1 watches.",
        dwarves: &[BROKE, BROKE],
        events: &[],
        sources: &[source(0, 1, Archetype::Opportunistic)],
        rules: Rules::NONE,
    },
    Scenario {
        name: "hidden-stressed",
        about: "Dwarf 0 is secretly scarcity-stressed; dwarf 1 watches.",
        dwarves: &[BROKE, BROKE],
        events: &[],
        sources: &[source(0, 1, Archetype::ScarcityStressed)],
        rules: Rules::NONE,
    },
    Scenario {
        name: "mixed-company",
        about: "Dwarf 3 watches one dwarf of each hidden type.",
        dwarves: &[BROKE, BROKE, BROKE, BROKE],
        events: &[],
        sources: &[
            source(0, 3, Archetype::Cooperative),
            source(1, 3, Archetype::Opportunistic),
            source(2, 3, Archetype::ScarcityStressed),
        ],
        rules: Rules::NONE,
    },
    // ---- choices: what gets picked when needs pull apart? ----
    Scenario {
        name: "shelter-or-company",
        about: "Poor shelter and few friends, with coins for only one at a time.",
        dwarves: &[TORN, TORN],
        events: &[],
        sources: &[],
        rules: Rules::NONE,
    },
    Scenario {
        name: "edge-of-survival",
        about: "Just short of the survival interrupt, and lonely.",
        dwarves: &[NEARLY_STARVING, NEARLY_STARVING],
        events: &[],
        sources: &[],
        rules: Rules::NONE,
    },
    Scenario {
        name: "modest-and-greedy",
        about: "Same start; one is content with few coins, one wants many.",
        dwarves: &[
            DwarfSpec {
                surplus_halfmark: 20.0,
                ..LONELY_RICH
            },
            DwarfSpec {
                surplus_halfmark: 500.0,
                ..LONELY_RICH
            },
        ],
        events: &[],
        sources: &[],
        rules: Rules::NONE,
    },
    // ---- graph: who holds what about whom? ----
    Scenario {
        name: "village",
        about: "Five lonely dwarves with money, two pairs already friendly.",
        dwarves: &[LONELY_RICH, LONELY_RICH, LONELY_RICH, LONELY_RICH, LONELY_RICH],
        events: &[
            event(0, 0, 1, Signal::RequestFavor),
            event(0, 2, 3, Signal::RequestFavor),
        ],
        sources: &[],
        rules: Rules::NONE,
    },
    Scenario {
        name: "falling-out",
        about: "Old friends, until one quotes a price.",
        dwarves: &[LONELY_RICH, LONELY_RICH],
        events: &[
            signal(0, Signal::RequestFavor),
            signal(0, Signal::RequestFavor),
            signal(0, Signal::RequestFavor),
            signal(3, Signal::QuotePrice),
        ],
        sources: &[],
        rules: Rules::NONE,
    },
    Scenario {
        name: "two-camps",
        about: "Two pairs of friends who only quote prices across the divide.",
        dwarves: &[LONELY_RICH, LONELY_RICH, LONELY_RICH, LONELY_RICH],
        events: &[
            event(0, 0, 1, Signal::RequestFavor),
            event(0, 1, 0, Signal::RequestFavor),
            event(0, 2, 3, Signal::RequestFavor),
            event(0, 3, 2, Signal::RequestFavor),
            event(0, 0, 2, Signal::QuotePrice),
            event(0, 1, 3, Signal::QuotePrice),
        ],
        sources: &[],
        rules: Rules::NONE,
    },
    // ---- market, body and stress ----
    Scenario {
        name: "forager-and-builder",
        about: "One catches food, one builds; they can buy from each other.",
        dwarves: &[FORAGER, BUILDER],
        events: &[],
        sources: &[],
        rules: MARKET,
    },
    Scenario {
        name: "market-village",
        about: "Two foragers and two builders.",
        dwarves: &[FORAGER, BUILDER, FORAGER, BUILDER],
        events: &[],
        sources: &[],
        rules: MARKET,
    },
    Scenario {
        name: "exposed",
        about: "Bad shelter drains vitality.",
        dwarves: &[HOMELESS, HOMELESS],
        events: &[],
        sources: &[],
        rules: Rules {
            exposure: true,
            ..Rules::NONE
        },
    },
    Scenario {
        name: "exposed-and-stressed",
        about: "Bad shelter, and stress that eats into planning.",
        dwarves: &[HOMELESS, HOMELESS],
        events: &[],
        sources: &[],
        rules: Rules {
            exposure: true,
            stress: true,
            expansion_cap: Some(12),
            ..Rules::NONE
        },
    },
    Scenario {
        name: "everything",
        about: "Market, exposure and stress together.",
        dwarves: &[FORAGER, BUILDER, FORAGER, BUILDER],
        events: &[],
        sources: &[],
        rules: Rules {
            market: true,
            exposure: true,
            stress: true,
            expansion_cap: Some(12),
            ..Rules::NONE
        },
    },
    // ---- death and scarcity ----
    Scenario {
        name: "famine",
        about: "Four dwarves, one berry patch that regrows too slowly.",
        dwarves: &[LONELY_RICH, LONELY_RICH, LONELY_RICH, LONELY_RICH],
        events: &[],
        sources: &[],
        rules: Rules {
            patch: Some(LEAN_PATCH),
            ..Rules::NONE
        },
    },
    Scenario {
        name: "hard-winter",
        about: "A market, a lean patch and the cold, all at once.",
        dwarves: &[FORAGER, BUILDER, FORAGER, BUILDER],
        events: &[],
        sources: &[],
        rules: Rules {
            market: true,
            exposure: true,
            patch: Some(LEAN_PATCH),
            ..Rules::NONE
        },
    },
];

pub fn find(name: &str) -> Option<&'static Scenario> {
    BANK.iter().find(|s| s.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framing::Frame;
    use crate::planner::WeightedWithInterrupt;

    const BUDGET: Budget = Budget { max_expansions: 500, horizon: 3 };

    fn run(name: &str, ticks: u64) -> World<WeightedWithInterrupt> {
        let mut w = find(name)
            .unwrap()
            .build(42, WeightedWithInterrupt, BUDGET)
            .unwrap();
        for _ in 0..ticks {
            w.tick();
        }
        w
    }

    #[test]
    fn every_scenario_builds_runs_and_has_its_own_name() {
        for (i, s) in BANK.iter().enumerate() {
            assert_eq!(run(s.name, 20).dwarves().len(), s.dwarves.len());
            assert!(BANK[i + 1..].iter().all(|o| o.name != s.name), "{}", s.name);
        }
    }

    #[test]
    fn the_two_orders_leave_different_relations_and_beliefs() {
        let ab = run("favour-then-price", 2).link(1, 0);
        let ba = run("price-then-favour", 2).link(1, 0);
        assert_eq!(ab.relation.frame, Frame::MonetaryNorm);
        assert_eq!(ba.relation.frame, Frame::MonetaryNorm);
        assert!(ab.relation.trust.get() > ba.relation.trust.get());
        assert_ne!(ab.belief, ba.belief);
    }

    #[test]
    fn a_watched_cooperator_is_usually_recognised() {
        // Over many seeds the true type should gain probability on average.
        let mut total = 0.0;
        for seed in 1..=200 {
            let mut w = find("hidden-cooperative")
                .unwrap()
                .build(seed, WeightedWithInterrupt, BUDGET)
                .unwrap();
            w.set_framing(false);
            for _ in 0..30 {
                w.tick();
            }
            total += w.link(1, 0).belief[Archetype::Cooperative];
        }
        assert!(total / 200.0 > 0.7, "{}", total / 200.0);
    }

    #[test]
    fn an_event_naming_a_missing_dwarf_or_itself_is_rejected() {
        const TO_NOBODY: &[Event] = &[Event { tick: 0, from: 0, to: 9, signal: Signal::Leave }];
        const TO_SELF: &[Event] = &[Event { tick: 0, from: 1, to: 1, signal: Signal::Leave }];
        for events in [TO_NOBODY, TO_SELF] {
            let bad = Scenario { events, ..BANK[0] };
            assert!(matches!(
                bad.build(1, WeightedWithInterrupt, BUDGET),
                Err(ScenarioError::BadEvent(_))
            ));
        }
    }
}
