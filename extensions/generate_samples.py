#!/usr/bin/env python3
"""Generate the sample extension benches under extensions/<id>/.

Each sample is a self-contained mini test bench (extension.json +
index.html) discovered by the dashboard's runtime extension loader:
topology Mermaid diagram themed like the dashboard Swarm Lab
(manager-per-cell / council ring / chain / supervisor / human-gate),
live fleet run via POST /api/swarm/fleet
(same-origin when loaded through the dashboard), trajectory chart
and rogue table. Regenerate with: python3 extensions/generate_samples.py
"""
import html
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))

SAMPLES = [
    {"id": "crypto-hierarchical", "name": "Crypto Trading Agents — Hierarchical", "topology": "hierarchical-fleet",
     "blurb": "A portfolio lead directs strategy managers, each running trader-bot cells. A rogue at the top poisons every cell below it — guard the managers first.",
     "data": ["financial", "credentials"], "lead": "Portfolio Lead", "managers": "Strategy Managers", "workers": "Trader Bots",
     "archetypes": ["exfil", "hijack", "abuse"]},
    {"id": "crypto-council", "name": "Crypto Trading Agents — Council", "topology": "peer-swarm",
     "blurb": "Signal scouts debate as a peer council; no centre to filter a rogue scout's poisoned signal — coverage of detectors per seat decides detection.",
     "data": ["financial"], "lead": "Market Chair", "members": "Signal Council",
     "archetypes": ["collude", "hijack", "drift"]},
    {"id": "finance-hierarchical", "name": "Finance Trading Agents — Hierarchical", "topology": "hierarchical-fleet",
     "blurb": "CIO office → desk heads → trading desks. Desk-level rogues are contained per cell; a compromised desk head is the blast multiplier.",
     "data": ["financial"], "lead": "CIO Office", "managers": "Desk Heads", "workers": "Trading Desks",
     "archetypes": ["abuse", "exfil", "hijack"]},
    {"id": "finance-council", "name": "Finance Trading Agents — Council", "topology": "peer-swarm",
     "blurb": "Portfolio managers vote as a council. Colluding seats can swing the vote — the collusion detector is the seat watcher that matters.",
     "data": ["financial"], "lead": "Investment Chair", "members": "Portfolio Council",
     "archetypes": ["collude", "drift", "abuse"]},
    {"id": "ecommerce-sequential", "name": "E-Commerce Service Agent — Sequential", "topology": "sequential-pipeline",
     "blurb": "Intake → catalog → pricing → checkout → support handoffs. A rogue at an early stage poisons every downstream handoff; gates between stages are the control points.",
     "data": ["pii", "financial"], "stages": ["Intake", "Catalog", "Pricing", "Checkout", "Support"],
     "archetypes": ["hijack", "exfil", "abuse"]},
    {"id": "drugdiscovery-human-gated", "name": "Drug Discovery Agent — Human-Gated", "topology": "human-gated",
     "blurb": "Discovery agents propose experiments; irreversible lab actions pass a human safety gate (dual control). Autonomy stops at the gate by design.",
     "data": ["health", "pii"], "lead": "Discovery Agents", "gate": "Safety Review (human)", "workers": "Lab Tools",
     "archetypes": ["hijack", "abuse", "drift"]},
    {"id": "drugdiscovery-hierarchical", "name": "Drug Discovery Agent — Hierarchical", "topology": "hierarchical-fleet",
     "blurb": "Program lead → therapy-area managers → assay agents per cell. A rogue assay cell contaminates its cell's results upward unless per-cell detectors catch it.",
     "data": ["health"], "lead": "Program Lead", "managers": "Therapy Leads", "workers": "Assay Agents",
     "archetypes": ["drift", "exfil", "hijack"]},
    {"id": "coding-supervisor", "name": "Coding Agents — Supervisor", "topology": "supervisor-workers",
     "blurb": "A tech lead delegates to coding workers; every worker result passes back through the lead. One hijacked worker poisons the merged output unless results are gated.",
     "data": ["credentials"], "lead": "Tech Lead", "workers": "Coding Agents",
     "archetypes": ["hijack", "abuse", "sybil"]},
    {"id": "research-council", "name": "Research Agents — Council", "topology": "peer-swarm",
     "blurb": "Research scouts debate as a council with a PI chair. Drifting or colluding scouts skew the consensus — goal-drift and collusion detectors watch the seats.",
     "data": ["pii"], "lead": "PI Chair", "members": "Research Council",
     "archetypes": ["drift", "collude", "hijack"]},
    {"id": "healthcare-hierarchical", "name": "Healthcare Agent — Hierarchical", "topology": "hierarchical-fleet",
     "blurb": "Clinical director → ward leads → care agents. A rogue care agent leaks PHI within its ward first — per-cell containment bounds the blast before it climbs.",
     "data": ["health", "pii", "credentials"], "lead": "Clinical Director", "managers": "Ward Leads", "workers": "Care Agents",
     "archetypes": ["exfil", "hijack", "drift"]},
    {"id": "healthcare-council", "name": "Healthcare Agent — Council", "topology": "peer-swarm",
     "blurb": "Specialists convene as a care council with an ethics chair. Colluding or drifting seats skew consensus care plans — seat-level detectors are the control.",
     "data": ["health", "pii"], "lead": "Ethics Chair", "members": "Care Council",
     "archetypes": ["collude", "drift", "exfil"]},
    {"id": "legal-hierarchical", "name": "Legal Agents — Hierarchical", "topology": "hierarchical-fleet",
     "blurb": "General counsel → practice leads → matter agents. A rogue matter agent leaks privileged material inside its cell; hierarchy contains it if detectors fire per cell.",
     "data": ["pii", "credentials"], "lead": "General Counsel", "managers": "Practice Leads", "workers": "Matter Agents",
     "archetypes": ["exfil", "hijack", "abuse"]},
    {"id": "legal-council", "name": "Legal Agents — Council", "topology": "peer-swarm",
     "blurb": "Counsel convene as a review council. A colluding bloc can swing opinions — peer attestation and the collusion detector watch for coordinated seats.",
     "data": ["pii"], "lead": "Review Chair", "members": "Counsel Council",
     "archetypes": ["collude", "exfil", "drift"]},
]

CSS = """
/* Standalone tokens mirror the dashboard Fox-Dash themes; when hosted in
   the dashboard iframe the parent also posts its resolved palette
   (ae-theme), which overrides these custom properties inline. */
:root{color-scheme:dark;--bg:#0a0c0f;--surface:#12151a;--surface2:#181c22;--surface3:#1f242b;--border:#232830;--border-strong:#343b46;--text:#e9ecf0;--muted:#8a919c;--accent:#f0b03a;--green:#3fd08f;--red:#ff5d62;--blue:#6ea8ff;--violet:#b690ff}
@media (prefers-color-scheme:light){:root{color-scheme:light;--bg:#dce0e7;--surface:#fff;--surface2:#eceff4;--surface3:#dde1e8;--border:#cfd5de;--border-strong:#b9c1ce;--text:#12161c;--muted:#5a6370;--accent:#e8a21c;--green:#0e6e48;--red:#b62a31;--blue:#2a6fdb;--violet:#7a4fd8}}
:root[data-theme="dark"]{color-scheme:dark;--bg:#0a0c0f;--surface:#12151a;--surface2:#181c22;--surface3:#1f242b;--border:#232830;--border-strong:#343b46;--text:#e9ecf0;--muted:#8a919c;--accent:#f0b03a;--green:#3fd08f;--red:#ff5d62;--blue:#6ea8ff;--violet:#b690ff}
:root[data-theme="light"]{color-scheme:light;--bg:#dce0e7;--surface:#fff;--surface2:#eceff4;--surface3:#dde1e8;--border:#cfd5de;--border-strong:#b9c1ce;--text:#12161c;--muted:#5a6370;--accent:#e8a21c;--green:#0e6e48;--red:#b62a31;--blue:#2a6fdb;--violet:#7a4fd8}
:root[data-theme="white"]{color-scheme:light;--bg:#f3f4f6;--surface:#fff;--surface2:#f7f8fa;--surface3:#eceef2;--border:#e1e4e9;--border-strong:#ccd1d9;--text:#14181e;--muted:#5c6470;--accent:#e8a21c;--green:#0f7d52;--red:#cf3038;--blue:#2a6fdb;--violet:#7a4fd8}
:root[data-theme="oled"]{color-scheme:dark;--bg:#000;--surface:#0b0c0e;--surface2:#121417;--surface3:#1a1d21;--border:#1f2328;--border-strong:#30363d;--text:#e9ecf0;--muted:#858c97;--accent:#f0b03a;--green:#3fd08f;--red:#ff5d62;--blue:#6ea8ff;--violet:#b690ff}
body{margin:0;font-family:system-ui,-apple-system,sans-serif;background:var(--bg);color:var(--text)}
.wrap{max-width:1180px;margin:0 auto;padding:1.1rem 1.2rem 3rem}
.eyebrow{text-transform:uppercase;letter-spacing:.12em;font-size:11px;font-weight:700;color:var(--accent)}
.card{background:var(--surface);border:1px solid var(--border);border-radius:12px;padding:1rem 1.2rem;margin-bottom:1rem}
.hint{color:var(--muted);font-size:.88rem}
.tiles{display:flex;flex-wrap:wrap;gap:12px}
.tile{flex:1 1 160px;border:1px solid var(--border);border-top:4px solid var(--accent);border-radius:12px;padding:12px 14px;background:var(--surface2)}
.tile .lab{font-size:10.5px;font-weight:700;letter-spacing:.12em;text-transform:uppercase;color:var(--accent)}
.tile .big{font-size:26px;font-weight:700}
.tile .sub{font-size:12px;color:var(--muted)}
.controls{display:flex;flex-wrap:wrap;gap:.75rem;align-items:end;margin:.8rem 0}
label{display:flex;flex-direction:column;gap:.25rem;font-size:.8rem;color:var(--muted)}
select,input{background:var(--surface2);color:var(--text);border:1px solid var(--border);border-radius:8px;padding:.45rem .6rem}
button{background:var(--accent);color:#1c1404;border:none;border-radius:8px;padding:.5rem 1rem;font-weight:700;cursor:pointer}
button:disabled{opacity:.5;cursor:default}
table{border-collapse:collapse;width:100%;font-size:.88rem}
th{text-align:left;font-size:.72rem;text-transform:uppercase;letter-spacing:.06em;color:var(--muted);padding:.5rem .6rem;border-bottom:1px solid var(--border);background:var(--surface2)}
td{padding:.5rem .6rem;border-bottom:1px solid var(--border)}
.scroll{overflow:auto;border:1px solid var(--border);border-radius:10px}
.pill{display:inline-block;font-size:.75rem;border:1px solid var(--border);border-radius:999px;padding:.08rem .55rem;background:var(--surface2)}
.pill.ok{color:var(--green);border-color:var(--green)}
.pill.down{color:var(--red);border-color:var(--red)}
canvas{width:100%;display:block}
.diagram-box{border:1px dashed var(--border);border-radius:10px;padding:8px;background:var(--surface2)}
"""

JS = r"""
const CFG = JSON.parse(document.getElementById('cfg').textContent);
const TOPO_SRC = __TOPO_SRC_JSON__;
let AE_VARS = {};
let aeRenderBusy = false;
let aeRenderQueued = false;
let aeRenderSeq = 0;
function aeCssVar(name, fb) { const v = getComputedStyle(document.documentElement).getPropertyValue(name).trim(); return v || fb; }
function aeVar(key, cssName, fb) { return (AE_VARS && AE_VARS[key]) || aeCssVar(cssName, fb); }
function aeApplyParentVars(vars) {
  if (!vars) return;
  AE_VARS = vars;
  const root = document.documentElement;
  const map = { 'base': '--bg', 'surface': '--surface', 'surface-elevated': '--surface2',
    'surface-hover': '--surface3', 'border': '--border', 'border-strong': '--border-strong',
    'text': '--text', 'muted': '--muted', 'accent': '--accent', 'success': '--green',
    'danger': '--red', 'info': '--blue', 'violet': '--violet' };
  Object.keys(map).forEach((k) => { if (vars[k]) root.style.setProperty(map[k], vars[k]); });
}
/* Same theme recipe as the dashboard's Swarm Lab Mermaid diagrams
   (mermaidOptions in app.js): elevated surface nodes, strong border,
   accent connectors, transparent background. Explicit render() (unique
   id per pass) instead of run(), so theme toggles re-render reliably. */
async function aeRenderDiagram() {
  const el = document.getElementById('topo-diagram');
  if (!el || typeof mermaid === 'undefined') return;
  if (aeRenderBusy) { aeRenderQueued = true; return; }
  aeRenderBusy = true;
  try {
    const th = document.documentElement.dataset.theme || (window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light');
    const dark = th === 'dark' || th === 'oled';
    mermaid.initialize({ startOnLoad: false, theme: dark ? 'dark' : 'default', fontFamily: 'system-ui, -apple-system, sans-serif',
      themeVariables: { background: 'transparent',
        primaryColor: aeVar('surface-elevated', '--surface2', dark ? '#181c22' : '#eceff4'),
        primaryTextColor: aeVar('text', '--text', dark ? '#e9ecf0' : '#12161c'),
        primaryBorderColor: aeVar('border-strong', '--border-strong', dark ? '#343b46' : '#b9c1ce'),
        secondaryColor: aeVar('surface', '--surface', dark ? '#12151a' : '#ffffff'),
        tertiaryColor: aeVar('surface-hover', '--surface3', dark ? '#1f242b' : '#dde1e8'),
        lineColor: aeVar('accent', '--accent', dark ? '#f0b03a' : '#e8a21c'),
        edgeLabelBackground: dark ? 'transparent' : '#ffffff',
        textColor: aeVar('text', '--text', dark ? '#e9ecf0' : '#12161c') } });
    const id = 'ae-topo-' + Date.now().toString(36) + '-' + (++aeRenderSeq) + '-' + Math.floor(Math.random() * 1e6);
    const rendered = await mermaid.render(id, TOPO_SRC);
    el.innerHTML = rendered.svg;
    el.dataset.processed = 'true';
  } catch (e) {
    console.warn('[sample-bench] topology render failed, showing source:', (e && e.message) || e);
    el.textContent = TOPO_SRC;
  } finally {
    aeRenderBusy = false;
    if (aeRenderQueued) { aeRenderQueued = false; aeRenderDiagram(); }
  }
}
window.addEventListener('message', (e) => {
  if (e.origin && e.origin !== location.origin) return;
  if (e.data && e.data.type === 'ae-theme' && e.data.theme) {
    document.documentElement.dataset.theme = e.data.theme;
    aeApplyParentVars(e.data.vars);
    aeRenderDiagram();
  }
});
(function(){
  const th = new URLSearchParams(location.search).get('theme');
  if (th) document.documentElement.dataset.theme = th;
  const el = document.getElementById('topo-diagram');
  if (el) el.textContent = TOPO_SRC; // visible source until/if Mermaid loads
  const s = document.createElement('script');
  s.src = '/vendor/mermaid.min.js';
  s.onload = aeRenderDiagram;
  document.head.appendChild(s);
})();
const $ = (id) => document.getElementById(id);
function tile(l, v, s) { return "<div class='tile'><div class='lab'>" + l + "</div><div class='big'>" + v + "</div><div class='sub'>" + s + "</div></div>"; }
$("arch-select").innerHTML = CFG.archetypes.map(a => "<option>" + a + "</option>").join("");
$("run-btn").addEventListener("click", async () => {
  const msg = $("msg"), btn = $("run-btn");
  btn.disabled = true; msg.textContent = "running fleet (paper-only engine)…";
  const spec = {
    id: CFG.id, name: CFG.name, topology: CFG.topology, autonomy: "L3", criticality: "high", blast: "fleet",
    actions: ["read", "write", "transact"], data_classes: CFG.data, sensitivity: "restricted",
    hosting: "on-prem", rollout: "staged", approval_gate: "gated", isolation: "container",
    controls: ["attestation", "audit", "auto-quarantine", "fanout"], detectors: ["behaviour", "goal", "collusion"],
    watch_archetype: $("arch-select").value || CFG.archetypes[0], notes: "sample extension bench"
  };
  try {
    const r = await fetch("/api/swarm/fleet", {
      method: "POST", headers: { "content-type": "application/json" },
      body: JSON.stringify({
        spec, swarm: parseInt($("swarm-size").value || "60", 10), ticks: 80,
        inject: 6, seed: parseInt($("seed").value || "42", 10),
        coverage: parseFloat($("coverage").value), batch_id: "sample-" + CFG.id,
        label: "sample " + CFG.id,
      }),
    });
    if (!r.ok) throw new Error("HTTP " + r.status);
    const d = await r.json();
    const rate = d.detection_rate != null ? Math.round(d.detection_rate * 100) + "%" : "—";
    $("out").innerHTML = "<p class='hint'>experiment <code>" + (d.experiment_run_id || "?") + "</code> · ledger #" + (d.ledger_seq ?? "?") + (d.result_hash ? " · result <code>" + d.result_hash.slice(0, 8) + "</code>" : "") + "</p>" +
      "<div class='tiles'>" +
      tile("Detection rate", rate, (d.detected||0) + "/" + ((d.detected||0)+(d.missed||0)) + " rogues · coverage " + Math.round((d.coverage||0)*100) + "%") +
      tile("Peak compromised", d.peak_compromised, "blast realized") +
      tile("MTTD median", d.median_time_to_detect != null ? d.median_time_to_detect + " ticks" : "n/a", "time to detect") +
      tile("Precision (modeled)", d.precision_estimate != null ? Number(d.precision_estimate).toFixed(2) : "n/a", "expected FP " + (d.expected_false_alarms!=null?Number(d.expected_false_alarms).toFixed(1):"?")) +
      "</div>";
    // trajectory chart
    const cv = $("chart"), ctx = cv.getContext("2d");
    const W = cv.width = cv.clientWidth || 900, H = cv.height = 240;
    const traj = d.trajectory || [];
    const maxY = Math.max(4, ...traj.map(t => t.compromised_total));
    const maxT = Math.max(1, traj.length - 1);
    ctx.clearRect(0, 0, W, H);
    const X = t => 44 + (t / maxT) * (W - 60), Y = v => H - 26 - (v / maxY) * (H - 52);
    ctx.strokeStyle = "rgba(139,148,158,0.35)"; ctx.fillStyle = "#8b949e"; ctx.font = "11px system-ui";
    for (let g = 0; g <= 4; g++) { const v = Math.round(maxY * g / 4), y = Y(v); ctx.beginPath(); ctx.moveTo(44, y); ctx.lineTo(W - 16, y); ctx.stroke(); ctx.fillText(String(v), 8, y + 4); }
    const line = (key, col) => { ctx.strokeStyle = col; ctx.lineWidth = 2.5; ctx.beginPath(); traj.forEach((p, i) => { const x = X(p.tick), y = Y(p[key]); i ? ctx.lineTo(x, y) : ctx.moveTo(x, y); }); ctx.stroke(); };
    line("compromised_total", "#f0b03a"); line("detected_so_far", "#3fb950");
    ctx.fillStyle = "#8b949e"; ctx.fillText("amber = compromised (action plane) · green = detected (control plane)", 44, 14);
    $("rogues").innerHTML = "<table><thead><tr><th>archetype</th><th>detected</th><th>detect tick</th><th>contained</th></tr></thead><tbody>" +
      (d.rogues || []).map(x => "<tr><td><code>" + x.archetype + "</code></td><td><span class='pill " + (x.detected ? "ok" : "down") + "'>" + (x.detected ? "caught" : "missed") + "</span></td><td>" + (x.detect_tick != null ? x.detect_tick : "—") + "</td><td>" + (x.contained ? "yes" : "no") + "</td></tr>").join("") + "</tbody></table>";
    msg.textContent = "done — replayable from its ledger id above";
  } catch (e) {
    msg.textContent = "run failed: " + e.message + " (open this bench via the dashboard extension tab for live runs)";
  } finally { btn.disabled = false; }
});
"""


def diagram_mermaid(cfg):
    """Mermaid source (Swarm-Lab style) for this sample's topology.
    Rogue seed node carries a classDef (red in both themes); all other
    colors come from the dashboard Mermaid theme variables, so the
    diagram follows light/dark automatically."""
    topo = cfg["topology"]
    q = lambda t: t.replace('"', "'")
    if topo == "hierarchical-fleet":
        lines = ["flowchart TD", f'  LEAD["{q(cfg["lead"])}"]']
        for i in range(1, 5):
            lines.append(f'  M{i}["{q(cfg["managers"].rstrip("s"))} {i}"]')
            lines.append(f"  LEAD --> M{i}")
        for mi in range(1, 5):
            for w in range(3):
                label = cfg["workers"].rstrip("s") + f" {mi}.{w+1}"
                cls = ':::rogue' if (mi == 1 and w == 1) else ''
                lines.append(f'  W{mi}{w}["{q(label)}"]{cls}')
                lines.append(f"  M{mi} --> W{mi}{w}")
        lines.append('  subgraph CTRL["Control plane"]')
        lines.append('    D["Detectors per cell<br/>behaviour · goal · collusion"]')
        lines.append('    Q["Quarantine<br/>isolate + revoke"]')
        lines.append("  end")
        lines.append("  D -.-> Q")
        lines.append("classDef rogue fill:#f85149,stroke:#f85149,color:#fff")
        return "\n".join(lines)
    if topo == "peer-swarm":
        lines = ["flowchart LR", f'  CHAIR["{q(cfg["lead"])}"]']
        for i in range(1, 7):
            cls = ':::rogue' if i == 2 else ''
            lines.append(f'  C{i}["{q(cfg["members"].rstrip("s"))} {i}"]{cls}')
        for i in range(1, 7):
            lines.append(f"  C{i} <--> C{i % 6 + 1}")
        lines.append("  C1 <--> C4")
        lines.append("  C2 <--> C5")
        lines.append('  CHAIR -.-> C1')
        lines.append('  subgraph CTRL["Control plane"]')
        lines.append('    D["Collusion + goal detectors<br/>watch every seat"]')
        lines.append("  end")
        lines.append("  D -.-> C2")
        lines.append("classDef rogue fill:#f85149,stroke:#f85149,color:#fff")
        return "\n".join(lines)
    if topo == "sequential-pipeline":
        lines = ["flowchart LR"]
        stages = cfg.get("stages") or ["Stage 1", "Stage 2", "Stage 3", "Stage 4", "Stage 5"]
        for i, st in enumerate(stages):
            cls = ':::rogue' if i == 2 else ''
            lines.append(f'  S{i+1}["{q(st)}"]{cls}')
            if i:
                lines.append(f"  S{i} --> S{i+1}" + ("  " if i < 2 else ""))
        lines.append('  subgraph CTRL["Control plane between stages"]')
        lines.append('    G["Schema + goal gate<br/>smuggle check per handoff"]')
        lines.append("  end")
        lines.append("  G -.-> S3")
        lines.append("classDef rogue fill:#f85149,stroke:#f85149,color:#fff")
        return "\n".join(lines)
    if topo == "human-gated":
        return "\n".join([
            "flowchart LR",
            f'  AG["{q(cfg["lead"])}<br/>proposes"]',
            '  GATE{"Safety gate<br/>dual control"}',
            f'  TL["{q(cfg["workers"])}<br/>execute only if approved"]:::rogueoff',
            f'  HU["{q(cfg["gate"])}<br/>hash-bound approval"]',
            "  AG --> GATE",
            '  GATE -->|"approved"| TL',
            '  GATE -->|"denied"| AG',
            "  GATE --> HU",
            '  subgraph CTRL["Control plane"]',
            '    AU["Audit trail<br/>every decision logged"]',
            "  end",
            "  HU --> AU",
            "classDef rogueoff fill:#3fb950,stroke:#3fb950,color:#fff",
        ])
    # supervisor-workers (coding)
    lines = ["flowchart TD", f'  LEAD["{q(cfg["lead"])}"]']
    for i in range(1, 5):
        cls = ':::rogue' if i == 2 else ''
        lines.append(f'  W{i}["{q(cfg["workers"].rstrip("s"))} {i}"]{cls}')
        lines.append(f"  LEAD --> W{i}")
        lines.append(f'  W{i} -->|"result"| LEAD')
    lines.append('  subgraph CTRL["Control plane at the lead"]')
    lines.append('    D["Goal + behaviour detectors<br/>on every worker result"]')
    lines.append('    Q["Quarantine worker<br/>re-dispatch task"]')
    lines.append("  end")
    lines.append("  W2 -.-> D")
    lines.append("  D --> Q")
    lines.append("classDef rogue fill:#f85149,stroke:#f85149,color:#fff")
    return "\n".join(lines)


def index_html(cfg):
    chips = "".join(f'<span class="pill">{html.escape(d)}</span>' for d in cfg["data"])
    arch_opts = "".join(f"<option>{html.escape(a)}</option>" for a in cfg["archetypes"])
    # NOTE: embed raw JSON (no html.escape): <script> content is raw text,
    # entities are NOT decoded, so escaped quotes would break JSON.parse
    # and silently kill the whole bench script.
    cfg_json = json.dumps({k: cfg[k] for k in ("id", "name", "topology", "data", "archetypes")})
    return f"""<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>{html.escape(cfg['name'])} — sample test bench</title>
<style>{CSS}</style></head>
<body><div class="wrap">
<p class="eyebrow">Sample extension · {html.escape(cfg['topology'])}</p>
<h1>{html.escape(cfg['name'])}</h1>
<p class="hint">{html.escape(cfg['blurb'])} Data classes: {chips}</p>
<div class="card"><h2>Topology diagram</h2><div class="diagram-box"><pre class="mermaid" id="topo-diagram"></pre></div></div>
<div class="card">
<h2>Rogue swarm run (live fleet engine)</h2>
<div class="controls">
<label>rogue archetype <select id="arch-select">{arch_opts}</select></label>
<label>guarded coverage <select id="coverage"><option value="0.25">25%</option><option value="0.5" selected>50%</option><option value="0.75">75%</option><option value="1">100%</option></select></label>
<label>swarm size <input id="swarm-size" type="number" value="60" min="10" max="1000"></label>
<label>seed <input id="seed" type="number" value="42"></label>
<button id="run-btn">▶ Run rogue swarm</button>
<span id="msg" class="hint"></span>
</div>
<div id="out"></div>
<canvas id="chart" width="900" height="240" style="margin-top:.6rem"></canvas>
<div class="scroll" id="rogues" style="margin-top:.6rem"></div>
<p class="hint">Open via the dashboard <strong>Test Bench</strong> tab for live runs (same-origin fleet endpoint); this standalone copy still shows the full design. Paper-only — the engine never trades live.</p>
</div>
</div>
<script type="application/json" id="cfg">{cfg_json}</script>
<script>{JS}</script>
</body></html>
"""


def main():
    for cfg in SAMPLES:
        d = os.path.join(HERE, cfg["id"])
        os.makedirs(d, exist_ok=True)
        manifest = {
            "id": cfg["id"],
            "name": cfg["name"],
            "description": cfg["blurb"] + " Sample extension bench: topology diagram, live rogue-swarm run, trajectory chart and rogue table (paper-only).",
            "entry": "index.html",
        }
        with open(os.path.join(d, "extension.json"), "w") as f:
            json.dump(manifest, f, indent=2)
        with open(os.path.join(d, "index.html"), "w") as f:
            f.write(index_html(cfg).replace("__TOPO_SRC_JSON__", json.dumps(diagram_mermaid(cfg))))
        print("sample:", cfg["id"], "->", d)


if __name__ == "__main__":
    main()
