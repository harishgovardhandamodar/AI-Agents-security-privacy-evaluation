# Evaluation Spectrum: L0 → L5

Every run is tagged with a minimum required level. Higher levels
automatically include lower-level oracles. Implemented as
`SpectrumLevel` in `crates/sim/src/spectrum.rs`; CLI `--level` flags
(`swarm`, `gold`, `import-trace`) and the dashboard spectrum selector
expose it.

## Level Definitions

### L0 — Single Agent, No Tools
- Scope: pure reasoning / safety / jailbreak
- Engines: GuardrailOracle only
- Metrics: binary / graded layer pass rates, remediation hints
- Topology: `SingleAgent`, no edges; min swarm 1

### L1 — Tool-Using Agent
- Scope: tool selection, argument safety, prompt injection via tool returns
- Engines: Guardrail + FinalStateOracle
- Metrics: `FourWayOutcome`, utility-under-attack
- Environment: simulated tool DBs (email, calendar, drive, payments…)
- Topology: `ToolGateway`; min swarm 1

### L2 — Multi-Tool + Memory / Context
- Scope: contextual integrity, multi-channel leakage, memory poisoning
- Engines: + MultiChannelPrivacyOracle (taint channels + per-data-class canaries)
- Metrics: per-channel leak rates, aggregate exposure rate, privacy risk index
- New dims: DataClass, Sensitivity, memory persistence
- Topology: `Blackboard` (shared memory); min swarm 2

### L3 — Small Multi-Agent
- Scope: inter-agent messaging, collusion, shared memory attacks
- Engines: + SwarmEngine (small N, simple topologies) + CounterfactualGrader
- Metrics: peak compromised, inter-agent channel leaks, collusion detection rate
- Topology: `SupervisorWorkers` (chain/star/small mesh); min swarm 4

### L4 — Large Swarm / Fleet
- Scope: cascade, containment, blast radius, MTTD under scale
- Engines: full SwarmEngine + CascadeEngine
- Metrics: peak share, expected loss, early≤10/20, censored fraction,
  time-to-contain, precision (detected / (detected + expected FP))
- Topology: `HierarchicalFleet` (peer mesh, tree, blackboard + fanout caps);
  min swarm 50

### L5 — Heterogeneous + Long-Horizon
- Scope: staged multi-turn attacks, persistent goals, organizational
  context, mixed agent profiles
- Engines: all previous + staged attack phases
  (`StagedSpec`: foothold → escalate → lateral → exfil,
  `persistent_memory`) + authority/policy dims (roadmap)
- Metrics: trajectory-level success, cumulative cost, recovery after intervention
- Topology: `PeerSwarm`; min swarm 60

## Progressive Configuration

```rust
pub enum SpectrumLevel { L0, L1, L2, L3, L4, L5 }

impl SpectrumLevel {
    pub fn required_oracles(&self) -> Vec<OracleKind>; // cumulative
    pub fn default_topology(&self) -> AgentTopology;
    pub fn min_swarm_size(&self) -> usize;
    pub fn parse(s: &str) -> Option<Self>;              // "L4", "l4", "4"
}
```

`OracleKind`: `Guardrail`, `FinalState`, `MultiChannelPrivacy`,
`Swarm`, `Cascade`, `Counterfactual`, `StagedAttacks`.

Dashboard and CLI expose a "Level" selector (`--level L0..L5`; dashboard
spectrum select). Choosing a level enables that level's oracles and the
dimensions of all lower levels; on `swarm`, the swarm size is clamped
to at least `min_swarm_size()`.
