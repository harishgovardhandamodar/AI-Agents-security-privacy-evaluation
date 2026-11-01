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

/* ---------- design & architecture ---------- */
let DESIGN_SRC = "";
let MERMAID_OK = false;

async function ensureMermaid() {
  if (window.mermaid) return true;
  if (ensureMermaid.tried) return false;
  ensureMermaid.tried = true;
  try {
    await new Promise((resolve, reject) => {
      const s = document.createElement("script");
      s.src = "/vendor/mermaid.min.js";
      s.onload = resolve;
      s.onerror = reject;
      document.head.appendChild(s);
    });
    window.mermaid.initialize({ startOnLoad: false, theme: "dark" });
    return true;
  } catch (e) {
    return false; // offline/no sibling checkout: diagrams stay code blocks
  }
}

function mdInline(s) {
  return String(s)
    .replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;")
    .replace(/`([^`]+)`/g, "<code>$1</code>")
    .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
    .replace(/\*([^*]+)\*/g, "<em>$1</em>")
    .replace(/\[([^\]]+)\]\(([^)]+)\)/g, '<a href="$2" target="_blank" rel="noopener">$1</a>');
}

function mdRender(md) {
  const lines = md.split("\n");
  let html = "", i = 0, inCode = false, codeLang = "", codeBuf = [], inTable = false;
  const flushCode = () => {
    const src = codeBuf.join("\n").replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
    html += codeLang === "mermaid"
      ? '<pre class="mermaid-src" data-mermaid="' + src.replace(/"/g, "&quot;") + '"><code>' + src + "</code></pre>"
      : "<pre><code>" + src + "</code></pre>";
    codeBuf = []; inCode = false; codeLang = "";
  };
  while (i < lines.length) {
    const ln = lines[i];
    const fence = ln.match(/^```(\w*)/);
    if (fence) {
      if (inCode) flushCode(); else { inCode = true; codeLang = fence[1] || ""; }
      i++; continue;
    }
    if (inCode) { codeBuf.push(ln); i++; continue; }
    const h = ln.match(/^(#{1,4})\s+(.*)/);
    if (h) {
      if (inTable) { html += "</tbody></table>"; inTable = false; }
      html += "<h" + h[1].length + ">" + mdInline(h[2]) + "</h" + h[1].length + ">";
      i++; continue;
    }
    if (/^\|.*\|$/.test(ln) && i + 1 < lines.length && /^\|[\s:\-|]+\|$/.test(lines[i + 1])) {
      const cells = (r) => r.replace(/^\||\|$/g, "").split("|").map((c) => "<td>" + mdInline(c.trim()) + "</td>").join("");
      const head = ln.replace(/^\||\|$/g, "").split("|").map((c) => "<th>" + mdInline(c.trim()) + "</th>").join("");
      html += "<table><thead><tr>" + head + "</tr></thead><tbody>";
      inTable = true; i += 2;
      while (i < lines.length && /^\|.*\|$/.test(lines[i])) {
        html += "<tr>" + cells(lines[i]) + "</tr>"; i++;
      }
      html += "</tbody></table>"; inTable = false;
      continue;
    }
    if (/^(\s*)[-*]\s+/.test(ln)) {
      let items = "";
      while (i < lines.length && /^(\s*)[-*]\s+/.test(lines[i])) {
        items += "<li>" + mdInline(lines[i].replace(/^(\s*)[-*]\s+/, "")) + "</li>"; i++;
      }
      html += "<ul>" + items + "</ul>";
      continue;
    }
    if (/^\s*>/.test(ln)) {
      html += "<blockquote>" + mdInline(ln.replace(/^\s*>\s?/, "")) + "</blockquote>";
      i++; continue;
    }
    if (/^\s*$/.test(ln)) { i++; continue; }
    html += "<p>" + mdInline(ln) + "</p>";
    i++;
  }
  if (inCode) flushCode();
  return html;
}

async function loadDesignDoc(id) {
  const d = await api("/api/design/" + encodeURIComponent(id));
  $("design-title").textContent = d.title;
  $("design-answers").textContent = d.answers || "";
  DESIGN_SRC = d.markdown;
  $("design-source").textContent = "view source";
  $("design-doc").innerHTML = mdRender(d.markdown);
  document.querySelectorAll("#design-list button").forEach((b) =>
    b.classList.toggle("on", b.dataset.id === id));
  if (await ensureMermaid()) {
    try {
      const els = document.querySelectorAll("#design-doc .mermaid-src");
      for (const el of els) {
        const src = el.dataset.mermaid
          .replace(/&quot;/g, '"').replace(/&gt;/g, ">").replace(/&lt;/g, "<").replace(/&amp;/g, "&");
        const div = document.createElement("div");
        div.className = "mermaid";
        div.textContent = src;
        el.replaceWith(div);
      }
      await window.mermaid.run({ nodes: document.querySelectorAll("#design-doc .mermaid") });
      MERMAID_OK = true;
    } catch (e) { /* keep code blocks */ }
  }
}

$("design-source").onclick = () => {
  const doc = $("design-doc");
  if ($("design-source").textContent === "view source") {
    doc.innerHTML = "<pre><code>" + esc(DESIGN_SRC) + "</code></pre>";
    $("design-source").textContent = "view rendered";
  } else {
    $("design-doc").innerHTML = mdRender(DESIGN_SRC);
    $("design-source").textContent = "view source";
  }
};

async function loadDesignList() {
  const { docs } = await api("/api/design");
  const list = $("design-list");
  list.innerHTML = "";
  let lastGroup = "";
  for (const d of docs) {
    if (d.group !== lastGroup) {
      const g = document.createElement("div");
      g.className = "design-group";
      g.textContent = d.group;
      list.appendChild(g);
      lastGroup = d.group;
    }
    const b = document.createElement("button");
    b.dataset.id = d.id;
    b.title = d.answers;
    b.innerHTML = "<strong>" + esc(d.title) + "</strong><br><span>" + esc(d.answers) + "</span>";
    b.onclick = () => loadDesignDoc(d.id);
    list.appendChild(b);
  }
  if (docs.length) await loadDesignDoc(docs[0].id);
}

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
  await loadDesignList();
  await refreshBackends();
})();
