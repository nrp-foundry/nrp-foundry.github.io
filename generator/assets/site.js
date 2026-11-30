// NRP Foundry: theme toggle, copy buttons and the "On this page" highlight.
// Every page works without this file; it only adds conveniences.
(() => {
  const root = document.documentElement;

  const toggle = document.querySelector(".theme-toggle");
  if (toggle) {
    const current = () =>
      root.dataset.theme ||
      (matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark");
    const label = () =>
      toggle.setAttribute("aria-label", current() === "dark" ? "Switch to light theme" : "Switch to dark theme");
    label();
    toggle.addEventListener("click", () => {
      const next = current() === "dark" ? "light" : "dark";
      root.dataset.theme = next;
      try { localStorage.setItem("nrp-theme", next); } catch (_) {}
      label();
    });
  }

  const copy = async (btn, text) => {
    try {
      await navigator.clipboard.writeText(text);
      btn.textContent = "Copied";
      btn.classList.add("done");
      setTimeout(() => { btn.textContent = "Copy"; btn.classList.remove("done"); }, 1600);
    } catch (_) {
      btn.textContent = "Press Ctrl+C";
    }
  };

  document.querySelectorAll("pre").forEach((pre) => {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "copy-btn";
    btn.textContent = "Copy";
    btn.addEventListener("click", () => copy(btn, pre.querySelector("code").innerText));
    pre.appendChild(btn);
  });

  document.querySelectorAll(".copyline").forEach((line) => {
    const btn = line.querySelector(".copy-btn");
    btn.hidden = false;
    btn.addEventListener("click", () => copy(btn, line.querySelector("code").innerText));
  });

  const links = [...document.querySelectorAll(".toc a")];
  if (links.length && "IntersectionObserver" in window) {
    const byId = new Map(links.map((a) => [a.hash.slice(1), a]));
    const visible = new Set();
    const io = new IntersectionObserver((entries) => {
      entries.forEach((e) => (e.isIntersecting ? visible.add(e.target.id) : visible.delete(e.target.id)));
      const first = [...byId.keys()].find((id) => visible.has(id));
      if (first) links.forEach((a) => a.classList.toggle("active", a === byId.get(first)));
    }, { rootMargin: "-80px 0px -60% 0px" });
    byId.forEach((_, id) => { const s = document.getElementById(id); if (s) io.observe(s); });
  }
})();

// On narrow screens the crate list starts folded away behind its summary.
if (matchMedia("(max-width: 860px)").matches) {
  document.querySelectorAll(".crate-nav details").forEach((d) => d.removeAttribute("open"));
}
