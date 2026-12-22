# UI/UX storytelling & assessment improvements (2026-12-22)

Branch: `feat/ui-ux-storytelling-assessment`. Theme: every number gets a
narrative — headline verdict in plain language, the evidence sentence
behind it, and the next action — with guided flow (journey), keyboard
access, and no silent failures. Numbered list (56 items):

## Navigation & orientation

1. Skip-to-content link (`#main-content` landmark).
2. Guided-assessment journey card on Agents: five steps (pick agent →
   simulate → compare/sensitivity → playbook → verify in ledger) with
   live done/next states persisted across sessions.
3. Journey "don't show again" opt-out (persisted).
4. Journey steps deep-link to their tabs; completion marks fire from
   actual successful runs (load agent, simulate, compare, sensitivity,
   playbook, ledger open, A2A run).
5. URL hash state: tab restore on load + `#ledger/<run_id>` deep links
   from trace buttons.
6. Eyebrow section labels (01 Simulate, 02 Campaign, 03 Playbook,
   04 Planner) consistent with the fox-dash rail.
7. Footer entry point for help/shortcuts.
8. Page `<title>`/landmark structure kept (header/nav/main/footer).

## Help & literacy

9. Help dialog (`?` topbar + footer buttons, `?` key): how to read
   verdicts/scores, blast ladder, MTTD/censoring, CIs, ledger ids.
10. Keyboard shortcut reference inside the dialog (Alt+1–9, arrows,
    `/`, `?`).
11. Guided-journey copy explains every step executes a recorded run
    (nothing is a sample/cache).
12. Empty states with next-action guidance on Simulate, Compare,
    Sensitivity, Campaign, Playbook (replacing blank panels).

## Accessibility

13. Tablist semantics: roles, `aria-selected`, `aria-labelledby`.
14. Arrow/Home/End keyboard navigation in the tab rail.
15. Alt+1…9 direct tab switching.
16. `/` focuses the active tab's filter (agents/research/ledger/design).
17. `aria-live="polite"` on every status message span.
18. Canvas `role="img"` + aria-labels on all static charts and the
    JS-created sim gauge/blast/sparkline.
19. Chart label fonts raised 10px → 11px (blast ladder, monitor,
    consumption charts).
20. `:focus-visible` outlines everywhere (from prior pass, retained).
21. `prefers-reduced-motion` disables transitions and smooth scroll.
22. Mobile overflow fixes (`.grow` minmax) for narrow viewports.

## Storytelling narratives (per-tab assessment summaries)

23. Shared `storyCard` component: eyebrow, headline verdict, evidence
    body, next-action buttons.
24. Simulate narrative: pass/fail headline naming the scenario, layers
    held vs needed (margin), weakest layers with remediation, cascade
    walk, swarm detection line; CTA differs pass vs fail (playbook vs
    sensitivity).
25. Simulate KPI tiles (score, loss, layers held/need/margin, SLA,
    blast end) above the charts.
26. Guardrail graded-detail table (per-layer HELD/BROKE, strength %,
    remediation) consuming `guardrail_detail`.
27. Compare narrative: leader + whether the paired CI excludes zero
    (significance verdict in plain language).
28. Sensitivity narrative: load-bearing control with runner-up margin
    and tie warning.
29. Campaign narrative: pass rate with Wilson CI, weakest dimension
    value, coverage counts.
30. Playbook narrative: pass-rate headline, worst cell, most-broken
    layer across the sweep.
31. Playbook broken-layers frequency chart (new canvas `#pb-broken`).
32. Worst-cells chart relabeled as a top-10 slice pointing at the
    complete report below it.
33. A2A narrative: funnel counts per stage, benign-blocked FP cost,
    paper-only assurance sentence.
34. Consumption one-liner: local exact counters vs Fox-Dash range
    totals in plain language.
35. Monitor completion sentence: detected/peak/SLA in plain language
    atop the stream summary.
36. Research coverage story banner: biggest topic gap + not-modeled
    count, pointing at the Plan of Action.
37. Ledger relative time ("3m ago") beside absolute timestamps.
38. Story next-action buttons deep-link tabs (playbook, ledger,
    sensitivity run) from every narrative.

## Assessment discoverability

39. Agent posture chips (Hardened/Guarded/Basic/Unguarded from control
    counts) in the registry table.
40. Agent filter search (id/name/topology/isolation).
41. Agent row click loads the agent into Simulate/Playbook/Planner/
    Monitor selects and jumps to Simulate (cross-tab continuity).
42. Design-docs filter search (parity with Research library).
43. Ledger batch + free-text search filters were already present;
    counts now show recorded vs matched totals.
44. Playbook "Show results" retitled to its true semantics (ledger
    replay + hash verification) — no more sample-result confusion.
45. Planner phase results embed the full phase `report_md` (details
    block), not only a worst-3 sample.

## Robustness of interaction

46. `api()` bounded by a 600s AbortController timeout with a clear
    error instead of an infinite hang.
47. Run buttons disabled while in flight (simulate, sensitivity,
    campaign, playbook + force, planner) on success *and* error paths —
    no duplicate ledger burns from double-clicks.
48. Invalid numeric inputs visibly marked (red border + range tooltip)
    instead of silently clamped.
49. Invalid detector thresholds visibly marked (no silent swap to
    server defaults while the user believes theirs applied).
50. Sticky table headers inside scroll containers.
51. Scroll-capped tables (560px) so long result tables don't hijack
    page flow.
52. Sparkline peak/ticks annotation.
53. Print stylesheet: chrome hidden, single column, card shadows off —
    assessment pages print as reports.

## Wiring & tests

54. All story components consume existing structured payloads
    (`guardrail_detail`, `swarm_detail`, `by_scenario/by_cascade`,
    paired compare stats, detector metrics) — no backend changes
    required for this pass.
55. Integration test asserts every new UI surface id/function exists
    in the served HTML/JS (`ui_storytelling_surfaces_present`).
56. Headless-Chromium QA across Agents (journey), Simulate (story +
    KPI + guardrail detail), Playbook (story + broken-layers chart +
    full report), Compare, Ledger — zero console errors.

Deferred (noted, not hidden): chart hover tooltips, sortable tables,
multi-select ledger compare UI, server-side preference sync.
