use crate::belief::{likelihood, Archetype, Belief};
use crate::framing::{Relation, Signal};
use crate::controller::{Controller, NoController};
use crate::framing::Frame;
use crate::planner::{plan_biased, Budget, NeedPolicy};
use crate::predictor::{Predictor, RulebookPredictor};
use crate::scratchpad::{delta, surprise, Chain, Context, Params, Scratchpad, SLOTS};
use crate::action::{apply_with, Action, Means, EFFECTS};
use crate::object::{Kind, Objects};
use crate::market::{Deal, Good, Market, Noticeboard, PRICE};
use crate::priority::total_urgency;
use crate::somatic::{damage, Somatic, STARVING};
use crate::rng::Rng;
use crate::status::{EmbodiedState, Status};
use crate::temperament::Temperament;
use crate::trace::{write_header, SignalRow, TraceRow};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::io::{self, Write};

/// One simulated dwarf: its state, its fixed traits, and the interrupt it carries
/// from tick to tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dwarf {
    pub status: Status,
    pub temperament: Temperament,
    pub interrupted: bool,
    pub alive: bool,
}

/// Why a dwarf died.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    Starvation,
    Exposure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Death {
    pub agent: usize,
    pub cause: Cause,
}

/// A shared source of food that can run out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatchRule {
    pub capacity: u32,
    pub regrow: u32,
}

/// A scripted signal from one dwarf to another, sent at the start of `tick`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub tick: u64,
    pub from: usize,
    pub to: usize,
    pub signal: Signal,
}

/// A dwarf with a hidden true type, sending `to` one signal per tick drawn from
/// that type's likelihoods. This is the ground truth a belief is scored against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Source {
    pub from: usize,
    pub to: usize,
    pub kind: Archetype,
}

/// Parts of the world that can be switched on. All off by default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rules {
    /// A noticeboard; coins go to other dwarves instead of vanishing.
    pub market: bool,
    /// Poor shelter drains vitality faster. The planner does not foresee it.
    pub exposure: bool,
    /// Stress builds up and changes how a dwarf decides.
    pub stress: bool,
    /// A tighter limit on planning than the world's budget.
    pub expansion_cap: Option<usize>,
    /// Foraging draws on one shared patch. Without it food is unlimited.
    pub patch: Option<PatchRule>,
    /// Nobody dies.
    pub immortal: bool,
}

impl Rules {
    pub const NONE: Rules = Rules {
        market: false,
        exposure: false,
        stress: false,
        expansion_cap: None,
        patch: None,
        immortal: false,
    };
}

/// What a dwarf is good at. Only the market uses it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skills {
    /// Multiplier on the vitality foraging gives.
    pub forage: f32,
    /// Meals left over to sell after each forage.
    pub catch: u32,
    /// Multiplier on self-built shelter. Above 1, the dwarf also sells repairs.
    pub build: f32,
}

impl Skills {
    pub const PLAIN: Skills = Skills {
        forage: 1.0,
        catch: 0,
        build: 1.0,
    };
}

/// What one dwarf holds about one other. `belief` changes only when the other
/// signals to this dwarf.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Link {
    pub relation: Relation,
    pub belief: Belief,
}

/// The signal an action sends to another dwarf, if any.
fn signal_of(action: Action) -> Option<Signal> {
    match action {
        Action::ShareSurplus => Some(Signal::ShareSurplus),
        Action::Trade => Some(Signal::QuotePrice),
        Action::Forage | Action::Rest | Action::BuildShelter => None,
    }
}

/// Per-tick loss of each embodied state is `BASE + SPREAD * u`, with u from the
/// dwarf's own random stream. Placeholder numbers: tune them here.
const DECAY: [(EmbodiedState, f32, f32); 4] = [
    (EmbodiedState::Satiety, 0.03, 0.04),
    (EmbodiedState::ShelterSecurity, 0.005, 0.01),
    (EmbodiedState::KinshipBelonging, 0.01, 0.02),
    (EmbodiedState::ReciprocityStanding, 0.005, 0.01),
];

/// `status` after an average tick of decay.
pub fn expected_decay(status: Status) -> Status {
    Status::from_fn(|state| {
        let loss = DECAY
            .iter()
            .find(|(s, _, _)| *s == state)
            .map_or(0.0, |(_, base, spread)| base + spread / 2.0);
        status.get(state) - loss
    })
}

fn decay(status: Status, rng: &mut Rng) -> Status {
    let losses = DECAY.map(|(state, base, spread)| (state, base + spread * rng.next_f32()));
    Status::from_fn(|state| {
        let loss = losses
            .iter()
            .find(|(s, _)| *s == state)
            .map_or(0.0, |(_, l)| *l);
        status.get(state) - loss
    })
}

/// `status` with one state changed by `by`.
fn nudged(status: Status, which: EmbodiedState, by: f32) -> Status {
    Status::from_fn(|state| {
        if state == which {
            status.get(state) + by
        } else {
            status.get(state)
        }
    })
}

/// A set of dwarves advanced one tick at a time, all with the same need policy and
/// search budget. Fully determined by its seed and the dwarves added.
#[derive(Clone)]
pub struct World<P: NeedPolicy> {
    seed: u64,
    tick: u64,
    policy: P,
    budget: Budget,
    dwarves: Vec<Dwarf>,
    rngs: Vec<Rng>,
    /// Keyed by (holder, other). Ordered, so iteration is deterministic.
    links: BTreeMap<(usize, usize), Link>,
    script: Vec<Event>,
    sources: Vec<Source>,
    source_rng: Rng,
    signals: Vec<SignalRow>,
    framing_enabled: bool,
    pads: Vec<Scratchpad<SLOTS>>,
    recent: Vec<Chain>,
    pad_params: Params,
    pad_enabled: bool,
    /// Shared, not copied, when the world is cloned.
    controller: Rc<dyn Controller>,
    /// An agent and the action it must take on the next tick.
    forced: Option<(usize, Action)>,
    bias_limit: f32,
    explore: f32,
    /// Separate streams, so exploring does not disturb decay.
    explore_rngs: Vec<Rng>,
    changed: usize,
    frames_seen: Vec<Frame>,
    rules: Rules,
    skills: Vec<Skills>,
    somatics: Vec<Somatic>,
    board: Noticeboard,
    deals: Vec<Deal>,
    objects: Objects,
    deaths: Vec<Death>,
}

impl<P: NeedPolicy> World<P> {
    pub fn new(seed: u64, policy: P, budget: Budget) -> Self {
        Self {
            seed,
            tick: 0,
            policy,
            budget,
            dwarves: Vec::new(),
            rngs: Vec::new(),
            links: BTreeMap::new(),
            script: Vec::new(),
            sources: Vec::new(),
            source_rng: Rng::for_stream(seed, 1 << 62),
            signals: Vec::new(),
            framing_enabled: true,
            pads: Vec::new(),
            recent: Vec::new(),
            pad_params: Params::default(),
            pad_enabled: true,
            controller: Rc::new(NoController),
            forced: None,
            bias_limit: 0.0,
            explore: 0.0,
            explore_rngs: Vec::new(),
            changed: 0,
            frames_seen: Vec::new(),
            rules: Rules::NONE,
            skills: Vec::new(),
            somatics: Vec::new(),
            board: Noticeboard::default(),
            deals: Vec::new(),
            objects: Objects::default(),
            deaths: Vec::new(),
        }
    }

    /// Add a dwarf and return its agent id. Its random stream depends only on the seed
    /// and this id.
    pub fn add_dwarf(&mut self, status: Status, temperament: Temperament) -> usize {
        let id = self.dwarves.len();
        self.dwarves.push(Dwarf {
            status,
            temperament,
            interrupted: false,
            alive: true,
        });
        let condition = status.get(EmbodiedState::ShelterSecurity);
        self.objects.add(Kind::House { condition }, Some(id));
        self.rngs.push(Rng::for_stream(self.seed, id as u64));
        self.pads.push(Scratchpad::default());
        self.recent.push(Chain::default());
        self.explore_rngs.push(Rng::for_stream(self.seed, u64::MAX - id as u64));
        self.frames_seen.push(Frame::default());
        self.skills.push(Skills::PLAIN);
        self.somatics.push(Somatic::default());
        id
    }

    /// Add a scripted signal. Both ids must be dwarves in this world and differ.
    pub fn schedule(&mut self, event: Event) {
        let n = self.dwarves.len();
        assert!(event.from < n && event.to < n && event.from != event.to, "{event:?}");
        self.script.push(event);
    }

    /// Add a hidden-type sender. Both ids must be dwarves in this world and differ.
    pub fn add_source(&mut self, source: Source) {
        let n = self.dwarves.len();
        assert!(source.from < n && source.to < n && source.from != source.to, "{source:?}");
        self.sources.push(source);
    }

    /// Every (holder, other, link) formed so far, in id order.
    pub fn links(&self) -> impl Iterator<Item = (usize, usize, Link)> + '_ {
        self.links.iter().map(|(&(a, b), &link)| (a, b, link))
    }

    /// One signal from each source, using the likelihoods for the frame the
    /// receiver is in now, so the receiver's model of the type is the true one.
    fn draw_from_sources(&mut self) {
        for i in 0..self.sources.len() {
            let Source { from, to, kind } = self.sources[i];
            let frame = self.link(to, from).relation.frame;
            let mut left = self.source_rng.next_f32();
            let signal = Signal::ALL
                .into_iter()
                .find(|&s| {
                    left -= likelihood(s, kind, frame);
                    left < 0.0
                })
                .unwrap_or(Signal::Leave);
            self.send(from, to, signal);
        }
    }

    /// Turn framing off to measure what it contributes.
    pub fn set_framing(&mut self, enabled: bool) {
        self.framing_enabled = enabled;
    }

    /// Add `controller`'s bias, clamped to `limit` either way, to each step's cost.
    /// A limit of 0 is the same as no controller.
    pub fn set_controller(&mut self, controller: Rc<dyn Controller>, limit: f32) {
        self.controller = controller;
        self.bias_limit = limit.max(0.0);
    }

    /// Share of decisions taken at random among the allowed actions, to gather
    /// data.
    pub fn set_exploration(&mut self, share: f32) {
        self.explore = share;
    }

    /// Set what is switched on. A patch is created, full, the first time.
    pub fn set_rules(&mut self, rules: Rules) {
        self.rules = rules;
        if let Some(PatchRule { capacity, regrow }) = rules.patch
            && self.objects.patch_stock().is_none()
        {
            self.objects.add(
                Kind::Patch {
                    stock: capacity,
                    capacity,
                    regrow,
                },
                None,
            );
        }
    }

    pub fn objects(&self) -> &Objects {
        &self.objects
    }

    /// Who died during the last tick.
    pub fn deaths(&self) -> &[Death] {
        &self.deaths
    }

    /// Age the objects, and let the living move into better houses left empty.
    fn settle_objects(&mut self) {
        for owner in self.objects.weather() {
            self.board.withdraw(owner, Good::Meal, 1);
        }
        for agent in 0..self.dwarves.len() {
            if !self.dwarves[agent].alive {
                continue;
            }
            let mine = self.dwarves[agent].status.get(EmbodiedState::ShelterSecurity);
            let better = self.objects.iter().find_map(|o| match o.kind {
                Kind::House { condition } if o.owner.is_none() && condition > mine => {
                    Some((o.id, condition))
                }
                _ => None,
            });
            let Some((id, condition)) = better else {
                continue;
            };
            for o in self.objects.iter_mut() {
                if o.owner == Some(agent) && matches!(o.kind, Kind::House { .. }) {
                    o.owner = None;
                }
            }
            if let Some(house) = self.objects.get_mut(id) {
                house.owner = Some(agent);
            }
            self.dwarves[agent].status = nudged(
                self.dwarves[agent].status,
                EmbodiedState::ShelterSecurity,
                condition - mine,
            );
        }
    }

    /// Whom `agent` would signal on tick `now`: it takes turns through the living
    /// others. No random draw, so the decay streams are unaffected.
    fn target(&self, agent: usize, now: u64) -> Option<usize> {
        let count = self.dwarves.len();
        let others = count.checked_sub(1).filter(|&n| n > 0)?;
        let first = (now % others as u64) as usize;
        (0..others)
            .map(|k| (agent + 1 + (first + k) % others) % count)
            .find(|&other| self.dwarves[other].alive)
    }

    /// Pass on what the dead held: to whoever they trusted most, else the first
    /// living dwarf. Their house is left empty.
    fn settle_estate(&mut self, dead: usize) {
        let trust = |other: usize| self.link(dead, other).relation.trust.get();
        let heir = (0..self.dwarves.len())
            .filter(|&a| self.dwarves[a].alive)
            .max_by(|&a, &b| trust(a).total_cmp(&trust(b)).then(b.cmp(&a)));
        let coins = self.dwarves[dead].status.get(EmbodiedState::LiquidCurrency);
        let meals = self.objects.meals(dead);
        self.board.withdraw(dead, Good::Meal, meals);
        self.board.withdraw(dead, Good::Repair, u32::MAX);
        for o in self.objects.iter_mut() {
            if o.owner == Some(dead) {
                o.owner = match o.kind {
                    Kind::Meal { .. } => heir,
                    _ => None,
                };
            }
        }
        let mut kept = coins;
        if let Some(heir) = heir {
            let status = self.dwarves[heir].status;
            self.dwarves[heir].status = nudged(status, EmbodiedState::LiquidCurrency, coins);
            kept = 0.0;
            if meals > 0 {
                let _ = self.board.post(heir, Good::Meal, meals, PRICE);
            }
        }
        self.dwarves[dead].status = Status::from_fn(|state| match state {
            EmbodiedState::LiquidCurrency => kept,
            _ => 0.0,
        });
    }

    pub fn rules(&self) -> Rules {
        self.rules
    }

    pub fn set_skills(&mut self, agent: usize, skills: Skills) {
        self.skills[agent] = skills;
    }

    pub fn stress(&self, agent: usize) -> f32 {
        self.somatics[agent].stress()
    }

    /// Meals `agent` has for sale.
    pub fn food(&self, agent: usize) -> u32 {
        self.board.stock(agent, Good::Meal)
    }

    /// The deals made during the last tick.
    pub fn deals(&self) -> &[Deal] {
        &self.deals
    }

    fn means(&self, agent: usize, bond: f32) -> Means {
        let skills = self.skills[agent];
        let on_offer = |good| self.board.best(agent, good, |_| 0.0).is_some();
        Means {
            bond,
            market: self.rules.market,
            forage: skills.forage,
            build: skills.build,
            meal: self.rules.market && on_offer(Good::Meal),
            repair: self.rules.market && on_offer(Good::Repair),
            barren: self.objects.patch_stock() == Some(0),
        }
    }

    /// Buy one `good` from whoever `buyer` trusts most. Returns the seller.
    fn buy(&mut self, buyer: usize, good: Good) -> Option<usize> {
        let links = &self.links;
        let id = self.board.best(buyer, good, |seller| {
            links
                .get(&(buyer, seller))
                .map_or(0.0, |link| link.relation.trust.get())
        })?;
        let deal = self.board.take(buyer, id).ok()?;
        if good == Good::Meal {
            self.objects.take_meal(deal.seller);
        }
        self.deals.push(deal);
        Some(deal.seller)
    }

    /// Make `agent` take `action` on the next tick, whatever it planned. An
    /// impossible action does nothing.
    pub fn force(&mut self, agent: usize, action: Action) {
        self.forced = Some((agent, action));
    }

    /// The actions `agent` could take now and the policy allows.
    pub fn options(&self, agent: usize) -> Vec<Action> {
        let d = &self.dwarves[agent];
        if !d.alive {
            return Vec::new();
        }
        let interrupted = self.policy.interrupted(&d.status, &d.temperament, d.interrupted);
        Action::ALL
            .into_iter()
            .filter(|&a| {
                apply_with(d.status, a, self.means(agent, 1.0)).is_ok_and(|after| {
                    self.policy
                        .allows(&d.status, &after, &d.temperament, interrupted)
                })
            })
            .collect()
    }

    /// Decisions so far where the bias changed the planner's choice.
    pub fn changed_choices(&self) -> usize {
        self.changed
    }

    /// The frame `agent` had towards its partner at its last decision.
    pub fn frame_seen(&self, agent: usize) -> Frame {
        self.frames_seen[agent]
    }

    /// Turn the scratchpads off to measure what they contribute.
    pub fn set_scratchpad(&mut self, enabled: bool) {
        self.pad_enabled = enabled;
    }

    pub fn scratchpad(&self, agent: usize) -> &Scratchpad<SLOTS> {
        &self.pads[agent]
    }

    /// What `holder` holds about `other`; the default if they never interacted.
    pub fn link(&self, holder: usize, other: usize) -> Link {
        self.links.get(&(holder, other)).copied().unwrap_or_default()
    }

    /// The signals sent during the last tick, in the order they were sent.
    pub fn signals(&self) -> &[SignalRow] {
        &self.signals
    }

    /// The receiver updates its belief (using the frame from before the signal) and
    /// its relation; the sender updates its relation.
    fn send(&mut self, from: usize, to: usize, signal: Signal) {
        if !self.dwarves[from].alive || !self.dwarves[to].alive {
            return;
        }
        let enabled = self.framing_enabled;

        let receiver = self.links.entry((to, from)).or_default();
        receiver.belief = receiver.belief.update(signal, receiver.relation.frame);
        receiver.relation = receiver.relation.observe(signal, enabled);
        let receiver = *receiver;

        let sender = self.links.entry((from, to)).or_default();
        sender.relation = sender.relation.observe(signal, enabled);
        let sender = sender.relation;

        self.signals.push(SignalRow {
            seed: self.seed,
            tick: self.tick,
            from,
            to,
            signal,
            sender,
            receiver: receiver.relation,
            belief: receiver.belief,
        });
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn dwarves(&self) -> &[Dwarf] {
        &self.dwarves
    }

    pub fn tick_count(&self) -> u64 {
        self.tick
    }

    /// Advance one tick. Each dwarf plans from its state, takes the first action of
    /// the plan, then loses a little of each need. One row per dwarf is returned.
    pub fn tick(&mut self) -> Vec<TraceRow> {
        let mut rows = Vec::with_capacity(self.dwarves.len());
        self.signals.clear();
        let now = self.tick;
        self.deaths.clear();
        self.settle_objects();
        let due: Vec<Event> = self.script.iter().copied().filter(|e| e.tick == now).collect();
        for e in due {
            self.send(e.from, e.to, e.signal);
        }
        self.draw_from_sources();
        let count = self.dwarves.len();
        let mut sent = Vec::new();
        self.deals.clear();
        let mut payments = Vec::new();
        if self.rules.market {
            for (seller, skills) in self.skills.iter().enumerate() {
                if self.dwarves[seller].alive
                    && skills.build > 1.0
                    && self.board.stock(seller, Good::Repair) == 0
                {
                    // One job at a time; cannot fail with a quantity of 1.
                    let _ = self.board.post(seller, Good::Repair, 1, PRICE);
                }
            }
        }
        for agent in 0..count {
            let mut dwarf = self.dwarves[agent];
            if !dwarf.alive {
                rows.push(TraceRow {
                    seed: self.seed,
                    tick: now,
                    agent,
                    status: dwarf.status,
                    interrupted: false,
                    action: None,
                    plan_cost: 0.0,
                    expanded: 0,
                    complete: false,
                    alive: false,
                });
                continue;
            }
            // A starving dwarf eats from its own store before anything else.
            if dwarf.status.get(EmbodiedState::Satiety) < STARVING && self.objects.take_meal(agent)
            {
                self.board.withdraw(agent, Good::Meal, 1);
                dwarf.status = nudged(dwarf.status, EmbodiedState::Satiety, 0.3);
            }
            let target = self.target(agent, now);
            let bond = target.map_or(1.0, |other| {
                self.links
                    .get(&(agent, other))
                    .map_or(1.0, |link| link.relation.bond())
            });
            let frame = target.map_or_else(Default::default, |other| {
                self.links
                    .get(&(agent, other))
                    .map_or_else(Default::default, |link| link.relation.frame)
            });
            let means = self.means(agent, bond);
            let somatic = self.somatics[agent];
            let temperament = if self.rules.stress {
                somatic.temperament(&dwarf.temperament)
            } else {
                dwarf.temperament
            };
            let mut budget = self.budget;
            if let Some(cap) = self.rules.expansion_cap {
                budget.max_expansions = budget.max_expansions.min(cap);
            }
            if self.rules.stress {
                budget.max_expansions = somatic.budget(budget.max_expansions);
            }
            let pad = &mut self.pads[agent];
            pad.decay(&self.pad_params);
            let chains = pad.crystallised(&self.pad_params);
            self.frames_seen[agent] = frame;
            let limit = self.bias_limit;
            let controller = &self.controller;
            let plan_with = |limit: f32| {
                plan_biased(
                    dwarf.status,
                    dwarf.interrupted,
                    means,
                    &chains,
                    |status, action| {
                        if limit > 0.0 {
                            controller.bias(status, frame, action).clamp(-limit, limit)
                        } else {
                            0.0
                        }
                    },
                    &temperament,
                    &self.policy,
                    |_| 0.0,
                    &budget,
                )
            };
            let plan = plan_with(limit);
            if limit > 0.0 && plan_with(0.0).actions.first() != plan.actions.first() {
                self.changed += 1;
            }
            dwarf.interrupted =
                self.policy.interrupted(&dwarf.status, &temperament, dwarf.interrupted);
            let mut action = plan.actions.first().copied();
            let explorer = &mut self.explore_rngs[agent];
            if self.explore > 0.0 && explorer.next_f32() < self.explore {
                let choices: Vec<Action> = Action::ALL
                    .into_iter()
                    .filter(|&a| {
                        apply_with(dwarf.status, a, means).is_ok_and(|after| {
                            self.policy.allows(
                                &dwarf.status,
                                &after,
                                &temperament,
                                dwarf.interrupted,
                            )
                        })
                    })
                    .collect();
                if !choices.is_empty() {
                    let pick = explorer.next_u64() % choices.len() as u64;
                    action = Some(choices[pick as usize]);
                }
            }
            if let Some((forced_agent, forced)) = self.forced
                && forced_agent == agent
            {
                action = Some(forced);
            }
            rows.push(TraceRow {
                seed: self.seed,
                tick: self.tick,
                agent,
                status: dwarf.status,
                interrupted: dwarf.interrupted,
                action,
                plan_cost: plan.cost,
                expanded: plan.expanded,
                complete: plan.complete,
                alive: true,
            });
            let before = dwarf.status;
            let mut acted = None;
            if let Some((done, next)) =
                action.and_then(|a| apply_with(dwarf.status, a, means).ok().map(|s| (a, s)))
            {
                dwarf.status = next;
                acted = Some(done);
                let mut to = target;
                let mut signal = signal_of(done);
                let mut got = 1;
                if done == Action::Forage {
                    let catch = if self.rules.market {
                        self.skills[agent].catch
                    } else {
                        0
                    };
                    // One unit is eaten on the spot; the rest is stored to sell.
                    got = self.objects.harvest(1 + catch);
                }
                if done == Action::Trade && !self.rules.market {
                    self.objects.harvest(1);
                }
                if self.rules.market {
                    match done {
                        Action::Forage => {
                            let spare = got.saturating_sub(1);
                            if spare > 0 {
                                for _ in 0..spare {
                                    self.objects.add(Kind::Meal { age: 0 }, Some(agent));
                                }
                                let _ = self.board.post(agent, Good::Meal, spare, PRICE);
                            }
                        }
                        Action::Trade => {
                            to = self.buy(agent, Good::Meal);
                            payments.extend(to.map(|seller| (seller, PRICE as f32)));
                        }
                        Action::BuildShelter if means.hires(&before) => {
                            to = self.buy(agent, Good::Repair);
                            payments.extend(to.map(|seller| (seller, PRICE as f32)));
                            signal = Some(Signal::QuotePrice);
                        }
                        Action::ShareSurplus => {
                            let gift = -EFFECTS[done].currency;
                            payments.extend(to.map(|other| (other, gift)));
                        }
                        Action::BuildShelter | Action::Rest => {}
                    }
                }
                if let (Some(signal), Some(other)) = (signal, to) {
                    sent.push((agent, other, signal));
                }
            }
            dwarf.status = decay(dwarf.status, &mut self.rngs[agent]);
            let satiety = dwarf.status.get(EmbodiedState::Satiety);
            let shelter = dwarf.status.get(EmbodiedState::ShelterSecurity);
            let hurt = damage(satiety, shelter, self.rules.exposure);
            dwarf.status = nudged(dwarf.status, EmbodiedState::Health, -hurt);
            if !self.rules.immortal && dwarf.status.get(EmbodiedState::Health) <= 0.0 {
                dwarf.alive = false;
                let cause = if satiety < STARVING {
                    Cause::Starvation
                } else {
                    Cause::Exposure
                };
                self.deaths.push(Death { agent, cause });
            }
            if self.rules.stress {
                let urgency = total_urgency(&dwarf.status, &dwarf.temperament);
                let expected = acted
                    .and_then(|done| RulebookPredictor.predict(before, done))
                    .map_or(urgency, |e| total_urgency(&e, &dwarf.temperament));
                self.somatics[agent] = somatic.update(urgency, (urgency - expected).max(0.0));
            }
            if let Some(done) = acted
                && self.pad_enabled
                && let Some(expected) = RulebookPredictor.predict(before, done)
            {
                self.recent[agent].push(done);
                self.pads[agent].observe(
                    Context::of(&before, frame),
                    self.recent[agent],
                    delta(&before, &dwarf.status),
                    surprise(&expected, &dwarf.status),
                    now,
                    &self.pad_params,
                );
            }
            self.dwarves[agent] = dwarf;
        }
        // Paid after everyone has acted, so coins arrive for the next tick.
        for (to, coins) in payments {
            let status = self.dwarves[to].status;
            self.dwarves[to].status = nudged(status, EmbodiedState::LiquidCurrency, coins);
        }
        for i in 0..self.deaths.len() {
            self.settle_estate(self.deaths[i].agent);
        }
        // Keep the owned house in step with what its dwarf experiences.
        for o in self.objects.iter_mut() {
            if let (Kind::House { condition }, Some(owner)) = (&mut o.kind, o.owner) {
                *condition = self.dwarves[owner].status.get(EmbodiedState::ShelterSecurity);
            }
        }
        self.forced = None;
        for (from, to, signal) in sent {
            self.send(from, to, signal);
        }
        self.tick += 1;
        rows
    }

    /// Run `ticks` ticks, writing every signal as CSV.
    pub fn run_social(&mut self, ticks: u64, out: &mut impl Write) -> io::Result<()> {
        writeln!(out, "{}", SignalRow::HEADER)?;
        for _ in 0..ticks {
            self.tick();
            for row in &self.signals {
                row.write_csv(out)?;
            }
        }
        Ok(())
    }

    /// Run `ticks` ticks, writing the header and every row as CSV.
    pub fn run(&mut self, ticks: u64, out: &mut impl Write) -> io::Result<()> {
        write_header(out)?;
        for _ in 0..ticks {
            for row in self.tick() {
                row.write_csv(out)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::action::Action;
    use crate::planner::{WeightedOnly, WeightedWithInterrupt};
    use crate::trace::HEADER;

    const BUDGET: Budget = Budget { max_expansions: 2000, horizon: 3 };

    fn starving_with_money() -> Status {
        Status::new(1.0, 0.15, 0.9, 0.8, 0.8, 100.0).unwrap()
    }

    fn healthy() -> Status {
        Status::new(1.0, 0.9, 0.9, 0.9, 0.9, 30.0).unwrap()
    }

    fn world(seed: u64) -> World<WeightedWithInterrupt> {
        let mut w = World::new(seed, WeightedWithInterrupt, BUDGET);
        w.add_dwarf(starving_with_money(), Temperament::default());
        w.add_dwarf(healthy(), Temperament::default());
        w
    }

    fn csv(seed: u64, ticks: u64) -> String {
        let mut buf = Vec::new();
        world(seed).run(ticks, &mut buf).unwrap();
        String::from_utf8(buf).unwrap()
    }

    // ---- milestone tests ----

    #[test]
    fn a_starving_dwarf_with_money_chooses_survival() {
        let mut w = World::new(1, WeightedWithInterrupt, BUDGET);
        w.add_dwarf(starving_with_money(), Temperament::default());
        let rows = w.tick();
        assert!(rows[0].interrupted);
        assert!(
            matches!(rows[0].action, Some(Action::Forage | Action::Rest | Action::Trade)),
            "{:?}",
            rows[0].action
        );
    }

    #[test]
    fn while_the_interrupt_is_active_no_dwarf_spends_on_other_needs() {
        let mut w = world(9);
        let mut seen_interrupt = false;
        for _ in 0..40 {
            for row in w.tick() {
                if row.interrupted {
                    seen_interrupt = true;
                    assert!(
                        !matches!(row.action, Some(Action::ShareSurplus | Action::BuildShelter)),
                        "tick {} agent {}: {:?}",
                        row.tick,
                        row.agent,
                        row.action
                    );
                }
            }
        }
        assert!(seen_interrupt, "scenario never triggered the interrupt");
    }

    #[test]
    fn two_runs_with_one_seed_produce_identical_traces() {
        assert_eq!(csv(42, 50), csv(42, 50));
    }

    #[test]
    fn different_seeds_give_different_traces() {
        assert_ne!(csv(1, 50), csv(2, 50));
    }

    #[test]
    fn a_shared_surplus_reaches_the_other_dwarf() {
        let mut w = world(42);
        let mut shared = false;
        for _ in 0..40 {
            w.tick();
            shared |= w.signals().iter().any(|s| s.signal == Signal::ShareSurplus);
        }
        assert!(shared, "scenario never shared");
        assert_ne!(w.link(1, 0), Link::default());
    }

    #[test]
    fn a_relationship_changes_what_sharing_gives() {
        let shared_by = |history: &[Signal]| {
            let mut w = World::new(1, WeightedOnly, BUDGET);
            let lonely = Status::new(1.0, 1.0, 1.0, 0.2, 1.0, 100.0).unwrap();
            w.add_dwarf(lonely, Temperament::default());
            w.add_dwarf(healthy(), Temperament::default());
            for &signal in history {
                w.send(0, 1, signal);
            }
            let action = w.tick()[0].action;
            (action, w.dwarves()[0].status.get(EmbodiedState::KinshipBelonging))
        };
        let (stranger, plain) = shared_by(&[]);
        let (friend, warm) = shared_by(&[Signal::RequestFavor; 3]);
        let (left, _) = shared_by(&[Signal::Leave]);
        assert_eq!((stranger, friend), (Some(Action::ShareSurplus), Some(Action::ShareSurplus)));
        assert!(warm > plain, "{warm} vs {plain}");
        assert_ne!(left, Some(Action::ShareSurplus));
    }

    #[test]
    fn with_framing_off_no_relation_forms() {
        let mut w = world(5);
        w.set_framing(false);
        for _ in 0..40 {
            w.tick();
        }
        assert_eq!(w.link(1, 0).relation, Relation::default());
        assert_eq!(w.link(0, 1).relation, Relation::default());
    }

    #[test]
    fn strangers_are_never_surprised_by_decay_alone() {
        let mut w = world(3);
        w.set_framing(false);
        for _ in 0..60 {
            w.tick();
        }
        assert_eq!(w.scratchpad(0).symbols().count(), 0);
        assert_eq!(w.scratchpad(1).symbols().count(), 0);
    }

    #[test]
    fn sharing_with_a_friend_mints_a_symbol() {
        let start = Status::new(1.0, 1.0, 1.0, 0.2, 0.2, 100.0).unwrap();
        for enabled in [true, false] {
            let mut w = World::new(1, WeightedOnly, BUDGET);
            w.add_dwarf(start, Temperament::default());
            w.add_dwarf(healthy(), Temperament::default());
            w.set_scratchpad(enabled);
            for _ in 0..3 {
                w.send(0, 1, Signal::RequestFavor);
            }
            assert_eq!(w.tick()[0].action, Some(Action::ShareSurplus));
            assert_eq!(w.scratchpad(0).symbols().count(), usize::from(enabled));
        }
    }

    #[test]
    fn a_cloned_world_continues_exactly_like_the_original() {
        let mut a = world(6);
        for _ in 0..10 {
            a.tick();
        }
        let mut b = a.clone();
        for _ in 0..20 {
            assert_eq!(a.tick(), b.tick());
        }
    }

    #[test]
    fn a_forced_action_is_taken_once() {
        let mut plain = world(6);
        let mut forced = plain.clone();
        forced.force(1, Action::BuildShelter);
        assert_eq!(forced.tick()[1].action, Some(Action::BuildShelter));
        assert_ne!(plain.tick()[1].action, Some(Action::BuildShelter));
        assert!(forced.forced.is_none());
    }

    fn trading_world(seed: u64) -> World<WeightedWithInterrupt> {
        crate::scenarios::find("market-village")
            .unwrap()
            .build(seed, WeightedWithInterrupt, BUDGET)
            .unwrap()
    }

    #[test]
    fn with_a_market_coins_move_but_their_total_never_changes() {
        let total = |w: &World<WeightedWithInterrupt>| -> f32 {
            w.dwarves()
                .iter()
                .map(|d| d.status.get(EmbodiedState::LiquidCurrency))
                .sum()
        };
        for seed in 1..=20 {
            let mut w = trading_world(seed);
            let start = total(&w);
            for _ in 0..80 {
                w.tick();
                assert_eq!(total(&w), start, "seed {seed}");
            }
        }
    }

    #[test]
    fn meals_on_offer_always_match_the_meals_that_exist() {
        for name in ["market-village", "hard-winter"] {
            let mut w = crate::scenarios::find(name)
                .unwrap()
                .build(3, WeightedWithInterrupt, BUDGET)
                .unwrap();
            let mut sold = 0;
            for tick in 0..120 {
                w.tick();
                sold += w.deals().iter().filter(|d| d.good == Good::Meal).count();
                for a in 0..4 {
                    assert_eq!(w.food(a), w.objects().meals(a), "{name} tick {tick} dwarf {a}");
                }
            }
            assert!(sold > 0, "{name}: nothing was ever bought");
        }
    }

    #[test]
    fn a_starving_dwarf_with_no_food_dies_and_leaves_its_things() {
        let mut w = World::new(2, WeightedOnly, BUDGET);
        let doomed = Status::new(0.15, 0.0, 0.9, 0.8, 0.8, 5.0).unwrap();
        let poor = Status::new(1.0, 1.0, 0.1, 0.8, 0.8, 0.0).unwrap();
        w.add_dwarf(doomed, Temperament::default());
        w.add_dwarf(poor, Temperament::default());
        w.set_rules(Rules {
            patch: Some(PatchRule {
                capacity: 0,
                regrow: 0,
            }),
            ..Rules::NONE
        });
        let mut deaths = Vec::new();
        for _ in 0..5 {
            w.tick();
            deaths.extend_from_slice(w.deaths());
        }
        assert_eq!(
            deaths,
            [Death {
                agent: 0,
                cause: Cause::Starvation
            }]
        );
        assert!(!w.dwarves()[0].alive);
        // The heir has the coins, and has moved into the better house.
        assert_eq!(w.dwarves()[1].status.get(EmbodiedState::LiquidCurrency), 5.0);
        assert!(w.dwarves()[1].status.get(EmbodiedState::ShelterSecurity) > 0.7);
        let row = &w.tick()[0];
        assert!(!row.alive && row.action.is_none());
    }

    #[test]
    fn an_immortal_world_has_no_deaths() {
        let mut w = crate::scenarios::find("famine")
            .unwrap()
            .build(1, WeightedWithInterrupt, BUDGET)
            .unwrap();
        w.set_rules(Rules {
            immortal: true,
            ..w.rules()
        });
        for _ in 0..80 {
            w.tick();
            assert!(w.deaths().is_empty());
        }
    }

    #[test]
    fn exposure_drains_an_unsheltered_dwarf_faster() {
        let vitality = |exposure| {
            let mut w = World::new(4, WeightedOnly, BUDGET);
            w.add_dwarf(Status::new(1.0, 1.0, 0.0, 1.0, 1.0, 0.0).unwrap(), Temperament::default());
            w.set_rules(Rules {
                exposure,
                ..Rules::NONE
            });
            w.tick();
            w.dwarves()[0].status.get(EmbodiedState::Health)
        };
        assert!(vitality(true) < vitality(false));
    }

    // ---- sweeps ----

    #[test]
    fn the_trace_has_a_header_and_one_row_per_dwarf_per_tick() {
        let text = csv(5, 20);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines[0], HEADER);
        assert_eq!(lines.len(), 1 + 20 * 2);
        for line in &lines[1..] {
            assert_eq!(line.split(',').count(), HEADER.split(',').count(), "{line}");
        }
    }

    #[test]
    fn ticks_and_agents_come_out_in_order() {
        let mut w = world(3);
        let mut last = (0, 0);
        for expected_tick in 0..10 {
            for (expected_agent, row) in w.tick().into_iter().enumerate() {
                assert_eq!((row.tick, row.agent), (expected_tick, expected_agent));
                last = (row.tick, row.agent);
            }
        }
        assert_eq!(last, (9, 1));
        assert_eq!(w.tick_count(), 10);
    }

    #[test]
    fn every_search_stays_within_its_budget_and_every_state_stays_valid() {
        let mut w = world(11);
        for _ in 0..60 {
            for row in w.tick() {
                assert!(row.expanded <= BUDGET.max_expansions);
            }
            for d in w.dwarves() {
                for state in [
                    EmbodiedState::Health,
                    EmbodiedState::Satiety,
                    EmbodiedState::ShelterSecurity,
                    EmbodiedState::KinshipBelonging,
                    EmbodiedState::ReciprocityStanding,
                ] {
                    let v = d.status.get(state);
                    assert!((0.0..=1.0).contains(&v), "{state:?}: {v}");
                }
                assert!(d.status.get(EmbodiedState::LiquidCurrency) >= 0.0);
            }
        }
    }

    #[test]
    fn a_dwarf_with_nothing_to_gain_still_decays_each_tick() {
        let mut w = World::new(4, WeightedOnly, BUDGET);
        w.add_dwarf(Status::new(1.0, 1.0, 1.0, 1.0, 1.0, 0.0).unwrap(), Temperament::default());
        let before = w.dwarves()[0].status;
        w.tick();
        let after = w.dwarves()[0].status;
        assert!(after.get(EmbodiedState::KinshipBelonging) < before.get(EmbodiedState::KinshipBelonging));
    }

    #[test]
    fn without_framing_a_dwarfs_run_does_not_depend_on_who_else_is_in_the_world() {
        // Per-agent random streams: with no relationships, dwarf 0 behaves the same
        // alone or with company.
        let mut alone = World::new(77, WeightedWithInterrupt, BUDGET);
        alone.add_dwarf(starving_with_money(), Temperament::default());
        let mut crowd = world(77);
        crowd.set_framing(false);
        for _ in 0..30 {
            let a = alone.tick();
            let c = crowd.tick();
            assert_eq!(a[0], c[0]);
        }
    }

    #[test]
    fn the_interrupt_carries_over_between_ticks() {
        // Hysteresis across ticks: once active, it stays until the deficit is below the
        // release threshold, even when the state is between the two thresholds.
        let mut w = World::new(8, WeightedWithInterrupt, BUDGET);
        w.add_dwarf(starving_with_money(), Temperament::default());
        let mut was = false;
        let mut stayed_in_the_band = false;
        for _ in 0..40 {
            let row = w.tick().remove(0);
            let level = row
                .status
                .level(crate::status::Need::Survival, &Temperament::default())
                .unwrap();
            let deficit = 1.0 - level.get();
            if was && deficit > 0.4 && deficit < 0.7 {
                assert!(row.interrupted, "dropped out inside the band at tick {}", row.tick);
                stayed_in_the_band = true;
            }
            was = row.interrupted;
        }
        assert!(stayed_in_the_band, "scenario never exercised the band");
    }
}
