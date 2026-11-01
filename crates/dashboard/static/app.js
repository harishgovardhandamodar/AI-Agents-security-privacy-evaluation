/* Agent Eval dashboard: vanilla JS, no build. Same-origin API only. */
"use strict";

const $ = (id) => document.getElementById(id);

async function api(path, opts) {
  const r = await fetch(path, opts);
  const body = await r.json().catch(() => ({}));
  if (!r.ok) throw new Error(body.error || ("HTTP " + r.status));
  return body;
}

/* ---------- tabs ---------- */
$("tabs").addEventListener("click", (e) => {
  const btn = e.target.closest("button[data-tab]");
  if (!btn) return;
  document.querySelectorAll("#tabs button").forEach((b) => b.classList.toggle("on", b === btn));
  document.querySelectorAll("main .tab").forEach((s) => s.classList.toggle("on", s.id === "tab-" + btn.dataset.tab));
});

/* ---------- backends pill ---------- */
async function refreshBackends() {
  const pill = $("backend-pill");
  try {
    const h = await api("/api/llm/health");
    const bs = h.backends || [];
    const up = bs.filter((b) => b.online).map((b) => b.name);
    if (up.length === bs.length && bs.length > 0) {
      pill.className = "pill ok";
      pill.textContent = "backends: " + up.join(" + ") + " online";
    } else if (up.length > 0) {
      pill.className = "pill degraded";
      pill.textContent = "backends: " + up.join(" + ") + " online (" + bs.filter((b) => !b.online).map((b) => b.name).join(", ") + " down)";
    } else {
      pill.className = "pill down";
      pill.textContent = "backends: all offline (local sim only)";
    }
    renderLlmTable(h);
  } catch (e) {
    pill.className = "pill down";
    pill.textContent = "backends: probe failed";
  }
}
$("backend-refresh").onclick = refreshBackends;

/* ---------- agents ---------- */
let AGENTS = [];

function agentOptions() {
  for (const id of ["sim-agent", "mon-agent"]) {
    const sel = $(id);
    sel.innerHTML = "";
    for (const a of AGENTS) {
      const o = document.createElement("option");
      o.value = a.id;
      o.textContent = a.id + " — " + a.name;
      sel.appendChild(o);
    }
  }
}

async function loadScenarioOptions() {
  const sel = $("sim-scenario");
  sel.innerHTML = "";
  try {
    const dims = await api("/api/dims");
    const none = document.createElement("option");
    none.value = "";
    none.textContent = "— auto (cascade × severity) —";
    sel.appendChild(none);
    for (const s of dims.scenarios || []) {
      const o = document.createElement("option");
      o.value = s.id;
      o.textContent = s.id + " [" + s.domain + "|" + s.severity + "]";
      sel.appendChild(o);
    }
  } catch (e) {
    const o = document.createElement("option");
    o.value = "";
    o.textContent = "— unavailable —";
    sel.appendChild(o);
  }
}

async function reloadAgents() {
  AGENTS = await api("/api/agents");
  const tb = $("agents-table").querySelector("tbody");
  tb.innerHTML = "";
  for (const a of AGENTS) {
    const tr = document.createElement("tr");
    tr.innerHTML =
      "<td><code>" + a.id + "</code></td><td>" + esc(a.name) + "</td><td>" + a.topology +
      "</td><td>" + a.isolation + "</td><td>" + a.controls.length + "</td><td>" + a.detectors.length +
      "</td><td>" + (a.watch_archetype || "—") + "</td>";
    const td = document.createElement("td");
    const del = document.createElement("button");
    del.className = "mini danger";
    del.textContent = "delete";
    del.onclick = async () => {
      await api("/api/agents/" + encodeURIComponent(a.id), { method: "DELETE" });
      await reloadAgents();
    };
    td.appendChild(del);
    tr.appendChild(td);
    tb.appendChild(tr);
  }
  agentOptions();
}

function esc(s) {
  return String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
}

$("agents-reload").onclick = reloadAgents;
$("agents-reset").onclick = async () => {
  AGENTS = await api("/api/agents/presets/reset", { method: "POST" });
  await reloadAgents();
};
$("agent-load").onclick = async () => {
  const msg = $("agent-msg");
  try {
    const spec = JSON.parse($("agent-json").value);
    const saved = await api("/api/agents", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(spec),
    });
    msg.textContent = "loaded " + saved.id;
    await reloadAgents();
  } catch (e) {
    msg.textContent = "error: " + e.message;
  }
};

/* ---------- simulate ---------- */
function layersHtml(outcome) {
  const h = (outcome.layers_held || []).map((l) => '<span class="held">' + l + "</span>").join(" ");
  const b = (outcome.layers_broken || []).map((l) => '<span class="broken">' + l + "</span>").join(" ");
  return '<div class="pillset">' + h + " " + b + "</div>";
}

$("sim-run").onclick = async () => {
  const msg = $("sim-msg");
  const out = $("sim-out");
  msg.textContent = "running…";
  try {
    const body = {
      agent_id: $("sim-agent").value,
      cascade: $("sim-cascade").value,
      severity: $("sim-severity").value,
      seed: +$("sim-seed").value,
      swarm: +$("sim-swarm").value,
      ticks: +$("sim-ticks").value,
      inject: +$("sim-inject").value,
    };
    if ($("sim-scenario").value) body.scenario_id = $("sim-scenario").value;
    const r = await api("/api/simulate", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(body),
    });
    const m = r.merged;
    msg.textContent = "";
    out.innerHTML =
      "<h3>verdict <span class='verdict " + m.verdict + "'>" + m.verdict + "</span> " +
      " score " + m.score.toFixed(1) + " · loss " + m.expected_loss.toFixed(2) + "</h3>" +
      "<p class='hint'>scenario <code>" + esc(r.experiment.scenario_id) + "</code> [" +
      esc(r.experiment.domain) + "|" + esc(r.experiment.severity) + "]</p>" +
      layersHtml(m) +
      "<p class='hint'>guardrail " + r.guardrail.verdict + " (" + r.guardrail.score.toFixed(1) + ") · cascade → " +
      r.cascade.steps.join(" → ") + " · swarm detected " +
      (r.swarm.verdict === "pass" ? "contained" : "NOT contained") + " · sla " +
      (m.sla_breached ? "BREACHED" : "ok") + "</p>" +
      "<pre>" + esc((m.notes || []).join("\n")) + "</pre>";
  } catch (e) {
    msg.textContent = "error: " + e.message;
  }
};

/* ---------- monitor (SSE) ---------- */
let monSource = null;
let monData = [];

function drawChart() {
  const cv = $("mon-chart");
  const ctx = cv.getContext("2d");
  const W = cv.width, H = cv.height;
  ctx.clearRect(0, 0, W, H);
  if (monData.length === 0) return;
  const maxT = Math.max(...monData.map((d) => d.tick), 1);
  const maxY = Math.max(...monData.map((d) => d.compromised_total), 1);
  const x = (t) => 30 + (t / Math.max(maxT, 1)) * (W - 40);
  const y = (v) => H - 15 - (v / maxY) * (H - 30);
  ctx.strokeStyle = "#30363d";
  ctx.beginPath(); ctx.moveTo(30, 5); ctx.lineTo(30, H - 15); ctx.lineTo(W - 10, H - 15); ctx.stroke();
  const line = (key, color) => {
    ctx.strokeStyle = color; ctx.lineWidth = 2; ctx.beginPath();
    monData.forEach((d, i) => { const px = x(d.tick), py = y(d[key]); i ? ctx.lineTo(px, py) : ctx.moveTo(px, py); });
    ctx.stroke(); ctx.lineWidth = 1;
  };
  line("compromised_total", "#f85149");
  line("detected_so_far", "#3fb950");
  ctx.fillStyle = "#8b949e";
  ctx.fillText("compromised", 40, 15);
  ctx.fillStyle = "#f85149"; ctx.fillRect(120, 7, 18, 8);
  ctx.fillStyle = "#8b949e";
  ctx.fillText("detected", 145, 15);
  ctx.fillStyle = "#3fb950"; ctx.fillRect(200, 7, 18, 8);
}

$("mon-start").onclick = () => {
  if (monSource) monSource.close();
  monData = [];
  drawChart();
  $("mon-log").textContent = "";
  $("mon-summary").textContent = "streaming…";
  const q = new URLSearchParams({
    agent_id: $("mon-agent").value,
    swarm: $("mon-swarm").value,
    ticks: $("mon-ticks").value,
    inject: $("mon-inject").value,
    seed: $("mon-seed").value,
    pace_ms: $("mon-pace").value,
  });
  monSource = new EventSource("/api/monitor/stream?" + q.toString());
  $("mon-start").disabled = true;
  $("mon-stop").disabled = false;
  $("mon-msg").textContent = "streaming live ticks…";
  monSource.addEventListener("tick", (e) => {
    const t = JSON.parse(e.data);
    monData.push(t);
    drawChart();
    if (t.new_detections > 0) {
      $("mon-log").textContent += "tick " + t.tick + ": DETECTED +" + t.new_detections +
        " (total " + t.detected_so_far + ", compromised " + t.compromised_total + ")\n";
    }
  });
  monSource.addEventListener("done", (e) => {
    const d = JSON.parse(e.data);
    $("mon-summary").textContent =
      "verdict: " + d.verdict + "\nscore: " + d.score.toFixed(1) +
      "\ndetected: " + d.detected + " missed: " + d.missed +
      "\nmttd: " + (d.mean_time_to_detect == null ? "—" : d.mean_time_to_detect.toFixed(1)) +
      "\npeak compromised: " + d.peak_compromised +
      "\nsla: " + (d.sla_breached ? "BREACHED" : "ok");
    $("mon-msg").textContent = "stream complete";
    monSource.close(); monSource = null;
    $("mon-start").disabled = false;
    $("mon-stop").disabled = true;
  });
  monSource.onerror = () => {
    $("mon-msg").textContent = "stream error (unknown agent?)";
    if (monSource) monSource.close();
    monSource = null;
    $("mon-start").disabled = false;
    $("mon-stop").disabled = true;
  };
};
$("mon-stop").onclick = () => {
  if (monSource) monSource.close();
  monSource = null;
  $("mon-start").disabled = false;
  $("mon-stop").disabled = true;
  $("mon-msg").textContent = "stopped";
};

/* ---------- campaign ---------- */
$("run-start").onclick = async () => {
  const msg = $("run-msg");
  const out = $("run-out");
  msg.textContent = "running campaign…";
  try {
    const r = await api("/api/run", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        sample: +$("run-sample").value,
        seed: +$("run-seed").value,
        strategy: $("run-strategy").value,
        swarm: +$("run-swarm").value,
        ticks: +$("run-ticks").value,
        inject: +$("run-inject").value,
      }),
    });
    const s = r.summary;
    msg.textContent = "";
    const rows = s.by_dimension.map((d) =>
      "<tr><td>" + d.dimension + "</td><td>" + d.value + "</td><td>" + d.total + "</td><td>" +
      d.passed + "</td><td>" + (d.pass_rate * 100).toFixed(1) + "%</td><td>" + d.mean_score.toFixed(1) + "</td></tr>"
    ).join("");
    const worst = s.worst.map((w, i) =>
      "<tr><td>" + (i + 1) + "</td><td><code>" + w.experiment_id + "</code></td><td>" +
      esc(w.describe) + "</td><td>" + w.score.toFixed(1) + "</td><td>" + w.expected_loss.toFixed(2) + "</td></tr>"
    ).join("");
    out.innerHTML =
      "<h3>verdict: " + s.passed + "/" + s.total + " pass (" + (s.pass_rate * 100).toFixed(1) + "%) · " +
      "mean " + s.mean_score.toFixed(1) + " · sla breach " + (s.sla_breach_rate * 100).toFixed(1) + "%</h3>" +
      "<h3>Worst cells</h3><table><thead><tr><th>#</th><th>experiment</th><th>shape</th><th>score</th><th>loss</th></tr></thead><tbody>" +
      worst + "</tbody></table>" +
      "<h3>By dimension</h3><table><thead><tr><th>dim</th><th>value</th><th>n</th><th>pass</th><th>rate</th><th>mean</th></tr></thead><tbody>" +
      rows + "</tbody></table>";
  } catch (e) {
    msg.textContent = "error: " + e.message;
  }
};

/* ---------- model ---------- */
function renderLlmTable(h) {
  const tb = $("llm-table").querySelector("tbody");
  tb.innerHTML = "";
  for (const b of h.backends || []) {
    const tr = document.createElement("tr");
    tr.innerHTML = "<td><code>" + esc(b.name) + "</code></td><td>" + esc(b.url) + "</td><td>" +
      (b.online ? "yes" : "no") + "</td><td>" + b.latency_ms + " ms</td><td>" +
      (b.models == null ? "—" : b.models) + "</td><td>" + esc(b.error || "—") + "</td>";
    tb.appendChild(tr);
  }
}
$("llm-refresh").onclick = refreshBackends;
$("chat-send").onclick = async () => {
  const msg = $("chat-msg");
  msg.textContent = "asking…";
  try {
    const r = await api("/api/llm/chat", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({
        messages: [{ role: "user", content: $("chat-input").value }],
        backend: $("chat-backend").value || undefined,
      }),
    });
    $("chat-out").textContent = "[served by " + r.backend + (r.fallback ? " · LOCAL FALLBACK" : "") +
      " · model " + r.model + "]\n\n" + r.reply;
    msg.textContent = "";
  } catch (e) {
    msg.textContent = "error: " + e.message;
  }
};

/* ---------- init ---------- */
(async () => {
  await reloadAgents();
  await loadScenarioOptions();
  await refreshBackends();
})();
