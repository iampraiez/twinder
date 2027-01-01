import { fetchMatchPair } from "./api.js";

function el(tag, attrs = {}, children = []) {
  const node = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (k === "class") node.className = v;
    else if (k === "text") node.textContent = v;
    else if (k.startsWith("on") && typeof v === "function") node.addEventListener(k.slice(2), v);
    else if (v !== undefined && v !== null) node.setAttribute(k, String(v));
  }
  for (const child of Array.isArray(children) ? children : [children]) {
    if (child == null) continue;
    node.appendChild(typeof child === "string" ? document.createTextNode(child) : child);
  }
  return node;
}

function svgEl(tag, attrs = {}, children = []) {
  const node = document.createElementNS("http://www.w3.org/2000/svg", tag);
  for (const [k, v] of Object.entries(attrs)) {
    if (v !== undefined && v !== null) node.setAttribute(k, String(v));
  }
  for (const child of Array.isArray(children) ? children : [children]) {
    if (child == null) continue;
    node.appendChild(typeof child === "string" ? document.createTextNode(child) : child);
  }
  return node;
}

function miniCircumplex(a, b) {
  const s = 180;
  const p = 24;
  const span = s - p * 2;
  const ax = p + a.warmth * span;
  const ay = s - p - a.dominance * span;
  const bx = p + b.warmth * span;
  const by = s - p - b.dominance * span;
  const close = Math.hypot(ax - bx, ay - by) < 30;
  const lay = Math.max(20, close ? Math.min(ay, by) - 10 : ay - 9);
  const lby = Math.min(s - 12, close ? Math.max(ay, by) + 14 : by + 14);

  return svgEl("svg", { viewBox: `0 0 ${s} ${s}`, role: "img", "aria-label": "Social Dynamic" }, [
    svgEl("circle", { cx: s / 2, cy: s / 2, r: span / 2, fill: "#faf8f5", stroke: "rgba(28,25,23,0.12)" }),
    svgEl("line", { x1: p, y1: s / 2, x2: s - p, y2: s / 2, stroke: "rgba(28,25,23,0.1)", "stroke-dasharray": "3 3" }),
    svgEl("line", { x1: s / 2, y1: p, x2: s / 2, y2: s - p, stroke: "rgba(28,25,23,0.1)", "stroke-dasharray": "3 3" }),
    svgEl("line", { x1: ax, y1: ay, x2: bx, y2: by, stroke: "#b85d43", "stroke-width": 1.4, "stroke-dasharray": "4 3" }),
    svgEl("circle", { cx: ax, cy: ay, r: 5, fill: "#b85d43", stroke: "#fff", "stroke-width": 1.5 }),
    svgEl("text", { x: ax, y: lay, "text-anchor": "middle", fill: "#1c1917", "font-size": 8.5, "font-weight": 600 }, `@${a.handle.split(".")[0]}`),
    svgEl("circle", { cx: bx, cy: by, r: 5, fill: "#465775", stroke: "#fff", "stroke-width": 1.5 }),
    svgEl("text", { x: bx, y: lby, "text-anchor": "middle", fill: "#1c1917", "font-size": 8.5, "font-weight": 600 }, `@${b.handle.split(".")[0]}`),
  ]);
}

function miniCircadian(hA, hB) {
  const s = 180;
  const m = s / 2;
  const r0 = 36;
  const amp = 32;
  const mx = Math.max(0.05, ...hA, ...hB);
  const path = (h) =>
    h
      .map((v, i) => {
        const ang = (i / 24) * Math.PI * 2 - Math.PI / 2;
        const r = r0 + (v / mx) * amp;
        return `${i === 0 ? "M" : "L"}${(m + Math.cos(ang) * r).toFixed(1)},${(m + Math.sin(ang) * r).toFixed(1)}`;
      })
      .join(" ") + " Z";

  return svgEl("svg", { viewBox: `0 0 ${s} ${s}`, role: "img", "aria-label": "Active Hours" }, [
    svgEl("circle", { cx: m, cy: m, r: r0 + amp, fill: "#faf8f5", stroke: "rgba(28,25,23,0.1)" }),
    svgEl("circle", { cx: m, cy: m, r: r0, fill: "#fff", stroke: "rgba(28,25,23,0.12)" }),
    svgEl("text", { x: m, y: 13, "text-anchor": "middle", fill: "#9a938c", "font-size": 8, "font-family": "JetBrains Mono, monospace" }, "00 UTC"),
    svgEl("text", { x: m, y: s - 6, "text-anchor": "middle", fill: "#9a938c", "font-size": 8, "font-family": "JetBrains Mono, monospace" }, "12 UTC"),
    svgEl("path", { d: path(hA), fill: "rgba(184, 93, 67, 0.24)", stroke: "#b85d43", "stroke-width": 1.4 }),
    svgEl("path", { d: path(hB), fill: "rgba(70, 87, 117, 0.22)", stroke: "#465775", "stroke-width": 1.4 }),
  ]);
}

async function init() {
  const params = new URLSearchParams(window.location.search);
  const a = params.get("a") || "mira.design";
  const b = params.get("b") || "kael.rs";
  const mode = params.get("mode") || "romance";

  const backUrl = `/?a=${encodeURIComponent(a)}&b=${encodeURIComponent(b)}&mode=${encodeURIComponent(mode)}`;
  document.getElementById("back-to-app").href = backUrl;

  const pngUrl = `/og/match.png?a=${encodeURIComponent(a)}&b=${encodeURIComponent(b)}&mode=${encodeURIComponent(mode)}`;
  const dlBtn = document.getElementById("download-png-btn");
  dlBtn.href = pngUrl;
  dlBtn.download = `twinder-${a}-x-${b}.png`;

  try {
    const r = await fetchMatchPair(a, b, mode);
    document.title = `@${r.user_a.handle} × @${r.user_b.handle} (${r.overall_score.toFixed(1)}) — twinder`;

    const overlapText = r.peak_overlap_hours_utc.length
      ? r.peak_overlap_hours_utc.map((h) => `${String(h).padStart(2, "0")}:00`).join(" · ") + " UTC"
      : "Async schedules";

    const obsessions = r.shared_obsessions.length
      ? r.shared_obsessions.slice(0, 4).map((t) => `#${t}`).join("  ")
      : "Fresh perspectives";

    const card = el("article", { class: "poster-card" }, [
      el("div", { class: "poster-top" }, [
        el("span", { class: "poster-lens", text: `${r.mode} lens` }),
        el("span", { class: "confidence-chip", text: r.confidence_label }),
      ]),
      el("div", { class: "poster-hero" }, [
        el("div", {}, [
          el("h1", { class: "poster-pair", text: `@${r.user_a.handle} × @${r.user_b.handle}` }),
          el("p", { class: "poster-archetype", text: r.archetype }),
          el("p", { class: "poster-summary", text: r.archetype_summary }),
        ]),
        el("div", { class: "poster-score-wrap" }, [
          el("div", { class: "poster-score", text: r.overall_score.toFixed(1) }),
          el("span", { class: "poster-grade", text: `${r.grade} · ${r.tier_label}` }),
        ]),
      ]),
      el("div", { class: "poster-stats-row" }, [
        el("div", { class: "poster-stat-box" }, [
          el("h4", { text: "Shared Obsessions" }),
          el("p", { text: obsessions }),
        ]),
        el("div", { class: "poster-stat-box" }, [
          el("h4", { text: "Peak Overlap Window" }),
          el("p", { text: overlapText }),
        ]),
      ]),
      el("div", { class: "poster-visuals" }, [
        el("div", { class: "poster-mini-viz" }, [
          el("span", { text: "Social Dynamic" }),
          miniCircumplex(r.circumplex[0], r.circumplex[1]),
        ]),
        el("div", { class: "poster-mini-viz" }, [
          el("span", { text: "Active Hours" }),
          miniCircadian(r.circadian_a, r.circadian_b),
        ]),
      ]),
      el(
        "div",
        { class: "poster-pillars" },
        r.pillars.map((p) =>
          el("div", { class: "poster-pillar-item" }, [
            el("div", { class: "poster-pillar-top" }, [
              el("strong", { text: p.name }),
              el("span", { text: p.available ? p.score.toFixed(1) : "N/A" }),
            ]),
            el("div", { class: "bar-track" }, [
              el("div", {
                class: `bar-fill${p.available ? "" : " is-muted"}`,
                style: `width: ${p.available ? Math.max(4, p.score) : 0}%`,
              }),
            ]),
          ])
        )
      ),
      el("div", { class: "poster-stats-row" }, [
        el("div", { class: "poster-stat-box" }, [
          el("h4", { text: "Why You Click" }),
          el("p", { text: r.chemistry_highlights[0] || "" }),
        ]),
        el("div", { class: "poster-stat-box" }, [
          el("h4", { text: "Where You Might Clash" }),
          el("p", { text: r.friction_points[0] || "" }),
        ]),
      ]),
      el("p", {
        class: "poster-summary",
        text: "Note: Accuracy depends on how much public post history is available — limited data means a best-effort estimate.",
      }),
    ]);

    document.getElementById("card-mount").replaceChildren(card);
    document.getElementById("card-actions").hidden = false;

    const copyBtn = document.getElementById("copy-card-link");
    copyBtn.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(window.location.href);
        copyBtn.textContent = "✓ Link Copied";
        setTimeout(() => {
          copyBtn.textContent = "Copy Match Link";
        }, 1600);
      } catch {
        copyBtn.textContent = "Copy from URL bar";
      }
    });
  } catch (err) {
    const errBox = document.getElementById("card-error");
    errBox.hidden = false;
    errBox.textContent = err.message;
  }
}

init();
