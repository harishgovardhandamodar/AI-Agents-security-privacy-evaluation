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
            f"| {n.get('node', '')} | {n.get('role', '')} | `{n.get('url', '')}` | {n.get('status', 0)} | {n.get('latency_ms', 0)} ms | {n.get('detail', '')} |"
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
    appendix = "\n".join(lines) + "\n"
    if os.path.exists(report_path):
        existing = open(report_path).read()
        base = existing.split(APPENDIX_MARKER)[0].rstrip() + "\n\n"
        with open(report_path, "w") as f:
            f.write(base + appendix)
    else:
        with open(report_path, "w") as f:
            f.write(data["report_md"] + "\n\n" + appendix)


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--base", default="http://127.0.0.1:5176")
    args = ap.parse_args()
    data = fetch_showcase(args.base)
    out_dir = HERE
    append_lab_appendix(os.path.join(out_dir, "report.md"), data)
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
