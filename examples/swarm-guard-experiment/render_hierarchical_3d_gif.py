#!/usr/bin/env python3
"""Rotating 3D GIF of a real hierarchical-fleet swarm run (manager per cell).

Fetches one fleet run (POST /api/swarm/fleet, topology=hierarchical-fleet,
85 agents = 1 lead + 4 managers + 16 cell managers + 64 workers,
50% guarded coverage), then renders 40 frames of the actual adjacency
rotating in 3D (PIL, perspective projection). Seed rogues glow red and
are labeled R<slot>; layer-1 managers are labeled MGR<n>; guarded slots
ring green, unguarded dim. Served in Swarm Lab at
/assets/hierarchical-3d.gif when topology=hierarchical-fleet.
"""
import json
import math
import os
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
BASE = os.environ.get("AGENT_EVAL_BASE", "http://127.0.0.1:5176")


def token():
    if os.environ.get("OPERATOR_TOKEN"):
        return os.environ["OPERATOR_TOKEN"]
    env = os.path.join(ROOT, ".env")
    if os.path.exists(env):
        for line in open(env):
            if line.startswith("OPERATOR_TOKEN="):
                return line.split("=", 1)[1].strip()
    return ""


def fetch_run():
    body = {
        "agent_id": "guarded-fleet",
        "spec": None,
        "swarm": 85,
        "ticks": 80,
        "inject": 6,
        "seed": 20261223,
        "coverage": 0.5,
        "batch_id": "swarm-lab-graph",
        "label": "hierarchical-3d-gif",
    }
    # topology override needs a spec: fetch preset then override field
    agents = json.loads(
        urllib.request.urlopen(BASE + "/api/agents", timeout=30).read()
    )
    agents = agents["agents"] if isinstance(agents, dict) else agents
    spec = next(a for a in agents if a["id"] == "guarded-fleet")
    spec = dict(spec)
    spec["topology"] = "hierarchical-fleet"
    body.pop("agent_id")
    body.pop("spec")
    body["spec"] = spec
    req = urllib.request.Request(
        BASE + "/api/swarm/fleet",
        data=json.dumps(body).encode(),
        headers={"content-type": "application/json", "x-operator-token": token()},
        method="POST",
    )
    with urllib.request.urlopen(req, timeout=120) as r:
        return json.loads(r.read())


def layout3d(n):
    # manager-per-cell clusters: depth by 4-ary parent, children grouped
    # under their manager in XZ, layers stacked in Y (mirrors the JS graph)
    pos = [None] * n
    layers = {}
    for i in range(n):
        d, x = 0, i
        while x > 0:
            x = (x - 1) // 4
            d += 1
        layers.setdefault(d, []).append(i)
    for d in sorted(layers):
        row = layers[d]
        y = 190 - d * 105
        spread = min(340, 60 + len(row) * 16)
        for idx, node in enumerate(row):
            parent_cx = 0
            if node > 0:
                parent_cx = (pos[(node - 1) // 4] or [0, 0, 0])[0]
            fx = 0 if len(row) == 1 else (idx / (len(row) - 1) - 0.5) * spread * 2
            jitter = ((node * 37) % 5 - 2) * 13
            pos[node] = (parent_cx * 0.55 + fx * 0.8, y + ((node * 53) % 3 - 1) * 7,
                         jitter + ((node * 29) % 3 - 1) * 22)
    return pos


def main():
    from PIL import Image, ImageDraw, ImageFont

    def font(sz, bold=False):
        p = (
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
            if bold
            else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
        )
        try:
            return ImageFont.truetype(p, sz)
        except Exception:
            return ImageFont.load_default()

    run = fetch_run()
    adj = run["topology_edges"]
    n = len(adj)
    seeds = set(run.get("rogue_slots") or [])
    guarded = set(run.get("guarded_slots") or [])
    print(f"run {run.get('experiment_run_id')} n={n} seeds={sorted(seeds)} guarded={len(guarded)} detected={run.get('detected')}")

    pos = layout3d(n)
    W, H = 1100, 680
    BG = (13, 17, 23)
    frames = []
    seen_edges = set()
    for az_deg in range(0, 360, 9):
        az = math.radians(az_deg)
        pol = 1.02
        proj = []
        for (x, y, z) in pos:
            x1 = x * math.cos(az) - z * math.sin(az)
            z1 = x * math.sin(az) + z * math.cos(az)
            y2 = y * math.cos(pol) - z1 * math.sin(pol)
            z2 = y * math.sin(pol) + z1 * math.cos(pol)
            s = 980 / max(80, 980 - z2)
            proj.append((W / 2 + x1 * s * 0.62, H / 2 + 10 - y2 * s * 0.62, z2, s))
        img = Image.new("RGB", (W, H), BG)
        d = ImageDraw.Draw(img)
        d.text((30, 18), "Hierarchical fleet 3D — manager per cell (rotating)", font=font(26, True), fill=(230, 237, 243))
        d.text((30, 52), f"85 agents · 4-ary tree · 50% guarded · azimuth {az_deg}° · seeds glow red, guarded ring green", font=font(16), fill=(139, 148, 158))
        edges = []
        seen_edges.clear()
        for i in range(n):
            for j in adj[i]:
                key = (min(i, j), max(i, j))
                if key in seen_edges:
                    continue
                seen_edges.add(key)
                edges.append((i, j, (proj[i][2] + proj[j][2]) / 2))
        edges.sort(key=lambda e: e[2])
        for i, j, zd in edges:
            hot = i in seeds or j in seeds
            t = max(0.0, min(1.0, zd / 400 + 0.5))
            if hot:
                d.line([proj[i][:2], proj[j][:2]], fill=(240, 176, 58), width=3)
            else:
                a = int(40 + 60 * t)
                d.line([proj[i][:2], proj[j][:2]], fill=(a, a + 8, a + 18), width=1)
        order = sorted(range(n), key=lambda i: proj[i][2])
        for i in order:
            px, py, _, s = proj[i]
            deg = len(adj[i])
            r = max(3.0, min(17.0, 9 * (0.75 + 0.55 * (deg / 5)) * s))
            if i in seeds:
                d.ellipse([px - r - 5, py - r - 5, px + r + 5, py + r + 5], outline=(248, 81, 73), width=2)
                fill = (248, 81, 73)
            elif i in guarded:
                fill = (46, 120, 92)
            else:
                fill = (57, 66, 78)
            d.ellipse([px - r, py - r, px + r, py + r], fill=fill, outline=(190, 200, 215), width=1)
            label = None
            if i in seeds:
                label = f"R{i}"
            elif i == 0:
                label = "ROOT"
            elif 1 <= i <= 4:
                label = f"MGR{i}"
            if label:
                d.text((px - 12, py - r - 20), label, font=font(13, True), fill=(230, 237, 243))
        d.text((30, H - 34), "red = seed rogue · amber edges = one-step rogue messages · green = guarded slot · grey = unguarded", font=font(15), fill=(139, 148, 158))
        frames.append(img)
    out = os.path.join(HERE, "hierarchical-3d.gif")
    frames[0].save(out, save_all=True, append_images=frames[1:], duration=110, loop=0, optimize=True)
    print("gif:", out, f"({len(frames)} frames, {os.path.getsize(out)//1024} KiB)")
    # Embedded copy served by the dashboard (Docker only copies crates/).
    embedded = os.path.join(ROOT, "crates", "dashboard", "static", "assets", "hierarchical-3d.gif")
    if os.path.isdir(os.path.dirname(embedded)):
        import shutil
        shutil.copyfile(out, embedded)
        print("embedded copy:", embedded)


if __name__ == "__main__":
    main()
