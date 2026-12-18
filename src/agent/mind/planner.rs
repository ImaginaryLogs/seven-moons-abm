use crate::action::{apply_with, Action, Means};
use crate::graph::{Node, NodeArena, NodeId};
use crate::scratchpad::Chain;
use crate::priority::{interrupted_survival, total_urgency};
use crate::status::{EmbodiedState, Need, Status};
use crate::temperament::Temperament;
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap};

/// How much search is allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Budget {
    /// Hard cap on nodes expanded.
    pub max_expansions: usize,
    /// Length of a full plan, in actions.
    pub horizon: usize,
}

/// The need policy as a swappable trait.
pub trait NeedPolicy {
    /// Cost of being in `after`, paid once per step.
    fn step_cost(&self, after: &Status, t: &Temperament) -> f32;
    /// Whether the step from `before` to `after` may be taken.
    fn allows(&self, before: &Status, after: &Status, t: &Temperament, interrupted: bool) -> bool;
    /// The interrupt as of `status`, given the previous answer.
    fn interrupted(&self, status: &Status, t: &Temperament, was_active: bool) -> bool;
}

/// Weighted urgency only. Never interrupts, allows every action.
#[derive(Debug, Clone, Copy, Default)]
pub struct WeightedOnly;

impl NeedPolicy for WeightedOnly {
    fn step_cost(&self, after: &Status, t: &Temperament) -> f32 {
        total_urgency(after, t)
    }
    fn allows(&self, _: &Status, _: &Status, _: &Temperament, _: bool) -> bool {
        true
    }
    fn interrupted(&self, _: &Status, _: &Temperament, _: bool) -> bool {
        false
    }
}

use crate::priority::SURVIVAL_STATES;

/// Weighted urgency plus the survival interrupt: while it is active, only actions that
/// raise the survival level are allowed.
#[derive(Debug, Clone, Copy, Default)]
pub struct WeightedWithInterrupt;

impl NeedPolicy for WeightedWithInterrupt {
    fn step_cost(&self, after: &Status, t: &Temperament) -> f32 {
        total_urgency(after, t)
    }
    fn allows(&self, before: &Status, after: &Status, t: &Temperament, interrupted: bool) -> bool {
        if !interrupted {
            return true;
        }
        match (before.level(Need::Survival, t), after.level(Need::Survival, t)) {
            (Ok(b), Ok(a)) => {
                a > b
                    || SURVIVAL_STATES.into_iter().any(|s| {
                        1.0 - before.get(s) > t.interrupt().release() && after.get(s) > before.get(s)
                    })
            }
            _ => false,
        }
    }
    fn interrupted(&self, status: &Status, t: &Temperament, was_active: bool) -> bool {
        interrupted_survival(status, t, was_active).unwrap_or(was_active)
    }
}

/// The result of a search.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub actions: Vec<Action>,
    /// Sum of step costs along `actions`.
    pub cost: f32,
    pub final_status: Status,
    pub expanded: usize,
    /// False when the budget ran out (or every path hit a dead end) before a
    /// full-length path was found; `actions` is then the best partial plan.
    pub complete: bool,
}

/// Resolution of the duplicate-state key: states closer than 1 / KEY_SCALE are one state.
const KEY_SCALE: f32 = 1000.0;

type StateKey = (usize, [i64; 6], bool);

fn key_of(depth: usize, status: &Status, interrupted: bool) -> StateKey {
    let mut cells = [0_i64; 6];
    for (cell, state) in cells.iter_mut().zip(STATES) {
        *cell = (status.get(state) * KEY_SCALE).round() as i64;
    }
    (depth, cells, interrupted)
}

const STATES: [EmbodiedState; 6] = [
    EmbodiedState::Health,
    EmbodiedState::Satiety,
    EmbodiedState::ShelterSecurity,
    EmbodiedState::KinshipBelonging,
    EmbodiedState::ReciprocityStanding,
    EmbodiedState::LiquidCurrency,
];

/// Heap entry. Smallest `f` first; on ties deeper first, then earlier created, so equal
/// inputs always give equal plans.
#[derive(Debug, Clone, Copy)]
struct Entry {
    f: f32,
    depth: usize,
    seq: u64,
    id: NodeId,
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        self.f
            .total_cmp(&other.f)
            .then_with(|| other.depth.cmp(&self.depth))
            .then_with(|| self.seq.cmp(&other.seq))
    }
}
impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Entry {}

fn finish(arena: &NodeArena, id: NodeId, expanded: usize, complete: bool) -> Plan {
    let node = &arena[id];
    Plan {
        actions: arena.path_to(id),
        cost: node.g,
        final_status: node.status,
        expanded,
        complete,
    }
}

/// The actions worth considering from `status`, with their results. These are the ones
/// the policy allows. If it allows none of the possible actions (for example, the
/// interrupt is on but nothing affordable raises survival), all possible actions are
/// returned, so a dwarf is never left unable to act.
fn successors<P: NeedPolicy>(
    status: Status,
    interrupted: bool,
    t: &Temperament,
    policy: &P,
    means: Means,
) -> Vec<(Action, Status)> {
    let possible: Vec<(Action, Status)> = Action::ALL
        .into_iter()
        .filter_map(|a| apply_with(status, a, means).ok().map(|after| (a, after)))
        .collect();
    let allowed: Vec<(Action, Status)> = possible
        .iter()
        .copied()
        .filter(|(_, after)| policy.allows(&status, after, t, interrupted))
        .collect();
    if allowed.is_empty() { possible } else { allowed }
}

/// Find the cheapest action sequence of `budget.horizon` steps.
///
/// `heuristic` is a lower bound on the cost still to come from a state; `|_| 0.0` makes
/// this uniform-cost search, whose first full-length path is optimal. If the budget
/// runs out first, the deepest (then cheapest) node seen is returned with
/// `complete = false`.
pub fn plan<P: NeedPolicy>(
    start: Status,
    t: &Temperament,
    policy: &P,
    heuristic: impl Fn(&Status) -> f32,
    budget: &Budget,
) -> Plan {
    plan_from(start, false, t, policy, heuristic, budget)
}

/// Like `plan`, but the survival interrupt at `start` continues from `was_interrupted`
/// (the previous tick's answer) instead of starting fresh, so hysteresis survives
/// between plans.
pub fn plan_from<P: NeedPolicy>(
    start: Status,
    was_interrupted: bool,
    t: &Temperament,
    policy: &P,
    heuristic: impl Fn(&Status) -> f32,
    budget: &Budget,
) -> Plan {
    plan_bonded(start, was_interrupted, 1.0, t, policy, heuristic, budget)
}

/// Like `plan_from`, for a dwarf whose bond with its sharing partner is `bond`. The
/// bond is held fixed over the horizon: the search does not predict how sharing or
/// trading changes the relationship.
pub fn plan_bonded<P: NeedPolicy>(
    start: Status,
    was_interrupted: bool,
    means: impl Into<Means>,
    t: &Temperament,
    policy: &P,
    heuristic: impl Fn(&Status) -> f32,
    budget: &Budget,
) -> Plan {
    plan_with_chains(start, was_interrupted, means, &[], t, policy, heuristic, budget)
}

/// Like `plan_bonded`, but each of `chains` can also be taken as one expansion. A
/// chain adds no path the search lacks, so with enough budget the cost is the same;
/// with a small budget it reaches further.
#[allow(clippy::too_many_arguments)]
pub fn plan_with_chains<P: NeedPolicy>(
    start: Status,
    was_interrupted: bool,
    means: impl Into<Means>,
    chains: &[Chain],
    t: &Temperament,
    policy: &P,
    heuristic: impl Fn(&Status) -> f32,
    budget: &Budget,
) -> Plan {
    let no_bias = |_: &Status, _: Action| 0.0;
    plan_biased(start, was_interrupted, means, chains, no_bias, t, policy, heuristic, budget)
}

/// What a step costs once `bias` is added. Never negative, or the first full-length
/// path found might not be the cheapest.
fn edge_cost(step: f32, bias: f32) -> f32 {
    (step + bias).max(0.0)
}

/// Like `plan_with_chains`, with `bias(state_before, action)` added to each step's
/// cost.
#[allow(clippy::too_many_arguments)]
pub fn plan_biased<P: NeedPolicy>(
    start: Status,
    was_interrupted: bool,
    means: impl Into<Means>,
    chains: &[Chain],
    bias: impl Fn(&Status, Action) -> f32,
    t: &Temperament,
    policy: &P,
    heuristic: impl Fn(&Status) -> f32,
    budget: &Budget,
) -> Plan {
    let means = means.into();
    let mut arena = NodeArena::new();
    let root_interrupted = policy.interrupted(&start, t, was_interrupted);
    let root = arena.push(Node {
        status: start,
        parent: None,
        action: None,
        depth: 0,
        g: 0.0,
        interrupted: root_interrupted,
    });

    let mut heap = BinaryHeap::new();
    let mut seq = 0_u64;
    heap.push(Reverse(Entry { f: heuristic(&start), depth: 0, seq, id: root }));
    seq += 1;

    let mut best_g: HashMap<StateKey, f32> = HashMap::new();
    best_g.insert(key_of(0, &start, root_interrupted), 0.0);

    let mut expanded = 0;
    let mut best_partial = root;

    while let Some(Reverse(entry)) = heap.pop() {
        let node = arena[entry.id];
        if node.depth == budget.horizon {
            return finish(&arena, entry.id, expanded, true);
        }
        if expanded >= budget.max_expansions {
            break;
        }
        expanded += 1;

        for (action, after) in successors(node.status, node.interrupted, t, policy, means) {
            let g = node.g + edge_cost(policy.step_cost(&after, t), bias(&node.status, action));
            let interrupted = policy.interrupted(&after, t, node.interrupted);
            let depth = node.depth + 1;

            let key = key_of(depth, &after, interrupted);
            if best_g.get(&key).is_some_and(|&old| old <= g) {
                continue;
            }
            best_g.insert(key, g);

            let id = arena.push(Node {
                status: after,
                parent: Some(entry.id),
                action: Some(action),
                depth,
                g,
                interrupted,
            });
            let current = &arena[best_partial];
            if depth > current.depth || (depth == current.depth && g < current.g) {
                best_partial = id;
            }
            heap.push(Reverse(Entry { f: g + heuristic(&after), depth, seq, id }));
            seq += 1;
        }

        'chains: for chain in chains {
            if node.depth + chain.actions().len() > budget.horizon {
                continue;
            }
            let (mut id, mut at) = (entry.id, node);
            for &action in chain.actions() {
                // The same rules as single steps: possible, and allowed by the policy.
                let Some((_, after)) = successors(at.status, at.interrupted, t, policy, means)
                    .into_iter()
                    .find(|(a, _)| *a == action)
                else {
                    continue 'chains;
                };
                at = Node {
                    status: after,
                    parent: Some(id),
                    action: Some(action),
                    depth: at.depth + 1,
                    g: at.g + edge_cost(policy.step_cost(&after, t), bias(&at.status, action)),
                    interrupted: policy.interrupted(&after, t, at.interrupted),
                };
                id = arena.push(at);
            }
            let key = key_of(at.depth, &at.status, at.interrupted);
            if best_g.get(&key).is_some_and(|&old| old <= at.g) {
                continue;
            }
            best_g.insert(key, at.g);
            let current = &arena[best_partial];
            if at.depth > current.depth || (at.depth == current.depth && at.g < current.g) {
                best_partial = id;
            }
            let f = at.g + heuristic(&at.status);
            heap.push(Reverse(Entry { f, depth: at.depth, seq, id }));
            seq += 1;
        }
    }
    finish(&arena, best_partial, expanded, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::apply;
    use crate::temperament::{Interrupt, Weights};
    use crate::status::PerNeed;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    fn zero(_: &Status) -> f32 {
        0.0
    }

    fn budget(max_expansions: usize, horizon: usize) -> Budget {
        Budget { max_expansions, horizon }
    }

    const BIG: usize = 1_000_000;

    /// Healthy to desperate, poor to rich.
    fn samples() -> Vec<Status> {
        vec![
            Status::new(1.0, 1.0, 1.0, 1.0, 1.0, 0.0).unwrap(),
            Status::new(1.0, 0.0, 0.0, 0.0, 0.0, 0.0).unwrap(),
            Status::new(1.0, 0.3, 0.9, 0.5, 0.1, 15.0).unwrap(),
            Status::new(1.0, 0.6, 0.6, 0.6, 0.6, 1e6).unwrap(),
            Status::new(1.0, 0.1, 0.5, 0.4, 0.8, 100.0).unwrap(),
            Status::new(1.0, 0.5, 0.5, 0.5, 0.5, 9.999).unwrap(),
        ]
    }

    /// Exhaustive search over every action sequence, written independently of `plan`.
    fn brute<P: NeedPolicy>(
        status: Status,
        t: &Temperament,
        policy: &P,
        interrupted: bool,
        steps: usize,
    ) -> Option<f32> {
        if steps == 0 {
            return Some(0.0);
        }
        let mut best: Option<f32> = None;
        let any_allowed = Action::ALL.into_iter().any(|a| {
            apply(status, a).is_ok_and(|after| policy.allows(&status, &after, t, interrupted))
        });
        for a in Action::ALL {
            let Ok(after) = apply(status, a) else { continue };
            if any_allowed && !policy.allows(&status, &after, t, interrupted) {
                continue;
            }
            let next = policy.interrupted(&after, t, interrupted);
            let Some(rest) = brute(after, t, policy, next, steps - 1) else { continue };
            let c = policy.step_cost(&after, t) + rest;
            best = Some(best.map_or(c, |b| b.min(c)));
        }
        best
    }

    // ---- basic ----

    #[test]
    fn a_budget_of_zero_returns_an_empty_incomplete_plan() {
        let t = Temperament::default();
        let start = samples()[2];
        let p = plan(start, &t, &WeightedOnly, zero, &budget(0, 3));
        assert!(p.actions.is_empty());
        assert!(!p.complete);
        assert_eq!(p.expanded, 0);
        assert_eq!(p.final_status, start);
    }

    #[test]
    fn a_horizon_of_zero_is_complete_and_empty() {
        let t = Temperament::default();
        let p = plan(samples()[0], &t, &WeightedOnly, zero, &budget(10, 0));
        assert!(p.actions.is_empty() && p.complete && p.cost == 0.0);
    }

    #[test]
    fn expanded_never_exceeds_the_budget() {
        let t = Temperament::default();
        for start in samples() {
            for max in 0..60 {
                let p = plan(start, &t, &WeightedOnly, zero, &budget(max, 4));
                assert!(p.expanded <= max, "budget {max}: expanded {}", p.expanded);
            }
        }
    }

    #[test]
    fn a_starving_dwarf_with_money_picks_a_survival_action_first() {
        let t = Temperament::default();
        let starving = Status::new(1.0, 0.1, 1.0, 1.0, 1.0, 100.0).unwrap();
        let p = plan(starving, &t, &WeightedWithInterrupt, zero, &budget(BIG, 3));
        assert!(p.complete);
        let first = p.actions[0];
        assert!(
            matches!(first, Action::Forage | Action::Rest | Action::Trade),
            "{first:?}"
        );
    }

    #[test]
    fn a_well_off_dwarf_plans_no_needless_harm() {
        // 1e12 makes the surplus level exactly 1, so every need is met.
        let t = Temperament::default();
        let rich = Status::new(1.0, 1.0, 1.0, 1.0, 1.0, 1e12).unwrap();
        let p = plan(rich, &t, &WeightedOnly, zero, &budget(BIG, 3));
        assert!(p.complete);
        assert!(p.cost < 1e-6, "{p:?}");
        assert!(!p.actions.contains(&Action::BuildShelter), "{p:?}");
    }

    #[test]
    fn a_chain_reaches_full_length_on_a_budget_single_steps_cannot() {
        let t = Temperament::default();
        let mut chain = Chain::default();
        for a in [Action::Forage, Action::Forage, Action::Rest] {
            chain.push(a);
        }
        for start in samples() {
            let run = |chains: &[Chain], max| {
                plan_with_chains(start, false, 1.0, chains, &t, &WeightedOnly, zero, &budget(max, 3))
            };
            assert!(!run(&[], 1).complete);
            assert!(run(&[chain], BIG).complete);
            assert!(close(run(&[chain], BIG).cost, run(&[], BIG).cost), "{start:?}");
        }
    }

    #[test]
    fn a_bias_can_change_the_choice_and_costs_stay_non_negative() {
        let t = Temperament::default();
        let hurt = Status::new(1.0, 0.3, 1.0, 1.0, 1.0, 0.0).unwrap();
        let run = |bias: fn(&Status, Action) -> f32| {
            plan_biased(hurt, false, 1.0, &[], bias, &t, &WeightedOnly, zero, &budget(BIG, 1))
        };
        assert_eq!(run(|_, _| 0.0).actions, [Action::Forage]);
        let avoid = run(|_, a| if a == Action::Forage { 10.0 } else { 0.0 });
        assert_eq!(avoid.actions, [Action::Rest]);
        assert_eq!(run(|_, _| -100.0).cost, 0.0);
    }

    // ---- sweeps ----

    #[test]
    fn plans_match_brute_force_for_horizons_one_to_three() {
        let t = Temperament::default();
        for start in samples() {
            for horizon in 1..=3 {
                let want = brute(start, &t, &WeightedOnly, false, horizon);
                let got = plan(start, &t, &WeightedOnly, zero, &budget(BIG, horizon));
                match want {
                    Some(cost) => {
                        assert!(got.complete, "horizon {horizon}: {start:?}");
                        assert!(close(got.cost, cost), "horizon {horizon}: {} vs {cost}", got.cost);
                    }
                    None => assert!(!got.complete),
                }
            }
        }
    }

    #[test]
    fn plans_match_brute_force_under_the_interrupt_policy() {
        let t = Temperament::default();
        for start in samples() {
            for horizon in 1..=3 {
                let root = WeightedWithInterrupt.interrupted(&start, &t, false);
                let want = brute(start, &t, &WeightedWithInterrupt, root, horizon);
                let got = plan(start, &t, &WeightedWithInterrupt, zero, &budget(BIG, horizon));
                match want {
                    Some(cost) => {
                        assert!(got.complete, "horizon {horizon}: {start:?}");
                        assert!(close(got.cost, cost), "horizon {horizon}: {} vs {cost}", got.cost);
                    }
                    None => assert!(!got.complete, "horizon {horizon}: {start:?}"),
                }
            }
        }
    }

    #[test]
    fn replaying_the_plan_reproduces_its_final_status_and_cost() {
        let t = Temperament::default();
        for start in samples() {
            let p = plan(start, &t, &WeightedOnly, zero, &budget(BIG, 4));
            let mut status = start;
            let mut cost = 0.0;
            for a in &p.actions {
                status = apply(status, *a).expect("planned action must apply");
                cost += total_urgency(&status, &t);
            }
            assert_eq!(status, p.final_status);
            assert!(close(cost, p.cost), "{cost} vs {}", p.cost);
        }
    }

    #[test]
    fn a_bigger_budget_never_makes_a_plan_worse() {
        let t = Temperament::default();
        for start in samples() {
            let mut complete_cost: Option<f32> = None;
            for max in [0, 1, 2, 5, 10, 50, 200, 1000, BIG] {
                let p = plan(start, &t, &WeightedOnly, zero, &budget(max, 3));
                match (complete_cost, p.complete) {
                    (None, true) => complete_cost = Some(p.cost),
                    (Some(c), true) => assert!(close(c, p.cost), "budget {max}"),
                    (Some(_), false) => panic!("budget {max} lost a plan a smaller one found"),
                    (None, false) => {}
                }
            }
            assert!(complete_cost.is_some(), "{start:?} never completed");
        }
    }

    #[test]
    fn an_exhausted_budget_returns_a_valid_partial_plan() {
        let t = Temperament::default();
        let start = samples()[2];
        let p = plan(start, &t, &WeightedOnly, zero, &budget(3, 6));
        assert!(!p.complete);
        assert!(!p.actions.is_empty() && p.actions.len() < 6);
        let mut status = start;
        for a in &p.actions {
            status = apply(status, *a).unwrap();
        }
        assert_eq!(status, p.final_status);
    }

    #[test]
    fn the_same_inputs_give_the_same_plan() {
        let t = Temperament::default();
        for start in samples() {
            let a = plan(start, &t, &WeightedWithInterrupt, zero, &budget(500, 4));
            let b = plan(start, &t, &WeightedWithInterrupt, zero, &budget(500, 4));
            assert_eq!(a, b);
        }
    }

    #[test]
    fn unaffordable_actions_never_appear_in_a_plan() {
        let t = Temperament::default();
        let broke = Status::new(1.0, 0.4, 0.4, 0.4, 0.4, 0.0).unwrap();
        let p = plan(broke, &t, &WeightedOnly, zero, &budget(BIG, 3));
        for a in &p.actions {
            assert!(matches!(a, Action::Forage | Action::Rest), "{a:?}");
        }
    }

    #[test]
    fn a_need_with_weight_zero_does_not_change_the_plan() {
        // Standing has weight 0, so starts differing only in standing plan the same way.
        let weights = Weights::new(PerNeed::new([1.0, 0.7, 0.0, 0.3])).unwrap();
        let t = Temperament::new(weights, Interrupt::default(), 50.0).unwrap();
        let low = Status::new(1.0, 0.4, 0.8, 0.5, 0.1, 30.0).unwrap();
        let high = Status::new(1.0, 0.4, 0.8, 0.5, 0.9, 30.0).unwrap();
        let a = plan(low, &t, &WeightedOnly, zero, &budget(BIG, 3));
        let b = plan(high, &t, &WeightedOnly, zero, &budget(BIG, 3));
        assert_eq!(a.actions, b.actions);
        assert!(close(a.cost, b.cost));
    }

    #[test]
    fn a_broke_dwarf_with_failing_shelter_can_still_act() {
        // Shelter is the low half of survival and only BuildShelter raises it, which
        // costs money. The interrupt filter must not leave the dwarf with no actions.
        let t = Temperament::default();
        for shelter in [0.0, 0.1, 0.29, 0.5] {
            let start = Status::new(1.0, 0.8, shelter, 0.5, 0.5, 0.0).unwrap();
            let p = plan_from(start, true, &t, &WeightedWithInterrupt, zero, &budget(BIG, 3));
            assert!(p.complete, "shelter {shelter}");
            assert_eq!(p.actions.len(), 3, "shelter {shelter}");
        }
    }

    #[test]
    fn while_interrupted_the_first_step_raises_survival() {
        let t = Temperament::default();
        for step in 0..=6 {
            let vitality = step as f32 * 0.05; // deficits 1.0 down to 0.7
            let start = Status::new(1.0, vitality, 1.0, 0.6, 0.6, 100.0).unwrap();
            let p = plan(start, &t, &WeightedWithInterrupt, zero, &budget(BIG, 3));
            let first = apply(start, p.actions[0]).unwrap();
            let before = start.level(Need::Survival, &t).unwrap();
            let after = first.level(Need::Survival, &t).unwrap();
            assert!(after > before, "vitality {vitality}: {:?}", p.actions);
        }
    }
}
