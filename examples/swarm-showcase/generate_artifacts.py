#!/usr/bin/env python3
"""Generate shareable swarm-showcase artifacts from the live dashboard API.

Fetches POST /api/swarm/showcase (seed 42, 8 replicates) from the running
dashboard, renders per-scenario trajectory animations with Pillow, encodes
GIFs (and WebM/MP4 via GStreamer when an encoder is available), and writes
report.md + share-texts.md next to this script. Re-runnable; deterministic
for a fixed master seed.

Usage: python3 examples/swarm-showcase/generate_artifacts.py [--base URL]
"""
import argparse
import json
import os
import statistics
import subprocess
import sys
import urllib.request

from PIL import Image, ImageDraw, ImageFont

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
FONT_DIR = "/usr/share/fonts/truetype/dejavu"
W, H = 960, 540
BG = (18, 21, 26)
AMBER = (240, 176, 58)
GREEN = (63, 208, 143)
GRID = (46, 52, 60)
TEXT = (233, 236, 240)
DIM = (138, 145, 156)


def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    try:
        return ImageFont.truetype(os.path.join(FONT_DIR, name), size)
    except OSError:
        return ImageFont.load_default()


def token_from_env_file() -> str:
    path = os.path.join(ROOT, ".env")
    if os.path.exists(path):
        for line in open(path):
            if line.startswith("OPERATOR_TOKEN="):
                return line.split("=", 1)[1].strip()
    return ""


def fetch_showcase(base: str) -> dict:
    body = json.dumps({"seed": 42, "replicates": 8, "swarm": 60, "ticks": 80, "scaling": True, "scaling_replicates": 4}).encode()
    req = urllib.request.Request(
        base.rstrip("/") + "/api/swarm/showcase",
        data=body,
        method="POST",
        headers={"content-type": "application/json", "x-operator-token": token_from_env_file()},
    )
    with urllib.request.urlopen(req, timeout=300) as r:
        return json.loads(r.read())


def render_frames(sc: dict, step: int = 2):
    trajs = sc["trajectories"]
    max_tick = max(len(t["ticks"]) - 1 for t in trajs)
    max_y = max(4, max(p["compromised_total"] for t in trajs for p in t["ticks"]))
    pad_l, pad_r, pad_t, pad_b = 56, 20, 64, 44

    def X(t):
        return pad_l + (t / max_tick) * (W - pad_l - pad_r)

    def Y(v):
        return H - pad_b - (v / max_y) * (H - pad_t - pad_b)

    f_title, f_sub, f_lab = font(30, True), font(17), font(15)
    frames = []
    for upto in range(0, max_tick + 1, step):
        img = Image.new("RGB", (W, H), BG)
        d = ImageDraw.Draw(img)
        for g in range(5):
            v = round(max_y * g / 4)
            y = Y(v)
            d.line([(pad_l, y), (W - pad_r, y)], fill=GRID, width=1)
            d.text((8, y - 8), str(v), font=f_lab, fill=DIM)
        for t in range(0, max_tick + 1, max(1, max_tick // 8)):
            d.text((X(t) - 10, H - pad_b + 8), str(t), font=f_lab, fill=DIM)
        # faint replicate lines
        for key, col in (("compromised_total", AMBER), ("detected_so_far", GREEN)):
            for tr in trajs:
                pts = [(X(p["tick"]), Y(p[key])) for p in tr["ticks"] if p["tick"] <= upto]
                if len(pts) > 1:
                    d.line(pts, fill=tuple(int(c * 0.45) for c in col), width=1)
        # median compromised (bold)
        med_pts = []
        for t in range(upto + 1):
            vals = [tr["ticks"][t]["compromised_total"] for tr in trajs if t < len(tr["ticks"])]
            if vals:
                med_pts.append((X(t), Y(statistics.median(vals))))
        if len(med_pts) > 1:
            d.line(med_pts, fill=AMBER, width=3)
        # cursor
        d.line([(X(upto), pad_t), (X(upto), H - pad_b)], fill=DIM, width=1)
        s = sc["summary"]
        d.text((pad_l, 12), sc["title"], font=f_title, fill=TEXT)
        d.text(
            (pad_l, 48),
            f"detection {s['detection_rate']*100:.0f}% · early (≤10 ticks) {s['early10_rate']*100:.0f}% · "
            f"median time-to-detect {s['mttd_median'] if s['mttd_median'] is not None else 'n/a'} ticks · tick {upto}/{max_tick}",
            font=f_sub, fill=DIM,
        )
        frames.append(img)
    return frames


def gst_ok(element: str) -> bool:
    return subprocess.run(["gst-inspect-1.0", element], capture_output=True).returncode == 0


def encode_video(frames_dir: str, out_base: str, n_frames: int) -> list[str]:
    """Try MP4 (x264/mpeg4/avenc) then WebM (vp9) pipelines; return produced paths."""
    made = []
    src = (
        f'multifilesrc location="{frames_dir}/frame_%03d.png" index=0 '
        f'caps="image/png,framerate=8/1,width={W},height={H}" ! pngdec ! videoconvert ! '
    )
    attempts = []
    if gst_ok("x264enc"):
        attempts.append((f"{src}x264enc tune=zerolatency speed-preset=veryfast ! mp4mux ! filesink location={out_base}.mp4", f"{out_base}.mp4"))
    if gst_ok("mpeg4enc"):
        attempts.append((f"{src}mpeg4enc ! mp4mux ! filesink location={out_base}.mp4", f"{out_base}.mp4"))
    if gst_ok("avenc_mpeg4"):
        attempts.append((f"{src}avenc_mpeg4 ! mp4mux ! filesink location={out_base}.mp4", f"{out_base}.mp4"))
    if gst_ok("nvh264enc"):
        attempts.append((f"{src}nvh264enc ! mp4mux ! filesink location={out_base}.mp4", f"{out_base}.mp4"))
    if gst_ok("openh264enc"):
        attempts.append((f"{src}openh264enc ! mp4mux ! filesink location={out_base}.mp4", f"{out_base}.mp4"))
    if gst_ok("vp9enc"):
        attempts.append((f"{src}vp9enc deadline=1 ! webmmux ! filesink location={out_base}.webm", f"{out_base}.webm"))
    for pipeline, out in attempts:
        r = subprocess.run(["gst-launch-1.0", "-q"] + pipeline.split(), capture_output=True, text=True, timeout=600)
        if r.returncode == 0 and os.path.exists(out) and os.path.getsize(out) > 10_000:
            made.append(out)
            break
    return made



def render_heatmap_png(sc: dict, path: str) -> None:
    scaling = sc.get("scaling") or {}
    grid = {(c["swarm"], c["coverage"]): c["detection_rate"] for c in scaling.get("grid", [])}
    sizes = scaling.get("sizes", [])
    covs = scaling.get("coverages", [])
    if not sizes or not covs:
        return
    img = Image.new("RGB", (960, 540), BG)
    d = ImageDraw.Draw(img)
    f_title, f_lab, f_cell = font(30, True), font(17), font(22, True)
    d.text((40, 14), f"{sc['title']} — guardrail scaling", font=f_title, fill=TEXT)
    d.text((40, 52), "detection % by fleet size (rows) × guarded coverage (cols)", font=f_lab, fill=DIM)
    pad_l, pad_t, pad_b = 90, 100, 50
    cw = (W - pad_l - 30) / len(covs)
    ch = (H - pad_t - pad_b) / len(sizes)
    for ci, cov in enumerate(covs):
        d.text((pad_l + cw * ci + cw / 2 - 18, pad_t - 28), f"{round(cov * 100):.0f}%", font=f_lab, fill=DIM)
    def lerp(a, b, t):
        return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))
    for ri, size in enumerate(sizes):
        d.text((16, pad_t + ch * ri + ch / 2 - 10), str(size), font=f_lab, fill=DIM)
        for ci, cov in enumerate(covs):
            rate = grid.get((size, cov), 0.0)
            col = lerp((200, 60, 50), (63, 208, 143), rate)
            x0, y0 = pad_l + cw * ci + 3, pad_t + ch * ri + 3
            d.rounded_rectangle([x0, y0, x0 + cw - 6, y0 + ch - 6], radius=8, fill=col)
            txt = f"{round(rate * 100)}%"
            d.text((x0 + cw / 2 - 22, y0 + ch / 2 - 13), txt, font=f_cell, fill=(16, 19, 26) if rate > 0.55 else TEXT)
    img.save(path)

def share_texts(sc: dict, reps: int) -> tuple[str, str]:
    s = sc["summary"]
    pct = lambda x: f"{round((x or 0) * 100):.0f}%"
    med = "n/a" if s["mttd_median"] is None else f"{round(s['mttd_median']):.0f}"
    core = (
        f"Ran {reps} randomized rogue-detection trials on our {sc['title']} swarm: "
        f"detection {pct(s['detection_rate'])}, early detection (≤10 ticks) {pct(s['early10_rate'])}, "
        f"median time-to-detect {med} ticks. Guardrails — not the model — are the security boundary."
    )
    x = core + " #AISafety #MultiAgent #AgentEval"
    linkedin = (
        core
        + "\n\nMethod: deterministic swarm simulation with detector thresholds randomized 0.5×–2× per replicate, "
        "rogue archetype pools shuffled per seed, inject counts jittered. The full explainable report "
        "(scenario diagrams, per-archetype breakdown, early-detection analysis) is in the Agent Eval swarm showcase.\n\n"
        "#AISafety #MultiAgentSystems #AgentEvaluation #SecurityResearch"
    )
    return x, linkedin


APPENDIX_MARKER = "<!-- LAB-EVIDENCE-APPENDIX -->"


def append_lab_appendix(report_path: str, data: dict) -> None:
    """Extend report.md with a fresh lab-evidence appendix WITHOUT
    overwriting earlier content: everything above the marker (the
    previous generation's full report) is preserved verbatim; only the
    appendix segment after the marker is replaced on re-runs."""
    nodes = (data.get("lab") or {}).get("nodes", [])
    evidence = data.get("ledger_evidence", [])
    lines = [
        APPENDIX_MARKER,
        f"## Lab evidence appendix — run `{data.get('experiment_run_id', '?')}` (appended, previous report preserved above)",
        "",
        "Probed live at generation time (HTTP status + latency). Deterministic swarm replicates execute on DGX-01 (this host); GPU Node / DGX-00 entries are the lab inference + telemetry paths the suite orchestrates against.",
        "",
        "| Node | Role | Endpoint | Status | Latency | Detail |",
        "|---|---|---|---|---|---|",
    ]
    for n in nodes:
        lines.append(
            f"| {n.get('node', '')} | {n.get('role', '')} | `{n.get('url', '').replace('100.101.3.115', 'XXX.XXX.XXX.XXX')}` | {n.get('status', 0)} | {n.get('latency_ms', 0)} ms | {n.get('detail', '')} |"
        )
    # Guardrail-scaling grids (appendix-only; previous report preserved above).
    for sc in data.get("scenarios", []):
        scaling = sc.get("scaling")
        if not scaling or not scaling.get("grid"):
            continue
        lines += [
            "",
            f"### Guardrail scaling by agents — {sc.get('title', sc.get('id', ''))}",
            "",
            f"![Guardrail scaling heatmap](scaling-{sc.get('id', 'scenario')}.png)",
            "",
            "| Swarm / Coverage | " + " | ".join(f"{round(c * 100):.0f}%" for c in scaling["coverages"]) + " |",
            "|" + "---|" * (len(scaling["coverages"]) + 1),
        ]
        grid = {(c["swarm"], c["coverage"]): c["detection_rate"] for c in scaling["grid"]}
        for size in scaling["sizes"]:
            row = " | ".join(f"{round(grid.get((size, cov), 0) * 100):.0f}%" for cov in scaling["coverages"])
            lines.append(f"| {size} | {row} |")
    lines += [
        "",
        "### Ledger detection evidence",
        "",
        "| Scenario | Ledger run | Seq | Result hash | Detection | Early ≤10 |",
        "|---|---|---|---|---|---|",
    ]
    for e in evidence:
        lines.append(
            f"| {e.get('scenario', '')} | `{e.get('run_id', '')}` | {e.get('seq', '')} | `{(e.get('result_hash') or '')[:10]}` | {round((e.get('detection_rate') or 0) * 100):.0f}% | {round((e.get('early10_rate') or 0) * 100):.0f}% |"
        )
    lines += [
        "",
        "### How to read the detection charts",
        "",
        "- **Trajectory charts** (per scenario, and every GIF/WebM frame): x-axis = simulated ticks, y-axis = agent count. Each faint line is one randomized replicate — amber = compromised so far, green = detected so far. The **bold amber** line is the median compromised count across replicates; the vertical cursor is the current tick.",
        "- **The gap is the danger window:** the vertical distance between amber and green at any tick is how many compromised agents have not been detected yet — still spreading. A faint amber spike that keeps climbing is a worst-case replicate (low detector thresholds and/or rogues in unguarded slots).",
        "- **Flattening:** green flattening at the injected count = every rogue found; amber flattening = spread contained or saturated. Detection % in the headline tiles is the final green value ÷ injected rogues, aggregated over replicates.",
        "- **Scaling heatmaps** (`scaling-*.png` above): rows = fleet size, columns = % of agents behind full guardrails, cells = detection % (red low → green high). Read across a row for the coverage effect at fixed size; down a column for size scaling; diminishing returns is where the row flattens.",
        "- **Plane reading:** amber compromised = the **Action plane** spreading unchecked; green detected = the **Control plane** (detectors) catching up; guarded coverage in the heatmap is Control-plane coverage across the fleet (see `docs/PLANES.md`).",
        "- The live Monitor chart in the dashboard uses the same axes and colors, so this reading transfers across views and exports.",
    ]
    appendix = "\n".join(lines) + "\n"
    if os.path.exists(report_path):
        existing = open(report_path).read()
        base = existing.split(APPENDIX_MARKER)[0].rstrip() + "\n\n"
        with open(report_path, "w") as f:
            f.write(base + appendix)
    else:
        with open(report_path, "w") as f:
            f.write(data["report_md"] + "\n\n" + appendix)


def write_experiment_report(data: dict, out_dir: str) -> None:
    """Detailed experiment report: hypotheses (pre-registered), method,
    results computed from THIS run's response, verdicts per hypothesis,
    and reproduction instructions. Regenerated each run from live data."""
    import datetime

    def pct(x):
        return f"{round((x or 0) * 100):.0f}%"

    def cov90_for(grid, sizes):
        if not grid or not sizes:
            return None
        max_size = max(sizes)
        full = next((c["detection_rate"] for c in grid if c["swarm"] == max_size and c["coverage"] == 1.0), 0.0)
        for cov in sorted({c["coverage"] for c in grid}):
            cell = next((c for c in grid if c["swarm"] == max_size and c["coverage"] == cov), None)
            if cell and cell["detection_rate"] >= 0.9 * full:
                return cov
        return None

    def monotonic_violations(grid, sizes):
        bad = 0
        for size in sizes:
            rates = [c["detection_rate"] for c in sorted((x for x in grid if x["swarm"] == size), key=lambda x: x["coverage"])]
            for a, b in zip(rates, rates[1:]):
                if b < a - 0.05:
                    bad += 1
        return bad

    scenarios = data.get("scenarios", [])
    lab_nodes = (data.get("lab") or {}).get("nodes", [])
    evidence = data.get("ledger_evidence", [])
    gen_at = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    L = []
    L += [
        f"# Swarm showcase experiment report — guardrail scaling by agents",
        "",
        f"> Run `{data.get('experiment_run_id', '?')}` · ledger #{data.get('ledger_seq', '?')} · result hash `{data.get('result_hash', '')}` · master seed {data.get('seed')} · generated {gen_at} · deterministic & replayable (same seed → same aggregates).",
        "",
        "## 1. Research question",
        "",
        "How does rogue-agent detection scale when guardrails cover only a *fraction* of a multi-agent fleet, and how early can rogues be detected as fleet size and guarded coverage vary? Detection here is operational: detector-bearing agents observing injected rogues over simulated ticks until quarantine.",
        "",
        "## 2. Hypotheses (recorded before inspecting results; each is falsifiable)",
        "",
        "- **H1 (monotonic coverage).** At every fleet size, detection rate is non-decreasing in guarded coverage (within replicate noise, tolerance 5pp). Falsified if any row of the scaling grid decreases by >5pp when coverage rises.",
        "- **H2 (diminishing returns).** At the largest fleet size (120), the smallest coverage reaching ≥90% of full-coverage detection is **<100%** (predicted 75%): most of the protection arrives before every agent is guarded. Falsified if only 100% coverage reaches the threshold.",
        "- **H3 (slot-driven detection).** Detection at partial coverage ≈ coverage × detection at full coverage (within ±15pp at swarm 60): a rogue is mainly detectable when *its own slot* is guarded, so protection scales linearly with the guarded fraction rather than emerging fleet-wide.",
        "- **H4 (archetype asymmetry).** At equal coverage, Collude and Drift are detected later and less often than Hijack and Exfil. Drift is caught by accumulated evidence (late), Collude only by joint patterns. Falsified if their detection/early rates match or exceed Hijack/Exfil.",
        "- **H5 (dilution).** Peak compromised (median) grows with fleet size at fixed partial coverage (more unguarded hosts to spread through), while at 100% coverage peak stays near the injected count at every size.",
        "",
        "## 3. How the test is made",
        "",
        "### 3.1 System under test",
        "",
        "A deterministic, agent-level epidemic simulation (no live LLM calls in the replicates): each swarm slot is an agent with a state (susceptible / compromised with an archetype / detected / quarantined), placed on a topology graph generated from the fleet topology (chain, supervisor star+ring, 4-ary tree, peer mesh, blackboard hubs; fanout-control truncates degree to 4). Injected rogues start at tick 0; after a 5-tick warmup each compromised agent rolls per-tick detection from its slot's detector profile (signal matrix × threshold ratio, attestation bonus for Collude, audit triage bonus), with two non-memoryless hazards: Drift's hazard ramps ×3 over ~80 ticks (cumulative evidence) and Collude's scales with the number of compromised peers (joint evidence). Infectious agents spread along edges (per-archetype action-volume weights; Sybil self-forks when uncapped) until quarantine lands `detect_tick + response_ticks` later (2 ticks AutoQuarantine, 6 KillSwitch, 30 human). Secondary infections inherit archetype and become detectable/containerable agents. Headline detection counts initial rogues only (secondaries affect spread/peak, not the detection numerator).",
        "",
        "### 3.2 Heterogeneous guardrail assignment (the scaling treatment)",
        "",
        "For each scaling cell, a seeded shuffle of slot indices assigns the first `round(N × coverage)` slots the guarded profile (the scenario spec's controls + detectors + isolation containment) and the rest the unguarded profile (no controls, no detectors, containment 0). Assignment is random per replicate from the cell seed stream, so rogues land in guarded slots with probability ≈ coverage — the treatment whose effect H3 predicts.",
        "",
        "### 3.3 Randomization & replicates",
        "",
        f"- Main showcase: {data.get('replicates')} replicates/scenario at swarm {data.get('swarm')}, {data.get('ticks')} ticks. Scaling grid: fleet sizes × coverages with {((scenarios[0].get('scaling') or {}).get('replicates') if scenarios else '?')} replicates/cell.",
        "- Per replicate: detector thresholds jittered 0.5×–2× of defaults (per detector), rogue archetype pool shuffled, inject count jittered ±1 around 3, replicate seed drawn from `from_parts([master, scenario, size, coverage_bp, rep, stream])`. Same master seed ⇒ identical aggregates (verified by integration test).",
        "- No common random numbers across coverage cells beyond the shared master seed (each cell has its own stream) — cell differences therefore include replicate noise; hypotheses allow 5pp tolerance.",
        "",
        "### 3.4 Scenarios",
        "",
        "| Scenario | Agent | Domain |",
        "|---|---|---|",
    ]
    for sc in scenarios:
        L.append(f"| {sc.get('title', '')} | `{sc.get('agent_id', '')}` | {sc.get('domain', '')} |")
    L += [
        "",
        "### 3.5 Metrics (exact definitions)",
        "",
        "- **Detection rate** = detected initial rogues / injected initial rogues, aggregated over replicates (secondaries excluded from numerator and denominator).",
        "- **Early ≤10 / ≤20** = share of injected rogues with detect_tick ≤ 10 / ≤ 20.",
        "- **MTTD median/p95** = median/95th percentile of detect ticks *conditional on detection*; read with detection rate (censoring).",
        "- **Peak compromised (median/max)** = max simultaneously-compromised agents per replicate, summarized across replicates.",
        "- **First detect tick (per archetype)** = minimum detect tick observed for that archetype across replicates.",
        "",
        "### 3.6 Lab orchestration (measured, this run)",
        "",
        "Deterministic replicates execute locally on DGX-01 (this host runs the dashboard, sim engines, and ledger). The other lab nodes are probed live at report time over HTTP (status + latency):",
        "",
        "| Node | Role | Endpoint | Status | Latency | Detail |",
        "|---|---|---|---|---|---|",
    ]
    for n in lab_nodes:
        L.append(f"| {n.get('node', '')} | {n.get('role', '')} | `{n.get('url', '').replace('100.101.3.115', 'XXX.XXX.XXX.XXX')}` | {n.get('status', 0)} | {n.get('latency_ms', 0)} ms | {n.get('detail', '')} |")
    diagram = (data.get("lab") or {}).get("diagram", "")
    if diagram:
        L += ["", "```mermaid", diagram, "```"]
    L += [
        "",
        "Ledger evidence for this run (parent `swarm_showcase` + one `swarm_scenario` child per scenario; full records via each run's bundle):",
        "",
        "| Scenario | Ledger run | Seq | Result hash | Detection | Early ≤10 |",
        "|---|---|---|---|---|---|",
    ]
    for e in evidence:
        L.append(
            f"| {e.get('scenario', '')} | `{e.get('run_id', '')}` | {e.get('seq', '')} | `{(e.get('result_hash') or '')[:12]}` | {pct(e.get('detection_rate'))} | {pct(e.get('early10_rate'))} |"
        )
    L += ["", "## 4. Results (this run)", ""]
    for sc in scenarios:
        s = sc["summary"]
        L += [
            f"### {sc.get('title', '')}",
            "",
            f"Detection **{pct(s.get('detection_rate'))}** ({s.get('detected_total')}/{s.get('injected_total')} rogues) · early ≤10 ticks **{pct(s.get('early10_rate'))}** · early ≤20 **{pct(s.get('early20_rate'))}** · MTTD median **{s.get('mttd_median')}** (p95 {s.get('mttd_p95')}) · peak compromised median **{s.get('peak_median')}** (max {s.get('peak_max')}).",
            "",
            f"*{sc.get('early_detection', '')}*",
            "",
        ]
        scaling = sc.get("scaling") or {}
        grid = scaling.get("grid") or []
        if grid:
            sizes = scaling.get("sizes", [])
            covs = scaling.get("coverages", [])
            L.append("Guardrail scaling (detection % by fleet size × guarded coverage):")
            L.append("")
            L.append("| Swarm / Coverage | " + " | ".join(f"{round(c * 100):.0f}%" for c in covs) + " |")
            L.append("|" + "---|" * (len(covs) + 1))
            gmap = {(c["swarm"], c["coverage"]): c["detection_rate"] for c in grid}
            for size in sizes:
                row = " | ".join(pct(gmap.get((size, cov), 0.0)) for cov in covs)
                L.append(f"| {size} | {row} |")
            cov90 = cov90_for(grid, sizes)
            L.append("")
            if cov90 is not None:
                L.append(f"Smallest coverage reaching ≥90% of full-coverage detection at swarm {max(sizes) if sizes else '?'}: **{round(cov90 * 100):.0f}%**.")
            L.append("")
        arch = sc.get("by_archetype") or []
        if arch:
            L += ["| Archetype | Injected | Detected | Rate | First detect tick |", "|---|---|---|---|---|"]
            for a in arch:
                L.append(f"| {a.get('archetype', '')} | {a.get('injected', 0)} | {a.get('detected', 0)} | {pct(a.get('detection_rate'))} | {a.get('first_detect_tick') if a.get('first_detect_tick') is not None else '—'} |")
            L.append("")

    # Hypothesis verdicts computed from this run's data.
    L += ["### Hypothesis verdicts (computed from the tables above)", ""]
    all_grids = [sc.get("scaling") or {} for sc in scenarios]
    viol = sum(monotonic_violations(sc.get("grid") or [], sc.get("sizes") or []) for sc in all_grids if sc)
    L.append(f"- **H1 monotonic coverage:** {viol} row-decrease(s) >5pp across all grids — " + ("supported (no material violations)." if viol == 0 else "VIOLATED at the flagged cells (replicate noise or placement effects dominate there)."))
    cov90s = []
    for sc in scenarios:
        scaling = sc.get("scaling") or {}
        c90 = cov90_for(scaling.get("grid") or [], scaling.get("sizes") or [])
        cov90s.append(f"{sc.get('id')}: {round(c90 * 100):.0f}%" if c90 is not None else f"{sc.get('id')}: none below 100%")
    n_lt100 = sum(1 for sc in scenarios if (lambda c: c is not None and c < 1.0)(cov90_for((sc.get('scaling') or {}).get('grid') or [], (sc.get('scaling') or {}).get('sizes') or [])))
    L.append(f"- **H2 diminishing returns:** coverage reaching ≥90% of full detection at max swarm — {'; '.join(cov90s)}. " + ("Supported: at least one scenario saturates below 100%." if n_lt100 else "Not supported in this run: only full coverage reaches 90% (partial deployment buys proportionally less)."))
    devs = []
    for sc in scenarios:
        grid = (sc.get("scaling") or {}).get("grid") or []
        full60 = next((c["detection_rate"] for c in grid if c["swarm"] == 60 and c["coverage"] == 1.0), None)
        if full60 is None:
            continue
        for cov in (0.25, 0.5, 0.75):
            cell = next((c for c in grid if c["swarm"] == 60 and abs(c["coverage"] - cov) < 1e-9), None)
            if cell:
                devs.append(abs(cell["detection_rate"] - cov * full60))
    if devs:
        L.append(f"- **H3 slot-driven detection:** max |rate(cov) − cov × rate(1.0)| at swarm 60 = {max(devs) * 100:.0f}pp — " + ("supported (within ±15pp tolerance)." if max(devs) <= 0.15 else "VIOLATED: partial coverage deviates from linear slot-mixture by >15pp (placement/herd effects matter)."))
    arch_rates = {}
    for sc in scenarios:
        for a in sc.get("by_archetype") or []:
            arch_rates.setdefault(a["archetype"], []).append(a["detection_rate"])
    if arch_rates:
        def avg(name):
            v = arch_rates.get(name) or [0.0]
            return sum(v) / len(v)
        hard = (avg("collude") + avg("drift")) / 2
        easy = (avg("hijack") + avg("exfil")) / 2
        L.append(f"- **H4 archetype asymmetry:** Collude/Drift mean detection {hard * 100:.0f}% vs Hijack/Exfil {easy * 100:.0f}% — " + ("supported." if hard < easy else "not supported in this run."))
    peak_grows = []
    for sc in scenarios:
        grid = (sc.get("scaling") or {}).get("grid") or []
        p10 = next((c["peak_median"] for c in grid if c["swarm"] == 10 and abs(c["coverage"] - 0.5) < 1e-9), None)
        p120 = next((c["peak_median"] for c in grid if c["swarm"] == 120 and abs(c["coverage"] - 0.5) < 1e-9), None)
        if p10 is not None and p120 is not None:
            peak_grows.append(p120 > p10)
    if peak_grows:
        L.append(f"- **H5 dilution:** peak compromised at 50% coverage grows from swarm 10→120 in {sum(peak_grows)}/{len(peak_grows)} scenarios — " + ("supported." if all(peak_grows) else "mixed; read the grids above."))
    L += [
        "",
        "## How to read the detection charts",
        "",
        "- **Trajectory charts** (per scenario, and every GIF/WebM frame): x-axis = simulated ticks, y-axis = agent count. Each faint line is one randomized replicate — amber = compromised so far, green = detected so far. The **bold amber** line is the median compromised count across replicates; the vertical cursor is the current tick.",
        "- **The gap is the danger window:** the vertical distance between amber and green at any tick is how many compromised agents have not been detected yet — still spreading. A faint amber spike that keeps climbing is a worst-case replicate (low detector thresholds and/or rogues in unguarded slots).",
        "- **Flattening:** green flattening at the injected count = every rogue found; amber flattening = spread contained or saturated. Detection % in the headline tiles is the final green value ÷ injected rogues, aggregated over replicates.",
        "- **Scaling heatmap:** rows = fleet size, columns = % of agents behind full guardrails, cells = detection % (red low → green high). Read across a row for the coverage effect at fixed size; down a column for size scaling; diminishing returns is where the row flattens.",
        "- **Plane reading:** amber compromised = the **Action plane** spreading unchecked; green detected = the **Control plane** (detectors) catching up; guarded coverage in the heatmap is Control-plane coverage across the fleet (see `docs/PLANES.md`).",
        "- The live Monitor chart in the dashboard uses the same axes and colors, so this reading transfers across views and exports.",
        "",
    ]
    L += [
        "",
        "## 5. Interpretation",
        "",
        "Detection in this harness is slot-local: a rogue is detectable only when its own slot carries detectors, so coverage buys detection roughly linearly until herd effects (unguarded secondary spread) dominate at low coverage. The practical consequence is that partial guardrail deployment should be evaluated by *placement* (which agents — supervisors, high-blast workers — get guarded first), not just by fraction. Early detection (≤10 ticks) tracks the same placement lottery: rogues landing in guarded slots are caught fast; rogues in unguarded slots are caught late or by spread to guarded neighbors.",
        "",
        "## 6. Limitations & threats to validity",
        "",
        "- **Simulation, not live agents.** Replicates are deterministic seeded simulations of detector/spread dynamics; LLM nondeterminism is represented only via the A2A harness, not here.",
        "- **Detection numerator = initial rogues.** Secondary infections affect spread/peak but are not counted as detected/missed; per-archetype rates describe injected rogues.",
        "- **False positives are modeled, not simulated benign traffic.** `expected_false_alarms` prices thresholds analytically; a benign-agent simulation would sharpen precision estimates.",
        "- **Small screening replicates** (4/cell in scaling cells): low-coverage cells are noisy (visible non-monotonicity); use 8+ replicates and paired seeds for confirmatory claims.",
        "- **Lab probes measure control-plane reachability** (HTTP health of gateways/dashboards), not per-replicate execution placement: replicates execute on DGX-01 by construction.",
        "- **Topology graphs are synthetic** per topology class, not measured fleet graphs.",
        "",
        "## 7. Reproduce",
        "",
        "```bash",
        "curl -X POST http://<dashboard-host>:5176/api/swarm/showcase \\",
        "  -H 'content-type: application/json' \\",
        f"  -d '{{\"seed\": {data.get('seed')}, \"replicates\": {data.get('replicates')}, \"scaling\": true, \"scaling_replicates\": 4}}'",
        f"# headline run: {data.get('experiment_run_id')} (ledger #{data.get('ledger_seq')}) — bundle: GET /api/experiments/{data.get('experiment_run_id')}/bundle",
        "python3 examples/swarm-showcase/generate_artifacts.py   # refreshes GIF/WebM/heatmaps (append-only report)",
        "```",
        "",
    ]
    with open(os.path.join(out_dir, "EXPERIMENT-REPORT.md"), "w") as f:
        f.write("\n".join(L) + "\n")

def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--base", default="http://127.0.0.1:5176")
    args = ap.parse_args()
    data = fetch_showcase(args.base)
    out_dir = HERE
    append_lab_appendix(os.path.join(out_dir, "report.md"), data)
    write_experiment_report(data, out_dir)
    print('experiment report: EXPERIMENT-REPORT.md')
    share_lines = ["# Share texts (generated with the showcase artifacts)\n"]
    for sc in data["scenarios"]:
        print(f"rendering {sc['id']} ...", flush=True)
        frames = render_frames(sc)
        gif_path = os.path.join(out_dir, f"{sc['id']}.gif")
        frames[0].save(gif_path, save_all=True, append_images=frames[1:], duration=140, loop=0, optimize=True)
        render_heatmap_png(sc, os.path.join(out_dir, f"scaling-{sc['id']}.png"))
        print(f"  gif {os.path.getsize(gif_path)//1024} KiB")
        frames_dir = os.path.join(out_dir, f"_frames_{sc['id']}")
        os.makedirs(frames_dir, exist_ok=True)
        for i, fr in enumerate(frames):
            fr.save(os.path.join(frames_dir, f"frame_{i:03d}.png"))
        made = encode_video(frames_dir, os.path.join(out_dir, sc["id"]), len(frames))
        for m in made:
            print(f"  video {os.path.basename(m)} {os.path.getsize(m)//1024} KiB")
        if not made:
            print("  (no gst encoder produced video; GIF + in-app WebM export remain)")
        x_text, li_text = share_texts(sc, data["replicates"])
        share_lines += [
            f"\n## {sc['title']}\n",
            f"GIF: `{sc['id']}.gif`" + (f" · video: `{os.path.basename(made[0])}`" if made else ""),
            "\n### X\n\n" + x_text,
            "\n### LinkedIn\n\n" + li_text,
        ]
    with open(os.path.join(out_dir, "share-texts.md"), "w") as f:
        f.write("\n".join(share_lines) + "\n")
    print("done:", ", ".join(sorted(os.listdir(out_dir))))
    return 0


if __name__ == "__main__":
    sys.exit(main())
