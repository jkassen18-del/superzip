// superzip UI. Engines are still mocked; the app shell (Tauri) provides
// window controls and platform capabilities when running inside the app.
// Outside Tauri (plain browser) it runs as a static prototype.

const $ = (s, el = document) => el.querySelector(s);
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
// Widths are set through the CSSOM, not inline style attributes, so the
// app's Content-Security-Policy can stay strict (style-src 'self').
const applyWidths = (root = document) =>
  root.querySelectorAll("[data-pct]").forEach((el) => (el.style.width = `${el.dataset.pct}%`));
const fmt = (b) => {
  const u = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  while (b >= 1024 && i < u.length - 1) { b /= 1024; i++; }
  return `${b.toFixed(i ? 1 : 0)} ${u[i]}`;
};

// Tabs
document.querySelectorAll(".tab").forEach((t) =>
  t.addEventListener("click", () => {
    document.querySelectorAll(".tab").forEach((x) => x.classList.toggle("active", x === t));
    document.querySelectorAll(".view").forEach((v) => v.classList.toggle("active", v.id === `view-${t.dataset.view}`));
  })
);

// Extract
const archive = [
  { name: "textures/", size: 1.8e9, packed: 1.1e9, dir: true },
  { name: "audio/", size: 640e6, packed: 590e6, dir: true },
  { name: "models/hero.fbx", size: 212e6, packed: 61e6 },
  { name: "models/env_city.fbx", size: 488e6, packed: 140e6 },
  { name: "README.md", size: 4200, packed: 1600 },
  { name: "LICENSE", size: 1100, packed: 600 },
];
$("#extractList").insertAdjacentHTML("beforeend", archive.map((f) => `
  <div class="row">
    <span><input type="checkbox" checked aria-label="Select ${esc(f.name)}"></span>
    <span>${f.dir ? '<span class="dir">▸</span>' : ""}${esc(f.name)}</span>
    <span class="num">${fmt(f.size)}</span>
    <span class="num">${fmt(f.packed)}</span>
    <span class="num">${Math.round((f.packed / f.size) * 100)}%</span>
  </div>`).join(""));

const compactToggle = $("#compactOnExtract");
const syncCompact = () => {
  document.querySelectorAll("#view-extract .actionbar select").forEach((s) => (s.disabled = !compactToggle.checked));
};
compactToggle.addEventListener("change", syncCompact);
syncCompact();

// Compact
const compactItems = [
  { path: "C:\\Games\\Starfall", size: 38.4e9, disk: 23.1e9, state: "compacted" },
  { path: "C:\\Program Files\\Blender Foundation", size: 1.6e9, disk: 0.9e9, state: "compacted" },
  { path: "D:\\Projects\\project-assets", size: 1.2e9, disk: 1.2e9, state: "pending" },
  { path: "D:\\Videos\\raw", size: 52e9, disk: 52e9, state: "skipped" },
];
$("#compactList").insertAdjacentHTML("beforeend", compactItems.map((c) => `
  <div class="row c5">
    <span><input type="checkbox" ${c.state === "pending" ? "checked" : ""} aria-label="Select ${esc(c.path)}"></span>
    <span title="${esc(c.path)}">${esc(c.path)}</span>
    <span class="num">${fmt(c.size)}</span>
    <span class="num">${fmt(c.disk)}</span>
    <span class="state ${c.state === "compacted" ? "on" : c.state === "skipped" ? "skip" : ""}">${c.state}</span>
  </div>`).join(""));

// Compress
const compressItems = [{ name: "D:\\Projects\\site\\", size: 340e6 }, { name: "D:\\Docs\\contract.pdf", size: 2.1e6 }];
const renderCompress = () => {
  const list = $("#compressList");
  list.querySelectorAll(".row:not(.head)").forEach((r) => r.remove());
  list.insertAdjacentHTML("beforeend", compressItems.map((c, i) => `
    <div class="row c3">
      <span title="${esc(c.name)}">${esc(c.name)}</span>
      <span class="num">${fmt(c.size)}</span>
      <button class="x" data-i="${i}" aria-label="Remove ${esc(c.name)}">×</button>
    </div>`).join(""));
};
$("#compressList").addEventListener("click", (e) => {
  const b = e.target.closest(".x");
  if (b) { compressItems.splice(+b.dataset.i, 1); renderCompress(); }
});
renderCompress();
$("#level").addEventListener("input", (e) => ($("#levelOut").value = e.target.value));

// Copy queue (simulated progress)
const jobs = [
  { kind: "MOVE", title: "C:\\Users\\me\\Downloads\\iso → E:\\Archive\\iso", total: 18.2e9, done: 7.4e9, speed: 412e6, state: "running", files: "3 / 7" },
  { kind: "COPY", title: "D:\\Photos\\2026 → \\\\nas\\photos\\2026", total: 6.1e9, done: 2.0e9, speed: 0, state: "paused", files: "812 / 2,404" },
  { kind: "COPY", title: "D:\\Projects\\site → E:\\Backup\\site", total: 340e6, done: 340e6, speed: 0, state: "done", files: "1,120 / 1,120", verified: true },
];
const renderJobs = () => {
  $("#jobs").innerHTML = jobs.map((j, i) => {
    const pct = Math.min(100, (j.done / j.total) * 100);
    const eta = j.state === "running" && j.speed ? `${Math.ceil((j.total - j.done) / j.speed)} s left` : j.state;
    const btn = j.state === "done" ? "" : `<button class="btn sm ghost" data-act="toggle" data-i="${i}">${j.state === "paused" ? "Resume" : "Pause"}</button>
      <button class="btn sm ghost" data-act="cancel" data-i="${i}">Cancel</button>`;
    return `<div class="job ${j.state}">
      <div class="top"><span class="kind">${j.kind}</span><span class="title" title="${esc(j.title)}">${esc(j.title)}</span>${btn}</div>
      <div class="bar"><div class="fill" data-pct="${pct.toFixed(1)}"></div></div>
      <div class="sub"><span>${fmt(j.done)} / ${fmt(j.total)} · ${j.files} files${j.verified ? " · verified" : ""}</span>
        <span>${j.state === "running" ? fmt(j.speed) + "/s · " : ""}${eta}</span></div>
    </div>`;
  }).join("");
  $("#copyBadge").textContent = jobs.filter((j) => j.state !== "done").length || "";
  applyWidths($("#jobs"));
};
$("#jobs").addEventListener("click", (e) => {
  const b = e.target.closest("button");
  if (!b) return;
  const j = jobs[+b.dataset.i];
  if (b.dataset.act === "toggle") j.state = j.state === "paused" ? "running" : "paused", j.speed = j.state === "running" ? 380e6 : 0;
  if (b.dataset.act === "cancel") jobs.splice(+b.dataset.i, 1);
  renderJobs();
});
setInterval(() => {
  let changed = false;
  for (const j of jobs) {
    if (j.state !== "running") continue;
    j.done = Math.min(j.total, j.done + j.speed / 4);
    if (j.done >= j.total) { j.state = "done"; j.speed = 0; j.files = "7 / 7"; j.verified = true; }
    changed = true;
  }
  if (changed) renderJobs();
}, 250);
renderJobs();

// Extract button: demo hand-off to the copy queue
$("#extractBtn").addEventListener("click", () => {
  const when = $("#compactWhen").value;
  jobs.unshift({ kind: "EXTRACT", title: `project-assets.7z → D:\\Projects\\project-assets${compactToggle.checked ? ` (compact ${when})` : ""}`,
    total: 3.1e9, done: 0, speed: 520e6, state: "running", files: "0 / 4,812" });
  renderJobs();
  $('.tab[data-view="copy"]').click();
  $("#status").textContent = "Extracting project-assets.7z…";
});

applyWidths();

// App shell integration (Tauri v2, withGlobalTauri).
const tauri = window.__TAURI__;
if (tauri) {
  const win = tauri.window.getCurrentWindow();
  $("#winMin").addEventListener("click", () => win.minimize());
  $("#winClose").addEventListener("click", () => win.close());

  tauri.core.invoke("app_info").then((info) => {
    const caps = info.capabilities;
    if (caps.platform === "android") {
      // Phone: full-screen layout, no desktop window buttons.
      document.body.classList.add("mobile");
      document.querySelector(".winctl").hidden = true;
    }
    if (!caps.compact) {
      // Android and non-Windows: no in-place compaction.
      $('.tab[data-view="compact"]').hidden = true;
      $("#compactOnExtract").checked = false;
      $("#compactOnExtract").closest("label").hidden = true;
      document.querySelectorAll("#view-extract .actionbar select").forEach((el) => (el.hidden = true));
      document.querySelectorAll("#view-copy .toolbar .check")[1]?.setAttribute("hidden", "");
      syncCompact();
    }
    $("#status").textContent = `Ready · ${info.name} ${info.version} · ${caps.platform}`;
  }).catch((e) => ($("#status").textContent = `Backend error: ${e}`));
} else {
  // Plain browser preview: window buttons do nothing.
  document.querySelector(".winctl").hidden = true;
}
