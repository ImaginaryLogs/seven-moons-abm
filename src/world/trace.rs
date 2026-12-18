use crate::action::Action;
use crate::belief::{Archetype, Belief};
use crate::framing::{Relation, Signal};
use crate::status::{EmbodiedState, Status};
use std::io::{self, Write};

pub const HEADER: &str =
    "seed,tick,agent,health,satiety,shelter,belonging,standing,currency,interrupted,action,plan_cost,expanded,complete,alive";

/// One decision: the state the dwarf saw, what it chose, and what the search cost.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TraceRow {
    pub seed: u64,
    pub tick: u64,
    pub agent: usize,
    /// State at the moment of the decision, before the action.
    pub status: Status,
    pub interrupted: bool,
    /// `None` when the planner found nothing to do.
    pub action: Option<Action>,
    pub plan_cost: f32,
    pub expanded: usize,
    pub complete: bool,
    /// False for a dead dwarf; it takes no action.
    pub alive: bool,
}

impl TraceRow {
    pub fn write_csv(&self, out: &mut impl Write) -> io::Result<()> {
        let s = &self.status;
        let action = match self.action {
            Some(a) => format!("{a:?}"),
            None => "none".to_string(),
        };
        writeln!(
            out,
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.seed,
            self.tick,
            self.agent,
            s.get(EmbodiedState::Health),
            s.get(EmbodiedState::Satiety),
            s.get(EmbodiedState::ShelterSecurity),
            s.get(EmbodiedState::KinshipBelonging),
            s.get(EmbodiedState::ReciprocityStanding),
            s.get(EmbodiedState::LiquidCurrency),
            self.interrupted,
            action,
            self.plan_cost,
            self.expanded,
            self.complete,
            self.alive,
        )
    }
}

/// One signal, and what both ends hold after it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SignalRow {
    pub seed: u64,
    pub tick: u64,
    pub from: usize,
    pub to: usize,
    pub signal: Signal,
    pub sender: Relation,
    pub receiver: Relation,
    /// The receiver's belief about the sender.
    pub belief: Belief,
}

impl SignalRow {
    pub const HEADER: &'static str = "seed,tick,from,to,signal,from_frame,from_trust,to_frame,to_trust,cooperative,opportunistic,scarcity_stressed";

    pub fn write_csv(&self, out: &mut impl Write) -> io::Result<()> {
        writeln!(
            out,
            "{},{},{},{},{:?},{:?},{},{:?},{},{},{},{}",
            self.seed,
            self.tick,
            self.from,
            self.to,
            self.signal,
            self.sender.frame,
            self.sender.trust.get(),
            self.receiver.frame,
            self.receiver.trust.get(),
            self.belief[Archetype::Cooperative],
            self.belief[Archetype::Opportunistic],
            self.belief[Archetype::ScarcityStressed],
        )
    }
}

pub fn write_header(out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "{HEADER}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(action: Option<Action>) -> TraceRow {
        TraceRow {
            seed: 42,
            tick: 3,
            agent: 1,
            status: Status::new(1.0, 0.5, 0.25, 1.0, 0.0, 12.5).unwrap(),
            interrupted: true,
            action,
            plan_cost: 0.75,
            expanded: 9,
            complete: false,
            alive: true,
        }
    }

    fn line(r: &TraceRow) -> String {
        let mut buf = Vec::new();
        r.write_csv(&mut buf).unwrap();
        String::from_utf8(buf).unwrap()
    }

    #[test]
    fn a_row_has_one_line_and_as_many_columns_as_the_header() {
        for action in [None, Some(Action::Forage), Some(Action::ShareSurplus)] {
            let text = line(&row(action));
            assert_eq!(text.matches('\n').count(), 1);
            assert!(text.ends_with('\n'));
            assert_eq!(text.trim_end().split(',').count(), HEADER.split(',').count());
        }
    }

    #[test]
    fn a_row_writes_the_values_in_header_order() {
        assert_eq!(
            line(&row(Some(Action::Trade))),
            "42,3,1,1,0.5,0.25,1,0,12.5,true,Trade,0.75,9,false,true\n"
        );
        assert_eq!(
            line(&row(None)),
            "42,3,1,1,0.5,0.25,1,0,12.5,true,none,0.75,9,false,true\n"
        );
    }

    #[test]
    fn the_header_is_one_line() {
        let mut buf = Vec::new();
        write_header(&mut buf).unwrap();
        let text = String::from_utf8(buf).unwrap();
        assert_eq!(text, format!("{HEADER}\n"));
    }
}
