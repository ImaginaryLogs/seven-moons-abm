#[path = "agent/body"]
mod body {
    pub mod priority;
    pub mod somatic;
    pub mod status;
    pub mod temperament;
}
#[path = "agent/mind"]
mod mind {
    pub mod action;
    pub mod belief;
    pub mod controller;
    pub mod framing;
    pub mod graph;
    pub mod planner;
    pub mod predictor;
    pub mod scratchpad;
}
#[path = "world/economy"]
mod economy {
    pub mod market;
}
#[path = "world"]
mod environment {
    pub mod object;
    pub mod rng;
    pub mod scenarios;
    pub mod trace;
    pub mod world;
}
#[path = "experiments"]
mod runs {
    pub mod experiment;
    pub mod export;
}
pub mod view;

// Re-exported so that `crate::status` and the like keep working.
pub use body::{priority, somatic, status, temperament};
pub use economy::market;
pub use environment::{object, rng, scenarios, trace, world};
pub use mind::{action, belief, controller, framing, graph, planner, predictor, scratchpad};
pub use runs::{experiment, export};
