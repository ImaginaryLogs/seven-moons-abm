# Technical Architecture & Implementation Plan (V2): Compact Neuro-Symbolic Agents with Tabular JEPA, Knowledge Graphs, and the Contextual Priority-Stack

**Document Purpose:** This V2 specification expands the non-LLM neuro-symbolic agent architecture for simulating boundedly rational, explainable autonomous agents. Building upon the core Tabular/State Joint Embedding Predictive Architecture (JEPA), Contextual Knowledge Graph (KG), and budgeted Anytime A\* planner, Version 2 introduces three cognitive-cultural expansions—a **Dynamic Symbolic Ontology Scratchpad with Memetic Decay**, a **Continuous Somatic Affect Layer**, and an **Event-Triggered 2nd-Layer Theory of Mind (ToM) Arena**—alongside a **CUDA parallelization blueprint**, **world-scale hardware capacity calculations**, and **Quantum-CAS macro-emergence telemetry**.

## 1. Executive Vision & System Philosophy

Large Language Models (LLMs) are poorly suited for high-density, multi-agent simulations requiring strict causal auditability, sub-millisecond latency, and grounded biological or economic scarcity constraints. LLMs consume prohibitive VRAM, generate post-hoc rationalizations rather than verifiable causal plans, and resist hard metabolic bounds. Conversely, classical neoclassical agents rely on static, scalar utility functions that fail to reproduce human phenomena such as preference reversals, motivation crowding-out, emotional trauma inertia, and emergent cultural norms.

This V2 architecture bridges cognitive realism and massive simulation scale through a **modular neuro-symbolic design**:

- **Symbolic Reasoning for Explainability:** Every planned action sequence is produced by a bounded Anytime A\* search over an agent's local Knowledge Graph. Because every edge represents an explicit causal, spatial, social, or crystallized memetic transition, every decision is auditable as a step-by-step trace.
- **Latent World Modeling for Foresight:** Instead of vision encoders or token predictors, a compact Tabular/State JEPA predicts future latent status embeddings from structured entity vectors and candidate actions. This predictor serves both as a learned A\* heuristic and as a novelty/surprise detector.
- **Contextual Priority-Stack & Somatic Modulation:** Agents evaluate candidate futures lexicographically across four evolutionary tiers—(1) Immediate Physiological Survival, (2) Kin & In-Group Belonging, (3) Social Status & Reciprocity Standing, and (4) Abstract Resource Surplus—modulated continuously by an internal somatic affect vector (cortisol, oxytocin, dopamine).
- **Emergent Memetic Culture & Selective Mentalizing:** Agents mint temporary proto-symbols when encountering prediction surprises, allowing reinforced conventions to crystallize into persistent cultural edges. Simultaneously, expensive 2nd-order recursive Theory of Mind is allocated dynamically from a shared simulation pool only when high-stakes or high-surprise interactions occur.

## 2. Core Architectural Footprint & Subsystem Breakdown

When an environment emits structured entity identifiers and numeric statuses rather than raw pixels or text, total memory per agent compresses to **\~31 KB – 400 KB** (excluding shared archetype neural weights), enabling tens of thousands to over two million concurrent agents depending on hardware tier.

| Subsystem | Core Data Structure / Model | Typical Footprint | Explainability & Audit Mechanism |
|---|---|---|---|
| **Perception & World-Slice Filter** | Spatial hash / Morton Z-order local neighborhood query | 2 KB – 5 KB / agent | Logs exact entity IDs, signals, and framing cues inside the agent's local horizon. |
| **Local Knowledge Graph (KG)** | Compressed Sparse Row (CSR) directed multigraph with framing tags | 12 KB – 256 KB / agent | Stores inspectable causal edges, 1st-order Bayesian priors, and crystallized memetic rules. |
| **Tabular / State JEPA World Model** | Shared per-archetype 2–3 layer MLP encoder + predictor | 200 KB – 2 MB (shared) | Constrained strictly to latent state transition scoring and surprise detection. |
| **Somatic Affect & Priority Stack** | 4 float32 somatic scalars + lexicographic threshold gates | 1 KB – 2 KB / agent | Exposes active tier, cortisol bandwidth tax, and oxytocin collapse hysteresis. |
| **Ontology Scratchpad (V2)** | 24-slot fixed ring buffer with exponential decay weights | \~1.5 KB / agent | Tracks proto-symbol minting events, decay curves, and memetic genealogy. |
| **2nd-Layer ToM Arena (V2)** | Dynamically pooled recursive belief slots (15% population cap) | \~3.2 KB / active slot (\~0.5 KB amortized) | Logs trigger cause (surprise/stakes) and counterfactual mirror rollout traces. |
| **Anytime A\* Planner** | Fixed-width open frontier + bounded expansion loop | 16 KB – 128 KB / agent | Outputs step-by-step action chains, pruned edges, and heuristic scores per tick. |

### 2.1 Local Perception & World-Slice Filtering

Each agent observes only a **limited slice of the world**: immediate spatial neighbors, directly held inventory, recent interaction histories, and publicly projected signals ("faces") from nearby agents. Enforcing this partial observability boundary creates structural information asymmetry and strategic entropy by design, preventing omniscient common-knowledge equilibria.

### 2.2 The Tabular / State JEPA World Model

A Tabular/State JEPA avoids pixel or text reconstruction entirely, operating on compact status and somatic vectors across three shared modules per agent archetype:

- **Context Encoder E(x):** Maps an agent's current numeric status, somatic affect vector, and local slice summary into a latent vector *z_t* (32 to 64 dimensions).
- **Action-Conditioned Predictor P(z_t, a_t):** Takes latent state *z_t* and a symbolic action embedding *a_t* to predict the expected next latent state *z_hat_{t+1}*.
- **Target Encoder E_bar(x):** An exponential moving average (EMA) copy of the context encoder used during training to generate stable target embeddings *z_{t+1}* without representation collapse.

### 2.3 Symbolic Knowledge Graph with Contextual & Non-Commutative Edges

Relationships and interaction options in the local KG are encoded as **contextual edges** carrying an explicit *framing basis* (SOCIAL_NORM, MONETARY_NORM, or DEFENSIVE_EXIT):

- **Measurement-Induced Collapse:** Introducing a monetary price cue into an active kinship or reciprocity edge acts as a measurement operator, collapsing the relationship's latent superposition of trust into a transactional eigenstate and pruning high-trust altruistic edges.
- **Non-Commutativity (AB != BA):** Interaction order alters the graph state. Executing Request_Favor followed by Share_Surplus strengthens a SOCIAL_NORM edge, whereas executing Quote_Price followed by Request_Favor collapses the edge into MONETARY_NORM, restricting predicted responses to haggling, strategic withholding, or game exit.
- **1st-Order Bayesian Type-Updating:** Each counterpart node stores a baseline probability distribution over behavioral archetypes (Cooperative, Opportunistic, Scarcity_Stressed) updated via observed signals.

## 3. Cognitive & Cultural Expansions (V2 Architecture)

### 3.1 Dynamic Symbolic Ontology Scratchpad & Memetic Decay

To enable bottom-up cultural conventions, local taboos, and novel behavioral routines without breaking symbolic auditability, each agent maintains a fixed 24-slot **Ontology Scratchpad**:

- **Surprise-Triggered Proto-Symbol Minting:** Whenever an executed action sequence produces a high Tabular JEPA prediction error (\|\|z_hat_{t+1} - z_{t+1}\|\|_2 > tau_novelty) alongside a significant Priority-Stack delta, the agent mints a new **Proto-Symbol** containing (context_signature, action_chain, outcome_delta, salience_weight w_t).
- **Exponential Decay & Reinforcement:** On each world tick, unreinforced proto-symbols decay via w_{t+1} = w_t \* exp(-lambda_forget) and are evicted from the ring buffer once w_t < epsilon. Reusing a proto-symbol to satisfy an active Priority-Stack tier boosts w_t.
- **Memetic Transmission & Cultural Crystallization:** During SOCIAL_NORM or high-status signaling interactions, high-salience proto-symbols propagate across neighboring world-slices. Once a proto-symbol exceeds a crystallization threshold (w_t > theta_culture), it is promoted out of the scratchpad and compiled into the agent's persistent CSR Knowledge Graph as a **Memetic Edge** retaining full lineage pointers to its originating events.

### 3.2 Continuous Somatic Affect Layer

Rather than switching behavior abruptly via rigid step-function thresholds, a four-dimensional **Somatic Affect Vector** (s_affect in [0, 1]^4) introduces emotional inertia, recovery lag, and cross-domain spillover:

- **Cortisol / Allostatic Load (c_t):** Spikes rapidly under Tier 1 survival threats or high prediction surprise, but decays slowly across ticks. Continuously throttles the A\* expansion budget via B_eff(t) = floor(B_base \* (1 - 0.7 \* c_t)) and imposes a risk penalty on unfamiliar graph edges even after physical resources recover.
- **Oxytocin / Relational Buffer (o_t):** Accumulates over repeated cooperative SOCIAL_NORM interactions, providing hysteresis against Measurement-Induced Collapse so an established high-trust bond does not shatter from a single ambiguous transactional cue.
- **Dopamine / Exploration Drive (d_t):** Rises on positive prediction surprises, temporarily lowering A\* heuristic greediness to encourage testing newly minted scratchpad proto-symbols.
- **Somatic-JEPA Coupling:** Concatenating s_affect directly into the Tabular JEPA input vector allows the world model to predict how emotional states alter future transition probabilities.

### 3.3 Event-Triggered 2nd-Layer Recursive Theory of Mind (ToM) Pool

Executing 2nd-order recursive mentalizing (*"What does Agent B infer about Agent A's active priority tier and framing intent?"*) continuously for every neighbor is computationally wasteful. Instead, 2nd-order ToM operates as a **pooled memory arena** sized at 15% of total population *N*, checked out dynamically upon trigger events:

1. **Trigger Conditions:** An agent checks out a 2nd-order ToM slot only when an interaction triggers: (a) **Signaling Surprise** (high KL-divergence between observed action and 1st-order Bayesian prior), (b) **Framing Collision** (conflicting SOCIAL_NORM and MONETARY_NORM cues), or (c) **High-Stakes Exposure** (risking >25% of a critical Tier 1–3 buffer).
2. **Counterfactual Mirror Rollout:** Using the shared Tabular JEPA predictor, the agent simulates a 1-to-2 step rollout from the counterpart's inferred state vector to evaluate how its own candidate signal ("face") will shift the counterpart's Bayesian priors—enabling intentional trust repair, strategic ambiguity, or reputation defense.
3. **Decay & Arena Release:** Once the negotiation resolves or surprise stays below threshold for *K* ticks, the slot is cleared and returned to the global pool.

### 3.4 Singular Agent Algorithmic Pipeline

```text
+-----------------------------------------------------------------------------+
|                        ENVIRONMENT (WORLD TICK t)                           |
|  Global State ---> [ Spatial Hash Slice ] ---> Local Entities & Signals     |
+-----------------------------------------------------------------------------+
                                      |
                                      v
+-----------------------------------------------------------------------------+
| 1. SOMATIC AFFECT & LEXICOGRAPHIC PRIORITY-STACK GATE                       |
|    * Update Somatic Vector: Cortisol (c_t), Oxytocin (o_t), Dopamine (d_t)  |
|    * Evaluate Soft Priority Gates: Tier 1 (Survival) -> Tier 2 -> 3 -> 4    |
|    * Compute Cognitive Budget: B_eff(t) = floor(B_base * (1 - 0.7 * c_t))   |
+-----------------------------------------------------------------------------+
                                      |
                    +-----------------+-----------------+
                    v                                   v
+-----------------------------------+   +-------------------------------------+
| 2A. ONTOLOGY SCRATCHPAD (24-SLOT) |   | 2B. CONTEXTUAL CSR KNOWLEDGE GRAPH  |
|  * Check JEPA surprise error      |   |  * Framing collapse (+ o_t buffer)  |
|  * Mint / reinforce proto-symbols |   |  * Update 1st-order Bayesian priors |
|  * Decay weights; crystallize     |   |  * Trigger check: Surprise/Stakes?  |
|    mature norms into CSR KG edges |   |    +--> [ Checkout 2nd-Order ToM ]  |
+-----------------------------------+   +-------------------------------------+
                    |                                   |
                    +-----------------+-----------------+
                                      v
+=============================================================================+
| 3. BUDGETED ANYTIME A* + TABULAR JEPA ROLLOUT LOOP (Up to B_eff steps)      |
|                                                                             |
|   [ Pop lowest f(n) = g_k(n) + h_k(n) from Fixed-Width Frontier ]           |
|            |                                                                |
|            +---> Satisfies Tier k Goal? --(YES)--> [ Reconstruct Plan ]     |
|            |                                              |                 |
|          (NO)                                             |                 |
|            v                                              |                 |
|   [ Expand Valid KG + Memetic Edges (a_t) ]               |                 |
|            |                                              |                 |
|            v                                              |                 |
|   [ Tabular JEPA Predictor: P(z_t, s_affect, a_t) -> z_hat_{t+1} ]          |
|            |                                              |                 |
|            +---> (If 2nd-Order ToM Active: Run Counterfactual Mirror Pass)  |
|            |                                              |                 |
|            +---> Violates Higher Tier? --(YES)--> [ Discard Edge ]          |
|            |                                              |                 |
|          (NO)                                             |                 |
|            v                                              |                 |
|   [ Compute Heuristic h_k(n) = alpha(d_t) * ||z_hat_{t+1} - z_goal(k)||_2 ] |
|            |                                              |                 |
|            +---> [ Push Child Node to Frontier ] ---------+                 |
+=============================================================================+
                                      |
                                      v
+-----------------------------------------------------------------------------+
| 4. ACTION COMMIT / SATISFICING                                              |
|    * If plan ready: pop next action a_0                                     |
|    * Else if deadline hit: commit best partial frontier step (Satisfice)    |
|    * Else: hold action & continue A* wavefront on World Tick t+1            |
+-----------------------------------------------------------------------------+
```

## 4. Mathematical & Data Schema Specification (V2)

### 4.1 Expanded Agent State Schema

```jsonc
{
  "agent_id": "agt_042",
  "embodied_status": {
    "physiological_vitality": 0.34,   // Level 1: [0.0, 1.0]
    "shelter_security": 0.60,         // Level 1: [0.0, 1.0]
    "kin_belonging_score": 0.78,      // Level 2: [0.0, 1.0]
    "reciprocity_standing": 0.55,     // Level 3: [0.0, 1.0]
    "liquid_currency": 18.5           // Level 4: Lossy scalar asset
  },
  "somatic_affect": {
    "cortisol_allostatic": 0.68,      // Throttles A* budget & increases risk aversion
    "oxytocin_relational": 0.72,      // Buffers SOCIAL_NORM edges against collapse
    "dopamine_exploration": 0.25,     // Modulates heuristic greediness alpha
    "arousal_fatigue": 0.50
  },
  "priority_stack": {
    "active_tier": 1,
    "tunneling_active": true,
    "pruned_edge_categories": ["LONG_TERM_CAPITAL", "STATUS_SIGNALING"]
  },
  "ontology_scratchpad": {
    "active_slots": 3,
    "top_proto_symbol": {
      "id": "psym_09",
      "sequence": ["offer_surplus_ration", "signal_kin_marker"],
      "salience_weight": 0.84,
      "crystallization_threshold": 0.90
    }
  },
  "theory_of_mind": {
    "tom_layer_active": 2,
    "arena_slot_id": 114,
    "trigger_reason": "FRAMING_COLLISION",
    "inferred_counterpart_tier": 2,
    "predicted_counterpart_prior_on_self": {"Cooperative": 0.62, "Opportunistic": 0.38}
  },
  "cognitive_clock": {
    "base_expansions_per_tick": 12,
    "effective_expansions_per_tick": 6, // floor(12 * (1 - 0.7 * 0.68))
    "active_plan_queue": ["move_to:market_02", "execute_psym:psym_09"]
  }
}
```

### 4.2 Contextual Edge Transition Example (With Somatic Hysteresis & 2nd-Order ToM)

| Interaction Scenario | Somatic & Framing State | 2nd-Layer ToM & Scratchpad Effect | Available Next Edges in A\* |
|---|---|---|---|
| **Sequence A -> B:** Request_Favor then Share_Surplus | Remains SOCIAL_NORM; oxytocin rises to 0.85 | Low surprise; 1st-order ToM sufficient; proto-symbol reinforced | Mutual_Aid, Risk_Sharing, Crystallized_Ritual |
| **Sequence B -> A (Low Oxytocin):** Quote_Price then Request_Favor | Collapses to MONETARY_NORM; cortisol spikes | Framing collision triggers 2nd-order ToM; agent anticipates defensive haggling | Haggle_Price, Withhold_Info, Game_Exit |
| **Sequence B -> A (High Oxytocin > 0.80):** Ambiguous price cue in kin bond | Hysteresis resists immediate collapse; enters AMBIGUOUS_TENSION | 2nd-order ToM mirror rollout selects trust-repair signal to restore SOCIAL_NORM | Clarify_Intent_Gift, Defer_Payment, Mutual_Aid |

## 5. Temporal Mechanics: Dual-Clock Simulation & V2 Cognitive Loop

Separating world physics ticks (e.g., 250 ms) from agent deliberation cycles allows thinking latency, somatic exhaustion, and satisficing to emerge naturally. Below is the complete V2 cognitive tick loop:

```text
function tick_agent_cognition_v2(agent, world_slice):
    // 1. Update Somatic Affect & Priority-Stack Bandwidth
    agent.somatic.update(agent.embodied_status, world_slice.recent_outcomes)
    tier = evaluate_soft_priority_stack(agent.embodied_status, agent.somatic)
    budget = max(2, floor(agent.base_expansions * (1.0 - 0.7 * agent.somatic.cortisol)))

    // 2. Ontology Scratchpad Decay, Surprise Minting & Crystallization
    surprise = l2_distance(agent.last_predicted_z, encode_context(agent, world_slice))
    if surprise > TAU_NOVELTY:
        agent.scratchpad.mint_or_reinforce(world_slice.last_context, agent.last_action, surprise)
    agent.scratchpad.decay_all(LAMBDA_FORGET)
    for psym in agent.scratchpad.ready_to_crystallize(THETA_CULTURE):
        agent.local_kg.compile_memetic_edge(psym)

    // 3. Event-Triggered 2nd-Layer Theory of Mind Allocation
    if detect_tom_trigger(world_slice, agent.local_kg, agent.embodied_status):
        agent.tom_slot = global_tom_arena.checkout(agent.id)
    elif agent.tom_slot != null and agent.tom_slot.cooldown_expired():
        global_tom_arena.release(agent.tom_slot)
        agent.tom_slot = null

    // 4. Interrupt Check & Budgeted Anytime A* Wavefront Search
    if world_slice.invalidates(agent.active_plan_queue) or tier != agent.last_tier:
        agent.search_frontier.reset(root = current_state_node(agent, world_slice))
        agent.last_tier = tier

    expansions = 0
    alpha_explore = max(0.5, 1.2 - 0.5 * agent.somatic.dopamine)
    while expansions < budget and not agent.search_frontier.is_empty():
        node = agent.search_frontier.pop_lowest_f()
        if satisfies_tier_threshold(node, tier):
            agent.active_plan_queue = reconstruct_path(node)
            break

        for edge in agent.local_kg.valid_edges(node, tier, agent.somatic.oxytocin):
            z_next = jepa_predictor(node.latent_z, agent.somatic, edge.action_id)
            if violates_higher_tier(z_next, tier):
                continue
            mirror_penalty = 0.0
            if agent.tom_slot != null and edge.is_social_signal():
                mirror_penalty = agent.tom_slot.counterfactual_mirror_cost(z_next, edge)
            g_new = node.g + tier_weighted_cost(edge, tier, agent.somatic.cortisol) + mirror_penalty
            h_new = alpha_explore * jepa_heuristic_distance(z_next, goal_attractor(tier))
            agent.search_frontier.push(child_node(edge, z_next, g_new, h_new))
        expansions += 1

    // 5. Commit or Satisfice
    if agent.active_plan_queue.is_empty() and agent.must_act_now():
        return first_action_of(agent.search_frontier.peek_lowest_h())
    return agent.active_plan_queue.pop_next_if_ready()
```

## 6. CUDA Parallelization & World Capacity Scaling

### 6.1 CUDA & GPU Execution Strategy

The V2 architecture is designed for massive data-parallel execution on CUDA GPUs by eliminating dynamic heap allocations and pointer-chasing trees:

- **Struct-of-Arrays (SoA) Memory Layout:** All agent status vectors, somatic floats, and scratchpad ring buffers reside in contiguous GPU device arrays for coalesced warp-level memory access.
- **Batched JEPA Tensor Core Rollouts:** Candidate edge evaluations across all *N* agents in a world tick are packed into a single contiguous batch tensor of shape [N \* expansions \* branching_factor, state_dim]. Shared archetype MLP weights remain resident in L2 cache or shared memory, saturating Tensor Cores.
- **CSR Knowledge Graphs & Fixed-Width Frontiers:** Each agent's local KG is stored in Compressed Sparse Row (CSR) format with a hard edge cap (64–128 edges). Anytime A\* uses a fixed-width open frontier (16–32 slots) sorted in shared memory via warp-level bitonic sort, avoiding warp divergence.
- **Spatial Hashing / Morton Curves:** Sorting entities along a Z-order space-filling curve enables O(1) local world-slice queries per CUDA thread.

### 6.2 Hardware Memory & Real-Time Compute Capacity Matrix

Assuming **10 MB** of shared archetype JEPA weights, **15%** system/world-grid overhead, a branching factor of 4 edges per expansion, and a 3-layer MLP predictor (\~70,000 FLOPs per evaluation) running at **4 ticks/sec (250 ms/tick)**, world capacity scales across hardware targets as follows:

| Hardware Target | Agent Profile (Footprint incl. V2) | Max Agents (Memory Bound) | Max Real-Time Agents (4 Ticks/Sec) | Binding Bottleneck |
|---|---|---|---|---|
| **Entry GPU (8 GB VRAM)** | Minimal / Crowd (\~33 KB) | \~215,700 | \~448,700 | VRAM Capacity |
| **Entry GPU (8 GB VRAM)** | Standard Balanced (\~120 KB) | \~59,300 | \~179,500 | VRAM Capacity |
| **Enthusiast GPU (24 GB VRAM)** | Minimal / Crowd (\~33 KB) | \~647,900 | \~1,121,900 | VRAM Capacity |
| **Enthusiast GPU (24 GB VRAM)** | Standard Balanced (\~120 KB) | \~178,100 | \~448,700 | VRAM Capacity |
| **Enthusiast GPU (24 GB VRAM)** | Rich Social / Deep-KG (\~393 KB) | \~54,400 | \~299,100 | VRAM Capacity |
| **Workstation CPU (64 GB, 16-Core)** | Standard Balanced (\~120 KB) | \~475,200 | \~26,900 | CPU Compute Throughput |
| **Datacenter GPU (80 GB H100)** | Standard Balanced (\~120 KB) | \~594,000 | \~2,243,900 | VRAM Capacity |

## 7. Training Pipeline for the Compact JEPA World Model

1. **Bootstrap Trajectory Generation:** Run the simulation environment using purely rule-based heuristic agents (plus controlled exploration) for 50,000 to 200,000 agent-steps, logging tuples of (state_vec_t, somatic_vec_t, action_id_t, framing_tag_t, state_vec_{t+1}, somatic_vec_{t+1}).
2. **Feature Normalization & Embedding:** Normalize bounded status and somatic values to [0, 1], log-scale unbounded metrics such as currency, and embed discrete action IDs and framing tags into 8–16 dimensional vectors.
3. **Self-Supervised Latent Prediction (VICReg Loss):** Train the Context Encoder and Predictor to minimize L2 distance between predicted embedding *z_hat_{t+1}* and Target Encoder output *z_{t+1}* using Variance-Invariance-Covariance Regularization (VICReg) to prevent representation collapse.
4. **Goal Attractor Extraction:** Encode satisfied reference states for each Priority-Stack tier and compute latent centroids *z_goal(k)* to serve as the admissible A\* heuristic target.
5. **Periodic Fine-Tuning on Crystallized Memes:** Whenever new memetic edges crystallize in high numbers across the population, briefly fine-tune the predictor on live trajectories so latent predictions stay aligned with evolving cultural norms.

## 8. Phased Roadmap & Quantum-CAS Macro-Emergence Telemetry

### 8.1 Phased Implementation Roadmap

| Phase | Core Deliverable | Primary Verification Test |
|---|---|---|
| **Phase 1: Symbolic Sandbox** | In-memory KG, Priority-Stack gates, and deterministic heuristic baseline. | Confirm Tier 1 scarcity cleanly overrides Tier 4 accumulation with full trace logs. |
| **Phase 2: Contextual KG & Dual-Clock A\*** | Non-commutative framing transitions (SOCIAL vs. MONETARY), 1st-order priors, and budgeted Anytime A\*. | Verify order-effect divergence (AB != BA) and latency shifts under resource shocks. |
| **Phase 3: Tabular JEPA Integration** | Train compact MLP JEPA on Phase 1–2 logs; wire latent distance into A\* heuristic h(n). | Benchmark node expansions saved versus uninformed search and sub-ms CPU inference. |
| **Phase 4: Somatic, Memetic & ToM V2** | Add continuous somatic affect vector, 24-slot ontology scratchpad, and pooled 2nd-order ToM arena. | Validate oxytocin collapse hysteresis, trauma recovery lag, and organic crystallization of local norms. |
| **Phase 5: CUDA Scale & Quantum-CAS Audit** | Port SoA data structures and batched JEPA kernels to CUDA; instrument macro-telemetry observables. | Scale to 50,000+ real-time agents and measure emergent framing cascades and ergodicity divergence. |

### 8.2 Quantum-CAS Macro-Emergence Telemetry

While individual agents execute local neuro-symbolic rules, interacting populations generate macro-level **Quantum-Complex Adaptive System (Quantum-CAS)** dynamics. To audit these emergent behaviors quantitatively, the simulation logs four population-level observables every *N* ticks:

| Quantum-CAS Observable | Mathematical Definition | Emergent Phenomenon Measured |
|---|---|---|
| **Non-Commutativity Index** | Delta_order = \|\| P(Coop \| A -> B) - P(Coop \| B -> A) \|\|_1 | Quantifies how strongly institutional framing order warps population-wide cooperation. |
| **Strategic Entropy** | H(True_Type) - I(True_Type; Projected_Signal) | Tracks deceptive signaling, defensive people-pleasing, and information hiding during trust collapses. |
| **Cross-Scale Coupling Distortion** | Divergence between aggregate liquid_currency growth and mean physiological_vitality / kin_belonging | Measures lossy monetary compression where capital-layer gains mask embodied survival fragility. |
| **Ergodicity Gap** | Ensemble_Avg(Wealth) - Time_Avg(Growth_i) | Exposes structural ruin concentration between capital-accumulating and survival-constrained agents. |
