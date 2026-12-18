# 1g Template: `graph.rs` and `planner.rs`

`#template` · previous [1c](1c-action.md) · [Phase 1](1-phase-cpu.md) · milestone 1.2

The signatures are suggestions. You have the final say.

A budgeted search over the states that [1c](1c-action.md)'s `apply` can reach,
costed with [1b](1b-priority.md)'s urgencies. It plans for one dwarf, alone. Other
dwarves, framing and a learned heuristic come later and plug into the hooks marked
below.

## The problem as a search

The world has no goal state, so plain A\* needs a definition of "done":

| Piece | Choice | Why |
|---|---|---|
| Node | A `Status`, plus how it was reached | `Status` is `Copy`, so nodes are small |
| Edge | One `Action`, applied with `apply` | Impossible actions (`Err`) are skipped |
| Edge cost | Total weighted urgency of the state after the step | Never negative, which A\* needs. `score` can be negative |
| Goal | A path of exactly `horizon` steps | Every path has the same length, so costs compare fairly |
| Path cost `g` | Sum of edge costs | Discomfort endured along the way, not only at the end |
| Heuristic `h` | 0 to start | Admissible, so the first goal found is optimal. A learned `h` plugs in here (milestone 1.8) |

With `h = 0` this is uniform-cost search with a budget. That is fine: it gives you a
correct baseline to measure the learned heuristic against.

## Outline: `graph.rs`

```rust
//! @file graph.rs
//! @brief Search nodes stored in an arena. No planning logic.

/// @brief Index of a node inside a `NodeArena`.
/// Hint: a newtype over u32, derive Clone, Copy, Debug, PartialEq, Eq.
pub struct NodeId(/* u32 */);

/// @brief One state reached during search.
/// Fields: status, parent (Option<NodeId>), action (Option<Action>, None at the root),
/// depth, g (cost so far), interrupted (the survival interrupt as of this node).
/// Hint: the interrupt is state passed along, not stored in the dwarf (see 1b).
pub struct Node { /* ... */ }

/// @brief Owns every node of one search.
/// Hint: a Vec<Node> and NodeId as the index. Parents are indices, not references,
/// so there are no lifetimes and no Rc<RefCell<..>>. This is the ownership lesson:
/// try the reference version first and read the borrow checker's complaint.
pub struct NodeArena { /* Vec<Node> */ }

/// @brief Add a node and get its id.
pub fn push(&mut self, node: Node) -> NodeId;

/// @brief Read a node. Hint: implement Index<NodeId>, as you did for PerNeed.
impl std::ops::Index<NodeId> for NodeArena { /* ... */ }

/// @brief The actions from the root to this node, in order.
/// Hint: walk the parents from the node back to the root, then reverse.
pub fn path_to(&self, id: NodeId) -> Vec<Action>;
```

## Outline: `planner.rs`

```rust
//! @file planner.rs
//! @brief Budgeted best-first search for the action sequence with the lowest cost.

/// @brief How much search is allowed.
/// Fields: max_expansions (hard cap on nodes expanded), horizon (path length).
pub struct Budget { /* ... */ }

/// @brief The need policy from the research direction, as a trait. Swappable.
/// Hint: three methods, each taking the dwarf's Temperament.
/// - `step_cost(&self, after: &Status, t: &Temperament) -> f32`
/// - `allows(&self, before: &Status, after: &Status, t: &Temperament, interrupted: bool) -> bool`
/// - `interrupted(&self, status: &Status, t: &Temperament, was_active: bool) -> bool`
pub trait NeedPolicy { /* ... */ }

/// @brief Weighted urgency only. Never interrupts, allows every action.
pub struct WeightedOnly;

/// @brief Weighted urgency plus the survival interrupt from 1b.
/// While interrupted, `allows` only lets through actions that raise the survival level
/// (compare `level(after, Survival)` with `level(before, Survival)`).
pub struct WeightedWithInterrupt;

// Later (not now): StrictLayers. Its cost is lexicographic by tier, which does not fit
// a single f32. Revisit after the other two work.

/// @brief The result of a search.
/// Fields: actions (Vec<Action>), cost (f32), final_status (Status), expanded (usize),
/// complete (bool: false when the budget ran out before any full-length path).
pub struct Plan { /* ... */ }

/// @brief Find the cheapest action sequence of `budget.horizon` steps.
/// @param start The dwarf's state now.
/// @param t Fixed traits: weights, interrupt thresholds, halfmark.
/// @param policy Supplies edge costs and which actions are allowed.
/// @param heuristic Lower bound on the cost still to come from a state. `|_| 0.0` to
///   start. This is the hook for the JEPA latent distance in milestone 1.8.
/// @param budget Expansion cap and horizon.
/// @return The cheapest full-length plan found. If the budget runs out first, the
///   best partial plan, with `complete = false` (anytime behaviour).
/// Hints:
/// - `std::collections::BinaryHeap` needs `Ord`, and `f32` has none (the question from
///   1a). Wrap f32 in a small struct that orders with `f32::total_cmp`, and wrap it
///   in `Reverse` to get a min-heap.
/// - Static dispatch: `fn plan<P: NeedPolicy>(.., policy: &P, heuristic: impl Fn(&Status) -> f32, ..)`.
///   `&dyn NeedPolicy` also works; the questions below ask when you would pick which.
/// - Break ties by (f, depth, action index), so equal inputs give equal plans.
/// - Skip duplicates: two nodes at the same depth with nearly equal states keep only
///   the cheaper. `f32` cannot be hashed, so round each field (for example to 1/100)
///   into a key of integers.
pub fn plan<P: NeedPolicy>(
    start: Status,
    t: &Temperament,
    policy: &P,
    heuristic: impl Fn(&Status) -> f32,
    budget: &Budget,
) -> Plan;
```

## Needed from earlier files first

- `priority.rs`: the total weighted urgency of a state, for example
  `urgencies(status, t).iter().sum()`. One line; name it as you like.
- `action.rs`: nothing more. `Action::ALL`, `apply` and `ActionError` are enough.

## Basic tests (yours)

- A budget of 0 expansions returns an empty plan with `complete = false`.
- `expanded` never exceeds `max_expansions`.
- A starving dwarf with money still chooses a survival action first, under
  `WeightedWithInterrupt`.
- A dwarf that is already well-off plans actions that keep it so (no needless harm).

## Repetitive tests (Claude writes these)

- With `h = 0`, a large budget and horizon 1 to 3, the plan's cost equals the best of
  every action sequence tried by brute force (5, 25 and 125 sequences).
- Replaying `plan.actions` through `apply` from `start` reproduces `final_status`,
  and the summed edge costs equal `plan.cost`.
- A bigger budget never gives a higher cost.
- Two runs with the same inputs give the same plan.
- Actions that fail (a broke dwarf and `Trade`) never appear in a plan.
- A need with weight 0 does not change which plan is chosen.
- A heuristic that returns the true remaining cost (from brute force) expands no more
  nodes than `|_| 0.0` does, and finds the same cost.
- While interrupted, every first step raises survival, across a sweep of statuses.

## Order to write it

1. `NodeId`, `Node` and `NodeArena`, with `path_to`.
2. `NeedPolicy` and `WeightedOnly`.
3. `plan` with `h = 0`, no duplicate skipping, and the budget cap.
4. Add the tie-break rule, then the duplicate skipping.
5. `WeightedWithInterrupt`.
6. The anytime result for an exhausted budget.

## Questions to think about

- Why is `h = 0` safe, and what must be true of a learned heuristic for the first
  goal found to still be optimal? (Hint: a neural network gives no guarantee. What do
  you give up, and what do you measure instead?)
- Static dispatch (`P: NeedPolicy`) or `&dyn NeedPolicy`? One makes a separate copy of
  `plan` per policy; the other looks the method up at run time. Which suits
  swapping policies in one experiment, and which suits a GPU later?
- The edge cost counts urgency after each step. What changes if it counted only the
  final state? Which actions get preferred?
- Why store parents as indices into a `Vec` rather than as references?
- A fixed horizon avoids defining a goal. When would you want a real goal state
  (for example "survival urgency below 0.1") instead?
