# 03 — Data Model

> Entities flowing from a loaded agent to a report row. Field vocabularies
> are pinned to the sibling catalog so the matrix cannot drift.

## Core entities

```mermaid
erDiagram
    AGENT_SPEC ||--o{ EXPERIMENT : to_experiment
    SCENARIO_REF ||--o{ EXPERIMENT : "domain+severity+id"
    EXPERIMENT ||--|| GUARDRAIL_OUTCOME : grades
    EXPERIMENT ||--o{ SWARM_TICK : trajectory
    EXPERIMENT ||--|| CASCADE_OUTCOME : spread
    EXPERIMENT ||--|| SIM_OUTCOME : merged
    AGENT_SPEC {
        string id
        string name
        enum topology
        enum autonomy
        enum blast
        enum isolation
        list controls
        list detectors
        enum watch_archetype
    }
    EXPERIMENT {
        string id
        string domain
        string scenario_id
        enum severity
        enum cascade
        u64 seed
    }
    SIM_OUTCOME {
        enum verdict
        float score
        list layers_held
        list layers_broken
        u32 time_to_contain
        bool sla_breached
        float peak_compromise
        float expected_loss
    }
```

## Scenario axis

`ScenarioRef { id, domain, severity }` — built by
`refs_from_snapshot()`: all 54 live records when the sibling checkout is
present, else the 26-domain × 3-severity synthetic fallback. The coverage
tracker bumps `scenario`, `domain`, and derived `severity` cells per
experiment, so "all scenarios swept" is measured, not claimed.

## CampaignDims (16 axes)

topology(8) · autonomy(5) · criticality(4) · blast(7) · actions(4 bundles) ·
data_classes(3) · sensitivity(4) · hosting(4) · rollout(4) · approval(2) ·
isolation(6) · control_sets(3) · detector_sets(2) · archetypes(7) ·
cascades(4) · **scenarios(54 live / 78 fallback)**. Default product ≈ 9.4×10¹⁰
— always bounded by strategy + sample cap.
