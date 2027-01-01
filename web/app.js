import {
  fetchHealth,
  fetchMatchPair,
  fetchProfiles,
  fetchTopMatches,
  storeEditKey,
  syncFingerprint,
} from "./api.js";
import { extractFingerprintLocally } from "./extractor.js";

const MODE_HINTS = {
  romance: "Dominance balance · emotional stability · values",
  friendship: "Shared obsessions · warmth · social graph · synced clocks",
  intellectual: "Multi-facet topical depth · high Openness · constructive sparring",
};

const STORAGE_MY_HANDLE = "twinder_my_handle";
const STORAGE_LAST_TOP1 = "twinder_last_top1";
const STORAGE_LAST_POOL_COUNT = "twinder_last_pool_count";

const state = {
  view: "archive",
  mode: "romance",
  includeSamples: false,
  myHandle: localStorage.getItem(STORAGE_MY_HANDLE) || "",
  profiles: [],
  lastTop3: null,
  selectedTop3Idx: 0,
  lastPair: null,
  top3Seq: 0,
  pairSeq: 0,
};

function syncLensVisibility() {
  const hasTop3Data = state.view === "top3" && Boolean(state.lastTop3?.top_matches?.length);
  const hasPairData = state.view === "pair" && Boolean(state.lastPair);
  const show = hasTop3Data || hasPairData;
  document.getElementById("lens-deck").hidden = !show;
  document.getElementById("mode-hint").hidden = !show;
}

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

function animateScore(node, targetVal) {
  const start = performance.now();
  const duration = 480;
  function tick(now) {
    const t = Math.min(1, (now - start) / duration);
    const eased = 1 - Math.pow(1 - t, 3);
    node.textContent = (targetVal * eased).toFixed(1);
    if (t < 1) requestAnimationFrame(tick);
  }
  requestAnimationFrame(tick);
}

function setToggleIndex(containerId, activeBtn) {
  const container = document.getElementById(containerId);
  if (!container || !activeBtn) return;
  container.style.setProperty("--idx", activeBtn.dataset.idx ?? "0");
  container.querySelectorAll(".toggle-opt").forEach((btn) => {
    const active = btn === activeBtn;
    btn.classList.toggle("is-active", active);
    if (btn.getAttribute("role") === "tab") {
      btn.setAttribute("aria-selected", String(active));
    }
  });
}

function setLoading(btn, loading) {
  btn.disabled = loading;
  btn.classList.toggle("is-loading", loading);
}

function showError(msg, { offerJoin = false, inviteTarget = null, inviter = null } = {}) {
  const box = document.getElementById("global-error");
  box.replaceChildren();
  if (!msg) {
    box.hidden = true;
    return;
  }
  box.hidden = false;
  box.appendChild(el("span", { text: msg }));
  const actions = el("div", { style: "display:flex;gap:8px;flex-wrap:wrap" });

  if (inviteTarget) {
    const inviteBtn = el("button", {
      class: "alert-action",
      type: "button",
      text: `Challenge @${inviteTarget} to Join`,
    });
    inviteBtn.addEventListener("click", async () => {
      const url = new URL(window.location.origin);
      url.searchParams.set("invite", inviter || state.myHandle || "a friend");
      url.searchParams.set("target", inviteTarget);
      try {
        await navigator.clipboard.writeText(url.toString());
        inviteBtn.textContent = "✓ Invite Link Copied";
      } catch {
        inviteBtn.textContent = url.toString();
      }
    });
    actions.appendChild(inviteBtn);
  }

  if (offerJoin) {
    actions.appendChild(
      el("button", {
        class: "alert-action",
        type: "button",
        text: "Upload Archive →",
        onclick: () => switchView("archive"),
      })
    );
  }

  if (actions.childNodes.length) box.appendChild(actions);
}

function platformBadge(platform) {
  if (platform === "x_archive") {
    return el("span", { class: "source-badge is-archive", text: "Member" });
  }
  return el("span", { class: "source-badge", text: "Sample" });
}

function activePoolParam() {
  // community_index = everyone (real + samples), my_circle = real members only
  return state.includeSamples ? "community_index" : "my_circle";
}

function visibleProfiles() {
  return state.includeSamples
    ? state.profiles
    : state.profiles.filter((p) => p.platform === "x_archive");
}

function switchView(view) {
  state.view = view;
  showError(null);
  const navBtn = document.querySelector(`#nav-toggle [data-view="${view}"]`);
  setToggleIndex("nav-toggle", navBtn);

  document.getElementById("archive-deck-title").hidden = view !== "archive";
  document.getElementById("top3-form").hidden = view !== "top3";
  document.getElementById("pair-form").hidden = view !== "pair";

  document.getElementById("archive-chips-hint").hidden = view !== "archive";
  document.getElementById("top3-quick-chips").hidden = view !== "top3";
  document.getElementById("pair-quick-chips").hidden = view !== "pair";

  document.getElementById("view-archive").hidden = view !== "archive";
  document.getElementById("view-top3").hidden = view !== "top3";
  document.getElementById("view-pair").hidden = view !== "pair";

  if (view === "top3") {
    const input = document.getElementById("top3-handle");
    if (!input.value.trim() && state.myHandle) {
      input.value = state.myHandle;
    }
    if (input.value.trim()) {
      runTop3();
    } else {
      state.lastTop3 = null;
      renderTop3EmptyPrompt();
    }
  } else if (view === "pair") {
    const a = document.getElementById("pair-handle-a");
    const b = document.getElementById("pair-handle-b");
    if (!a.value.trim() && state.myHandle) a.value = state.myHandle;
    if (a.value.trim() && b.value.trim()) {
      runPair();
    } else {
      state.lastPair = null;
      renderPairEmptyPrompt();
    }
  }
  syncLensVisibility();
}

function switchMode(mode) {
  state.mode = mode;
  const modeBtn = document.querySelector(`#lens-toggle [data-mode="${mode}"]`);
  setToggleIndex("lens-toggle", modeBtn);
  document.getElementById("mode-hint").textContent = MODE_HINTS[mode] || "";

  if (state.view === "top3" && document.getElementById("top3-handle").value.trim()) {
    runTop3();
  } else if (state.view === "pair" && state.lastPair) {
    runPair();
  }
}

function renderTop3EmptyPrompt() {
  const container = document.getElementById("top3-results");
  container.replaceChildren(
    el("div", { class: "empty-stage-card" }, [
      el("h2", { text: "Upload your archive first to unlock your Top 3." }),
      el("p", {
        text: "Drop your X Archive in the Join tab — your tweets stay on your device, and your Top 3 will automatically update whenever new people join.",
      }),
      el("div", { style: "display:flex;gap:10px;flex-wrap:wrap" }, [
        el("button", {
          class: "btn-custom",
          type: "button",
          text: "Join the Pool →",
          onclick: () => switchView("archive"),
        }),
      ]),
    ])
  );
}

function renderPairEmptyPrompt() {
  const container = document.getElementById("pair-results");
  container.replaceChildren(
    el("div", { class: "empty-stage-card" }, [
      el("h2", { text: "Grade any two people in the pool." }),
      el("p", {
        text: "1v1 Grade compares any two handles that have joined twinder. Pick two handles from the chips above, or type a friend's handle to send them a Challenge Link.",
      }),
    ])
  );
}

function renderCircumplexSvg(a, b) {
  const size = 210;
  const pad = 26;
  const span = size - pad * 2;
  const cx = pad + a.warmth * span;
  const cy = size - pad - a.dominance * span;
  const bx = pad + b.warmth * span;
  const by = size - pad - b.dominance * span;

  const close = Math.hypot(cx - bx, cy - by) < 34;
  const labelAY = Math.max(24, close ? Math.min(cy, by) - 11 : cy - 10);
  const labelBY = Math.min(size - 16, close ? Math.max(cy, by) + 16 : by + 15);

  return svgEl("svg", { viewBox: `0 0 ${size} ${size}`, role: "img", "aria-label": "Social Dynamic chart" }, [
    svgEl("circle", { cx: size / 2, cy: size / 2, r: span / 2, fill: "#faf8f5", stroke: "rgba(28,25,23,0.12)", "stroke-width": 1 }),
    svgEl("line", { x1: pad, y1: size / 2, x2: size - pad, y2: size / 2, stroke: "rgba(28,25,23,0.11)", "stroke-dasharray": "3 3" }),
    svgEl("line", { x1: size / 2, y1: pad, x2: size / 2, y2: size - pad, stroke: "rgba(28,25,23,0.11)", "stroke-dasharray": "3 3" }),
    svgEl("text", { x: size / 2, y: 14, "text-anchor": "middle", fill: "#9a938c", "font-size": 8.5, "font-family": "JetBrains Mono, monospace" }, "ASSERTIVE"),
    svgEl("text", { x: size / 2, y: size - 7, "text-anchor": "middle", fill: "#9a938c", "font-size": 8.5, "font-family": "JetBrains Mono, monospace" }, "YIELDING"),
    svgEl("text", { x: 6, y: size / 2 + 3, "text-anchor": "start", fill: "#9a938c", "font-size": 8.5, "font-family": "JetBrains Mono, monospace" }, "COOL"),
    svgEl("text", { x: size - 5, y: size / 2 + 3, "text-anchor": "end", fill: "#9a938c", "font-size": 8.5, "font-family": "JetBrains Mono, monospace" }, "WARM"),
    svgEl("line", { x1: cx, y1: cy, x2: bx, y2: by, stroke: "#b85d43", "stroke-width": 1.5, "stroke-dasharray": "4 3", opacity: 0.72 }),
    svgEl("circle", { cx, cy, r: 5.5, fill: "#b85d43", stroke: "#ffffff", "stroke-width": 1.8 }),
    svgEl("text", { x: cx, y: labelAY, "text-anchor": "middle", fill: "#1c1917", "font-size": 9, "font-weight": 600 }, `@${a.handle.split(".")[0]}`),
    svgEl("circle", { cx: bx, cy: by, r: 5.5, fill: "#465775", stroke: "#ffffff", "stroke-width": 1.8 }),
    svgEl("text", { x: bx, y: labelBY, "text-anchor": "middle", fill: "#1c1917", "font-size": 9, "font-weight": 600 }, `@${b.handle.split(".")[0]}`),
  ]);
}

function renderCircadianSvg(histA, histB) {
  const size = 210;
  const mid = size / 2;
  const baseR = 44;
  const maxAmp = 36;
  const maxVal = Math.max(0.05, ...histA, ...histB);

  function ringPath(hist) {
    return (
      hist
        .map((v, h) => {
          const angle = (h / 24) * Math.PI * 2 - Math.PI / 2;
          const r = baseR + (v / maxVal) * maxAmp;
          const x = mid + Math.cos(angle) * r;
          const y = mid + Math.sin(angle) * r;
          return `${h === 0 ? "M" : "L"}${x.toFixed(1)},${y.toFixed(1)}`;
        })
        .join(" ") + " Z"
    );
  }

  return svgEl("svg", { viewBox: `0 0 ${size} ${size}`, role: "img", "aria-label": "Active Hours clock" }, [
    svgEl("circle", { cx: mid, cy: mid, r: baseR + maxAmp, fill: "#faf8f5", stroke: "rgba(28,25,23,0.1)", "stroke-width": 1 }),
    svgEl("circle", { cx: mid, cy: mid, r: baseR, fill: "#ffffff", stroke: "rgba(28,25,23,0.12)", "stroke-width": 1 }),
    svgEl("text", { x: mid, y: 14, "text-anchor": "middle", fill: "#9a938c", "font-size": 8.5, "font-family": "JetBrains Mono, monospace" }, "00 UTC"),
    svgEl("text", { x: size - 5, y: mid + 3, "text-anchor": "end", fill: "#9a938c", "font-size": 8.5, "font-family": "JetBrains Mono, monospace" }, "06"),
    svgEl("text", { x: mid, y: size - 6, "text-anchor": "middle", fill: "#9a938c", "font-size": 8.5, "font-family": "JetBrains Mono, monospace" }, "12 UTC"),
    svgEl("text", { x: 6, y: mid + 3, "text-anchor": "start", fill: "#9a938c", "font-size": 8.5, "font-family": "JetBrains Mono, monospace" }, "18"),
    svgEl("path", { d: ringPath(histA), fill: "rgba(184, 93, 67, 0.22)", stroke: "#b85d43", "stroke-width": 1.5 }),
    svgEl("path", { d: ringPath(histB), fill: "rgba(70, 87, 117, 0.20)", stroke: "#465775", "stroke-width": 1.5 }),
  ]);
}

function renderDetailStage(report) {
  const shareBtn = el("button", { class: "icon-btn", type: "button", text: "Copy link" });
  shareBtn.addEventListener("click", async () => {
    const url = new URL(window.location.origin);
    url.searchParams.set("a", report.user_a.handle);
    url.searchParams.set("b", report.user_b.handle);
    url.searchParams.set("mode", report.mode);
    try {
      await navigator.clipboard.writeText(url.toString());
      shareBtn.textContent = "✓ Copied";
      setTimeout(() => {
        shareBtn.textContent = "Copy link";
      }, 1600);
    } catch {
      window.history.replaceState({}, "", url.toString());
      shareBtn.textContent = "✓ URL updated";
    }
  });

  const pillarsEl = el(
    "div",
    { class: "pillars-list" },
    report.pillars.map((p, idx) => {
      const fill = el("div", {
        class: `bar-fill${p.available ? "" : " is-muted"}`,
        style: "width: 0%",
      });
      requestAnimationFrame(() => {
        setTimeout(() => {
          fill.style.width = `${p.available ? Math.max(4, p.score) : 0}%`;
        }, 35 + idx * 42);
      });
      return el("div", { class: "pillar-row", title: p.theory }, [
        el("div", { class: "pillar-head" }, [
          el("div", {}, [
            el("span", { class: "pillar-name", text: p.name }),
            el("span", {
              class: "pillar-weight",
              text: p.available ? `${Math.round(p.effective_weight * 100)}%` : "redistributed",
            }),
          ]),
          el("span", {
            class: "pillar-val",
            text: p.available ? p.score.toFixed(1) : "N/A",
          }),
        ]),
        el("div", { class: "bar-track" }, [fill]),
        el("p", { class: "pillar-insight", text: p.insight }),
      ]);
    })
  );

  const evidenceEl = el("div", { class: "evidence-strip" }, [
    el("div", { class: "evidence-col" }, [
      el("h4", { text: "Why You Click" }),
      el("p", { text: report.chemistry_highlights[0] || "" }),
    ]),
    el("div", { class: "evidence-col" }, [
      el("h4", { text: "Potential Friction" }),
      el("p", { text: report.friction_points[0] || "" }),
    ]),
  ]);

  const visualsCol = el("div", { class: "visuals-col" }, [
    el("div", { class: "visual-card" }, [
      el("div", { class: "visual-head" }, [
        el("h3", { text: "Social Dynamic" }),
        el("span", { text: "Warmth × Assertiveness" }),
      ]),
      el("div", { class: "svg-wrap" }, [renderCircumplexSvg(report.circumplex[0], report.circumplex[1])]),
    ]),
    el("div", { class: "visual-card" }, [
      el("div", { class: "visual-head" }, [
        el("h3", { text: "Active Hours" }),
        el("span", { text: "When you're both online" }),
      ]),
      el("div", { class: "svg-wrap" }, [renderCircadianSvg(report.circadian_a, report.circadian_b)]),
    ]),
  ]);

  const cardUrl = `/card?a=${encodeURIComponent(report.user_a.handle)}&b=${encodeURIComponent(report.user_b.handle)}&mode=${encodeURIComponent(report.mode)}`;
  const cardLink = el("a", {
    class: "icon-btn",
    href: cardUrl,
    text: "Share card ↗",
  });

  const scoreNode = el("span", { class: "big-score", text: "0.0" });
  animateScore(scoreNode, report.overall_score);

  const detailMain = el("div", { class: "detail-main" }, [
    el("div", { class: "report-header" }, [
      el("div", { class: "report-identity" }, [
        el("h2", {
          class: "report-pair-title",
          text: `@${report.user_a.handle} × @${report.user_b.handle}`,
        }),
        el("p", {
          class: "report-archetype-line",
          text: `${report.archetype} — ${report.archetype_summary}`,
        }),
        el("div", { class: "report-badges" }, [
          el("span", {
            class: "confidence-chip",
            text: report.confidence_label,
            title: "Accuracy scales with how much post history is available",
          }),
          shareBtn,
          cardLink,
        ]),
      ]),
      el("div", { class: "big-grade-box" }, [
        scoreNode,
        el("div", { class: "big-grade-meta" }, [
          el("span", { class: "big-letter", text: report.grade }),
          el("span", { class: "big-tier", text: report.tier_label }),
        ]),
      ]),
    ]),
    pillarsEl,
    evidenceEl,
  ]);

  return el("div", { class: "detail-stage" }, [detailMain, visualsCol]);
}

function renderTop3Results() {
  const container = document.getElementById("top3-results");
  container.replaceChildren();
  const data = state.lastTop3;
  if (!data) return;

  if (!data.top_matches.length) {
    const inviteBtn = el("button", {
      class: "btn-custom",
      type: "button",
      text: "Copy Invite Link for Friends",
    });
    inviteBtn.addEventListener("click", async () => {
      const url = new URL(window.location.origin);
      url.searchParams.set("invite", data.subject.handle);
      try {
        await navigator.clipboard.writeText(url.toString());
        inviteBtn.textContent = "✓ Invite Link Copied";
      } catch {
        inviteBtn.textContent = url.toString();
      }
    });

    container.appendChild(
      el("div", { class: "empty-stage-card" }, [
        el("h2", { text: "You're first in the real pool!" }),
        el("p", {
          text: "No other real members have joined yet. Share your invite link with friends — or flip the Samples switch on to preview how matching works right now. Your matches auto-refresh as people join.",
        }),
        el("div", { style: "display:flex;gap:10px;flex-wrap:wrap" }, [inviteBtn]),
      ])
    );
    syncLensVisibility();
    return;
  }

  // Track if a brand-new #1 match appeared since last check!
  if (state.myHandle && data.subject.handle.toLowerCase() === state.myHandle.toLowerCase()) {
    const top1 = data.top_matches[0].user_b.handle;
    const prevTop1 = localStorage.getItem(STORAGE_LAST_TOP1);
    if (prevTop1 && prevTop1 !== top1) {
      showLiveUpdate(`New #1 match unlocked: @${top1} (${data.top_matches[0].overall_score.toFixed(1)})!`);
    }
    localStorage.setItem(STORAGE_LAST_TOP1, top1);
  }

  const notifyBtn =
    "Notification" in window && Notification.permission === "default"
      ? el("button", {
          class: "icon-btn",
          type: "button",
          text: "Notify on new match",
          onclick: async (e) => {
            const perm = await Notification.requestPermission();
            e.target.textContent = perm === "granted" ? "✓ Alerts on" : "Alerts off";
          },
        })
      : null;

  const leftRail = el("aside", { class: "left-rail", "aria-label": "Top 3 matches" }, [
    el("div", { class: "rail-meta" }, [
      el("h2", {}, [`@${data.subject.handle}`, platformBadge(data.subject.platform)]),
      notifyBtn || el("span", { text: `${data.candidates_evaluated} scored · ${data.mode}` }),
    ]),
    el(
      "div",
      { class: "cards-stack" },
      data.top_matches.map((m, idx) =>
        el(
          "article",
          {
            class: `match-card${idx === state.selectedTop3Idx ? " is-selected" : ""}`,
            tabindex: "0",
            onclick: () => {
              state.selectedTop3Idx = idx;
              renderTop3Results();
            },
            onkeydown: (e) => {
              if (e.key === "Enter" || e.key === " ") {
                e.preventDefault();
                state.selectedTop3Idx = idx;
                renderTop3Results();
              }
            },
          },
          [
            el("div", { class: "card-top" }, [
              el("div", { class: "card-identity" }, [
                el("div", {}, [
                  el("span", { class: "rank-tag", text: `#${idx + 1} Match` }),
                  platformBadge(m.user_b.platform),
                ]),
                el("p", { class: "handle-name", text: m.user_b.display_name }),
                el("span", { class: "handle-sub", text: `@${m.user_b.handle}` }),
              ]),
              el("div", { class: "score-badge" }, [
                el("div", { class: "score-num", text: m.overall_score.toFixed(1) }),
                el("span", { class: "grade-pill", text: m.grade }),
              ]),
            ]),
            el("p", { class: "card-archetype", text: m.archetype }),
            el(
              "div",
              { class: "mini-tags" },
              (m.shared_obsessions.length ? m.shared_obsessions.slice(0, 3) : m.user_b.tags.slice(0, 3)).map((t) =>
                el("span", { class: "mini-tag", text: `#${t}` })
              )
            ),
          ]
        )
      )
    ),
  ]);

  const selected = data.top_matches[state.selectedTop3Idx] || data.top_matches[0];
  container.appendChild(el("div", { class: "cockpit-grid" }, [leftRail, renderDetailStage(selected)]));
  syncLensVisibility();
}

function showLiveUpdate(msg) {
  const banner = document.getElementById("live-update-banner");
  banner.replaceChildren();
  if (!msg) {
    banner.hidden = true;
    return;
  }
  banner.hidden = false;
  banner.appendChild(el("span", { text: msg }));
  banner.appendChild(
    el("button", {
      class: "icon-btn",
      type: "button",
      text: "Dismiss",
      onclick: () => {
        banner.hidden = true;
      },
    })
  );
}

async function runTop3({ silent = false } = {}) {
  const input = document.getElementById("top3-handle");
  const btn = document.getElementById("top3-submit");
  const handle = input.value.trim().replace(/^@+/, "");
  if (!silent) showError(null);
  if (!handle) {
    renderTop3EmptyPrompt();
    return;
  }
  const seq = ++state.top3Seq;
  if (!silent) setLoading(btn, true);
  try {
    const res = await fetchTopMatches(handle, state.mode, activePoolParam());
    if (seq !== state.top3Seq) return;
    state.lastTop3 = res;
    state.selectedTop3Idx = 0;
    renderTop3Results();
    refreshIndexCount();
  } catch (err) {
    if (seq === state.top3Seq && !silent) {
      showError(err.message, { offerJoin: true });
    }
  } finally {
    if (seq === state.top3Seq && !silent) setLoading(btn, false);
  }
}

async function runPair() {
  const a = document.getElementById("pair-handle-a").value.trim().replace(/^@+/, "");
  const b = document.getElementById("pair-handle-b").value.trim().replace(/^@+/, "");
  const btn = document.getElementById("pair-submit");
  showError(null);
  if (!a || !b) {
    showError("Enter two handles that are in the pool to calculate a 1v1 grade.");
    return;
  }
  const seq = ++state.pairSeq;
  setLoading(btn, true);
  try {
    const report = await fetchMatchPair(a, b, state.mode);
    if (seq !== state.pairSeq) return;
    state.lastPair = report;
    const container = document.getElementById("pair-results");
    container.replaceChildren(renderDetailStage(report));
    syncLensVisibility();
    refreshIndexCount();
  } catch (err) {
    if (seq === state.pairSeq) {
      const missingMatch = err.message.match(/@([a-zA-Z0-9._-]+)/);
      const missing = missingMatch ? missingMatch[1] : b;
      const inviter = missing.toLowerCase() === b.toLowerCase() ? a : b;
      showError(err.message, { offerJoin: true, inviteTarget: missing, inviter });
    }
  } finally {
    if (seq === state.pairSeq) setLoading(btn, false);
  }
}

function populateQuickChips() {
  const list = visibleProfiles();
  const top3Chips = document.getElementById("top3-quick-chips");
  top3Chips.replaceChildren(
    el("span", { class: "chips-label", text: "In pool:" }),
    ...list.slice(0, 6).map((p) =>
      el("button", {
        class: "chip-btn",
        type: "button",
        text: `@${p.handle}`,
        onclick: () => {
          document.getElementById("top3-handle").value = p.handle;
          runTop3();
        },
      })
    )
  );

  const pairChips = document.getElementById("pair-quick-chips");
  const pairNodes = [el("span", { class: "chips-label", text: "In pool (tap to fill):" })];
  for (const p of list.slice(0, 6)) {
    pairNodes.push(
      el("button", {
        class: "chip-btn",
        type: "button",
        text: `@${p.handle}`,
        onclick: () => {
          const a = document.getElementById("pair-handle-a");
          const b = document.getElementById("pair-handle-b");
          if (!a.value.trim()) a.value = p.handle;
          else if (!b.value.trim() || a.value.trim() === p.handle) b.value = p.handle;
          else {
            a.value = b.value;
            b.value = p.handle;
          }
          if (a.value.trim() && b.value.trim()) runPair();
        },
      })
    );
  }
  pairChips.replaceChildren(...pairNodes);
}

async function refreshIndexCount({ checkGrowth = false } = {}) {
  try {
    const [health, profiles] = await Promise.all([fetchHealth(), fetchProfiles()]);
    state.profiles = profiles;

    const prevCount = Number(localStorage.getItem(STORAGE_LAST_POOL_COUNT) || "0");
    if (checkGrowth && prevCount > 0 && health.real_members > prevCount && state.myHandle) {
      const diff = health.real_members - prevCount;
      const note = `${diff} new ${diff === 1 ? "person" : "people"} joined the pool — refreshing your Top 3!`;
      showLiveUpdate(note);
      if ("Notification" in window && Notification.permission === "granted") {
        new Notification("twinder · New match activity", { body: note });
      }
      if (state.view === "top3") runTop3({ silent: true });
    }
    localStorage.setItem(STORAGE_LAST_POOL_COUNT, String(health.real_members));

    const visibleCount = state.includeSamples ? health.indexed_profiles : health.real_members;
    document.getElementById("index-count-badge").textContent = state.includeSamples
      ? `${health.real_members} real · ${visibleCount} total`
      : `${health.real_members} real in pool`;

    const datalist = document.getElementById("profile-suggestions");
    datalist.replaceChildren(
      ...visibleProfiles().map((p) =>
        el("option", {
          value: p.handle,
          text: `${p.display_name} (${p.platform === "x_archive" ? "Member" : "Sample"})`,
        })
      )
    );
    populateQuickChips();
  } catch {
    document.getElementById("index-count-badge").textContent = "offline";
  }
}

function wireEvents() {
  document.querySelectorAll("#nav-toggle .toggle-opt").forEach((btn) => {
    btn.addEventListener("click", () => switchView(btn.dataset.view));
  });

  document.querySelectorAll("#lens-toggle .toggle-opt").forEach((btn) => {
    btn.addEventListener("click", () => switchMode(btn.dataset.mode));
  });

  // Smart state + persistence for Richer Topic Signals toggle
  const richerInput = document.getElementById("richer-features");
  const richerRow = document.getElementById("richer-option-row");
  const richerHint = document.getElementById("richer-option-hint");
  const syncRicherUi = () => {
    const on = richerInput.checked;
    richerRow.classList.toggle("is-active", on);
    richerHint.textContent = on
      ? "Active · adds hashed subword patterns locally (zero raw text uploaded)"
      : "Standard keyword clusters · toggle on for local subword patterns";
  };
  richerInput.checked = localStorage.getItem("twinder_richer_features") === "1";
  syncRicherUi();
  richerInput.addEventListener("change", () => {
    localStorage.setItem("twinder_richer_features", richerInput.checked ? "1" : "0");
    syncRicherUi();
  });

  // Samples On/Off switch
  document.getElementById("samples-switch").addEventListener("change", (e) => {
    state.includeSamples = e.target.checked;
    refreshIndexCount();
    if (state.view === "top3" && document.getElementById("top3-handle").value.trim()) {
      runTop3();
    }
  });

  document.getElementById("top3-form").addEventListener("submit", (e) => {
    e.preventDefault();
    runTop3();
  });

  document.getElementById("pair-form").addEventListener("submit", (e) => {
    e.preventDefault();
    runPair();
  });

  const pickedFiles = { tweets: null, following: null };

  function setPickedFile(kind, file) {
    pickedFiles[kind] = file || null;
    const row = document.getElementById(kind === "tweets" ? "drop-tweets" : "drop-following");
    const lbl = document.getElementById(kind === "tweets" ? "tweets-file-label" : "following-file-label");
    lbl.textContent = file ? `✓ ${file.name}` : "Choose file";
    row.classList.toggle("is-loaded", Boolean(file));
  }

  function bindFileRow(kind, rowId, inputId) {
    const row = document.getElementById(rowId);
    const input = document.getElementById(inputId);

    input.addEventListener("change", (e) => setPickedFile(kind, e.target.files[0]));
    row.addEventListener("dragover", (e) => {
      e.preventDefault();
      row.classList.add("is-dragover");
    });
    row.addEventListener("dragleave", () => row.classList.remove("is-dragover"));
    row.addEventListener("drop", (e) => {
      e.preventDefault();
      row.classList.remove("is-dragover");
      const file = e.dataTransfer?.files?.[0];
      if (file) setPickedFile(kind, file);
    });
  }

  bindFileRow("tweets", "drop-tweets", "archive-tweets-file");
  bindFileRow("following", "drop-following", "archive-following-file");

  // 1-click unzipped X Archive folder auto-detector (finds tweets.js & following.js automatically!)
  document.getElementById("archive-folder-input").addEventListener("change", (e) => {
    showError(null);
    const files = Array.from(e.target.files || []);
    const tweetsFile = files.find((f) => f.name.toLowerCase() === "tweets.js" || f.name.toLowerCase() === "tweet.js");
    const followingFile = files.find((f) => f.name.toLowerCase() === "following.js");
    if (tweetsFile) setPickedFile("tweets", tweetsFile);
    if (followingFile) setPickedFile("following", followingFile);
    if (!tweetsFile) {
      showError("Couldn't find tweets.js inside that folder — select your unzipped X archive folder or its data/ subfolder.");
    }
  });

  document.getElementById("archive-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    showError(null);
    const status = document.getElementById("archive-status");
    status.hidden = true;

    const handle = document.getElementById("archive-handle").value.trim();
    const displayName = document.getElementById("archive-name").value.trim();
    const tweetsFile = pickedFiles.tweets || document.getElementById("archive-tweets-file").files[0];
    const followingFile = pickedFiles.following || document.getElementById("archive-following-file").files[0];
    if (!handle || !tweetsFile) {
      showError("Provide your X handle and select your archive folder or tweets.js file.");
      return;
    }

    const btn = document.getElementById("archive-submit");
    setLoading(btn, true);
    try {
      const tweetsJs = await tweetsFile.text();
      const followingJs = followingFile ? await followingFile.text() : undefined;
      const fp = await extractFingerprintLocally({
        handle,
        displayName,
        tweetsJs,
        followingJs,
        extractionMode: document.getElementById("richer-features").checked ? "richer" : "lexicon",
      });
      const kb = (new Blob([JSON.stringify(fp)]).size / 1024).toFixed(1);
      const res = await syncFingerprint(fp);
      if (res.edit_key) storeEditKey(res.profile.handle, res.edit_key);

      state.myHandle = res.profile.handle;
      localStorage.setItem(STORAGE_MY_HANDLE, state.myHandle);

      status.hidden = false;
      const featureNote = document.getElementById("richer-features").checked
        ? " · richer features computed locally"
        : "";
      status.textContent = `Extracted ${res.original_posts} posts locally${featureNote} · synced ${kb} KB fingerprint for @${res.profile.handle}. Opening your Top 3…`;
      await refreshIndexCount();

      const params = new URLSearchParams(window.location.search);
      const inviter = params.get("invite");
      document.getElementById("top3-handle").value = res.profile.handle;

      setTimeout(() => {
        if (inviter && inviter !== "a friend") {
          document.getElementById("pair-handle-a").value = inviter;
          document.getElementById("pair-handle-b").value = res.profile.handle;
          switchView("pair");
          runPair();
        } else {
          switchView("top3");
        }
      }, 550);
    } catch (err) {
      showError(err.message);
    } finally {
      setLoading(btn, false);
    }
  });

  document.getElementById("archive-demo-btn").addEventListener("click", async () => {
    showError(null);
    const status = document.getElementById("archive-status");
    const sampleTweets = `window.YTD.tweets.part0 = ${JSON.stringify([
      { tweet: { id_str: "1", full_text: "Honestly learning Rust to build twinder at midnight feels weirdly peaceful.", created_at: "Mon Dec 28 23:10:00 +0000 2026" } },
      { tweet: { id_str: "2", full_text: "Wondering what everyone thinks about Pennebaker's linguistic style matching — pronouns are wild.", created_at: "Tue Dec 29 00:25:00 +0000 2026" } },
      { tweet: { id_str: "3", full_text: "I love calm typography, clean systems, and warm coffee when the city is quiet.", created_at: "Tue Dec 29 22:40:00 +0000 2026" } },
      { tweet: { id_str: "4", full_text: "Thank you to everyone who gave design feedback today, really appreciate the kindness!", created_at: "Wed Dec 30 21:50:00 +0000 2026" } },
      { tweet: { id_str: "5", full_text: "Exploring circular Earth Mover's Distance for 24-hour posting clocks — math is so fun.", created_at: "Thu Dec 31 00:15:00 +0000 2026" } },
    ])}`;
    try {
      const fp = await extractFingerprintLocally({
        handle: "praise_x",
        displayName: "Praise",
        bio: "Rust, psychology, design, and midnight ideas.",
        tweetsJs: sampleTweets,
      });
      const kb = (new Blob([JSON.stringify(fp)]).size / 1024).toFixed(1);
      const res = await syncFingerprint(fp);
      if (res.edit_key) storeEditKey(res.profile.handle, res.edit_key);
      state.myHandle = res.profile.handle;
      localStorage.setItem(STORAGE_MY_HANDLE, state.myHandle);
      status.hidden = false;
      status.textContent = `Extracted locally · synced ${kb} KB fingerprint for @${res.profile.handle}. Opening Top 3…`;
      await refreshIndexCount();
      document.getElementById("top3-handle").value = res.profile.handle;
      setTimeout(() => switchView("top3"), 550);
    } catch (err) {
      showError(err.message);
    }
  });
}

async function init() {
  // Always start with Samples strictly OFF (prevents browser form-state restoration from leaving it checked)
  state.includeSamples = false;
  document.getElementById("samples-switch").checked = false;

  wireEvents();
  await refreshIndexCount();

  // Live background pool check every 30s so users see new matches automatically without refreshing!
  setInterval(() => {
    if (document.visibilityState === "visible") {
      refreshIndexCount({ checkGrowth: true });
    }
  }, 30_000);

  const params = new URLSearchParams(window.location.search);
  const modeParam = params.get("mode");
  if (modeParam && MODE_HINTS[modeParam]) {
    switchMode(modeParam);
  }

  const inviteFrom = params.get("invite");
  const inviteTarget = params.get("target");
  if (inviteFrom) {
    const banner = document.getElementById("invite-banner");
    banner.hidden = false;
    banner.textContent = `@${inviteFrom.replace(/^@+/, "")} challenged you to check your chemistry on twinder — drop your X Archive below to unlock your grade!`;
    if (inviteTarget) {
      document.getElementById("archive-handle").value = inviteTarget.replace(/^@+/, "");
    }
    switchView("archive");
    return;
  }

  const a = params.get("a");
  const b = params.get("b");
  if (a && b) {
    document.getElementById("pair-handle-a").value = a;
    document.getElementById("pair-handle-b").value = b;
    switchView("pair");
    return;
  }

  const me = params.get("me");
  if (me) {
    state.myHandle = me.replace(/^@+/, "");
    localStorage.setItem(STORAGE_MY_HANDLE, state.myHandle);
    document.getElementById("top3-handle").value = state.myHandle;
    switchView("top3");
    return;
  }

  // Always land on Join by default on reload (pre-filling Top 3 handle quietly if remembered)
  if (state.myHandle) {
    document.getElementById("top3-handle").value = state.myHandle;
  }
  switchView("archive");
}

init();
