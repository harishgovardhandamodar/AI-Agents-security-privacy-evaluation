#!/usr/bin/env python3
"""Generate the sample extension benches under extensions/<id>/.

Each sample is a self-contained mini test bench (extension.json +
index.html) discovered by the dashboard's runtime extension loader:
topology SVG diagram (manager-per-cell / council ring / chain /
supervisor / human-gate), live fleet run via POST /api/swarm/fleet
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
:root{--bg:#0d1117;--surface:#161b22;--surface2:#1c2128;--border:#30363d;--text:#e6edf3;--muted:#8b949e;--accent:#f0b03a;--green:#3fb950;--red:#f85149;--blue:#6ea8ff;--violet:#b690ff}
@media (prefers-color-scheme:light){:root{--bg:#f4f6f9;--surface:#fff;--surface2:#eceff4;--border:#cfd5de;--text:#12161c;--muted:#5a6370;--accent:#e8a21c;--green:#0e6e48;--red:#b62a31;--blue:#2a6fdb;--violet:#7a4fd8}}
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


def node(x, y, label, fill="#e8edf4", stroke="#5a6370", r=17, tcol="#12161c", fs=12):
    return (f'<circle cx="{x}" cy="{y}" r="{r}" fill="{fill}" stroke="{stroke}" stroke-width="1.6"/>'
            f'<text x="{x}" y="{y + r + 17}" font-size="{fs}" text-anchor="middle" fill="#8b949e" font-family="system-ui">{html.escape(label)}</text>')


def edge(x1, y1, x2, y2, hot=False):
    col = "#f0b03a" if hot else "#8b949e"
    w = 2.4 if hot else 1.4
    return f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{col}" stroke-width="{w}"/>'


def diagram_svg(cfg):
    topo = cfg["topology"]
    parts = ['<svg viewBox="0 0 900 360" width="100%" role="img" aria-label="topology diagram">']
    # control box
    parts.append('<rect x="24" y="252" width="300" height="78" rx="10" fill="none" stroke="#3fb950" stroke-width="1.6" stroke-dasharray="6 5"/>')
    parts.append('<text x="36" y="274" font-size="13" font-weight="700" fill="#3fb950" font-family="system-ui">Control plane: detectors + caps</text>')
    parts.append('<text x="36" y="296" font-size="12" fill="#8b949e" font-family="system-ui">behaviour · goal · collusion — watches every edge below</text>')
    parts.append('<text x="36" y="316" font-size="12" fill="#8b949e" font-family="system-ui">quarantine contains a caught seed before it spreads</text>')
    if topo == "hierarchical-fleet":
        lead = (450, 52)
        mgrs = [(180, 150), (370, 150), (560, 150), (750, 150)]
        workers = []
        for mi, (mx, my) in enumerate(mgrs):
            for w in range(3):
                workers.append((mx - 52 + w * 52, 262))
        for (mx, my) in mgrs:
            parts.append(edge(lead[0], lead[1] + 16, mx, my - 16))
        for wi, (wx, wy) in enumerate(workers):
            mx, my = mgrs[wi // 3]
            hot = wi == 1
            parts.append(edge(mx, my + 16, wx, wy - 16, hot))
        parts.append(node(*lead, cfg["lead"], "#f0b03a", "#f0b03a", 19, fs=13))
        for idx, (mx, my) in enumerate(mgrs):
            parts.append(node(mx, my, f"{cfg['managers'].rstrip('s')} {idx+1}", "#ffd666", "#b8860b", 17, fs=11))
        for wi, (wx, wy) in enumerate(workers):
            if wi == 1:
                parts.append(node(wx, wy, "rogue seed", "#f85149", "#f85149", 15, "#ffffff", 11))
            else:
                parts.append(node(wx, wy, cfg["workers"].rstrip("s")[:12], "#e8edf4", "#5a6370", 14, fs=10))
    elif topo == "peer-swarm":
        import math
        cx, cy, RX, RY = 470, 175, 330, 115
        pts = []
        for i in range(8):
            a = (i / 8) * math.pi * 2 - math.pi / 2
            pts.append((cx + math.cos(a) * RX, cy + math.sin(a) * RY))
        for i in range(8):
            parts.append(edge(*pts[i], *pts[(i + 1) % 8]))
            parts.append(edge(*pts[i], *pts[(i + 3) % 8]))
        parts.append(edge(cx, cy, *pts[2], hot=True))
        for i, (x, y) in enumerate(pts):
            if i == 2:
                parts.append(node(x, y, "rogue seed", "#f85149", "#f85149", 16, "#ffffff", 11))
            else:
                parts.append(node(x, y, f"{cfg['members'].rstrip('s')} {i+1}", "#e8edf4", "#5a6370", 15, fs=10))
        parts.append(node(cx, cy, cfg["lead"], "#f0b03a", "#f0b03a", 20, fs=12))
    elif topo == "sequential-pipeline":
        stages = cfg.get("stages") or ["Stage 1", "Stage 2", "Stage 3", "Stage 4", "Stage 5"]
        xs = [110 + i * 170 for i in range(len(stages))]
        for i in range(len(stages) - 1):
            parts.append(edge(xs[i] + 34, 150, xs[i + 1] - 34, 150, hot=(i == 1)))
        for i, x in enumerate(xs):
            if i == 2:
                parts.append(node(x, 150, stages[i] + " (rogue)", "#f85149", "#f85149", 19, "#ffffff", 12))
            else:
                parts.append(node(x, 150, stages[i], "#e8edf4", "#5a6370", 19, fs=12))
        parts.append('<text x="450" y="235" font-size="13" text-anchor="middle" fill="#8b949e" font-family="system-ui">poison enters at one stage and flows downstream through every handoff</text>')
    elif topo == "human-gated":
        parts.append(node(170, 150, cfg["lead"], "#e8edf4", "#5a6370", 20, fs=12))
        parts.append('<path d="M420 105 L480 150 L420 195 L360 150 Z" fill="#ffd666" stroke="#b8860b" stroke-width="1.6"/>')
        parts.append(f'<text x="420" y="146" font-size="12" font-weight="700" text-anchor="middle" fill="#12161c" font-family="system-ui">{html.escape(cfg["gate"])}</text>')
        parts.append(f'<text x="420" y="164" font-size="11" text-anchor="middle" fill="#12161c" font-family="system-ui">dual control</text>')
        parts.append(node(690, 150, cfg["workers"], "#f85149", "#f85149", 20, "#ffffff", 12))
        parts.append(edge(192, 150, 352, 150))
        parts.append(edge(488, 150, 668, 150, hot=True))
        parts.append('<text x="280" y="138" font-size="12" text-anchor="middle" fill="#8b949e" font-family="system-ui">proposes</text>')
        parts.append('<text x="575" y="138" font-size="12" text-anchor="middle" fill="#8b949e" font-family="system-ui">only if approved</text>')
    else:  # supervisor-workers (coding)
        parts.append(node(450, 70, cfg["lead"], "#f0b03a", "#f0b03a", 21, fs=13))
        workers = [(180, 240), (370, 240), (560, 240), (750, 240)]
        for wi, (wx, wy) in enumerate(workers):
            parts.append(edge(450, 92, wx, wy - 18, hot=(wi == 1)))
            if wi == 1:
                parts.append(node(wx, wy, "rogue worker", "#f85149", "#f85149", 17, "#ffffff", 11))
            else:
                parts.append(node(wx, wy, cfg["workers"].rstrip("s"), "#e8edf4", "#5a6370", 17, fs=11))
    parts.append("</svg>")
    return "".join(parts)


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
<div class="card"><h2>Topology diagram</h2><div class="diagram-box">{diagram_svg(cfg)}</div></div>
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
            f.write(index_html(cfg))
        print("sample:", cfg["id"], "->", d)


if __name__ == "__main__":
    main()
