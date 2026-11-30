//! Builds the NRP Foundry site into `../docs`, which GitHub Pages serves.
//!
//! `cargo run` from `generator/` rewrites `docs/` completely. Every link is relative, so the
//! site works at an organisation's root (`https://nrp-foundry.github.io/`) or under a
//! repository's path.

mod content;
mod render;

use content::{CRATES, Category, Crate, Lang, Snippet, Table};
use render::{esc, md, rust, shell, slug, toml};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

const ORG: &str = "https://github.com/nrp-foundry";
const SITE_NAME: &str = "NRP Foundry";
const FONTS: &str = "https://fonts.googleapis.com/css2?family=Alfa+Slab+One&family=Fira+Mono:wght@400;500&family=Fira+Sans:wght@400;500;600;700&family=Source+Serif+4:opsz,wght@8..60,400;8..60,600&display=swap";

fn main() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = here.parent().unwrap().join("docs");
    if out.exists() {
        fs::remove_dir_all(&out).expect("clear docs/");
    }
    fs::create_dir_all(out.join("assets")).unwrap();

    for asset in ["style.css", "site.js"] {
        fs::copy(here.join("assets").join(asset), out.join("assets").join(asset)).unwrap();
    }
    write(&out.join("assets/favicon.svg"), &mark("fav", true));
    write(&out.join(".nojekyll"), "");
    write(&out.join("index.html"), &index_page());
    write(&out.join("404.html"), &not_found_page());
    for c in CRATES {
        write(&out.join("crates").join(c.slug).join("index.html"), &crate_page(c));
    }
    println!("Built {} pages into {}", CRATES.len() + 2, out.display());

    if std::env::args().nth(1).as_deref() == Some("serve") {
        serve(&out);
    }
}

/// `cargo run -- serve`: a minimal static server for previewing `docs/` on localhost:4000.
fn serve(dir: &Path) {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:4000").expect("bind 127.0.0.1:4000");
    println!("Serving http://localhost:4000/");
    for stream in listener.incoming().flatten() {
        let mut stream = stream;
        let mut line = String::new();
        if BufReader::new(&stream).read_line(&mut line).is_err() {
            continue;
        }
        let path = line.split_whitespace().nth(1).unwrap_or("/").split(['?', '#']).next().unwrap_or("/");
        let rel = path.trim_start_matches('/').replace("%20", " ");
        let mut file = dir.join(&rel);
        if rel.split('/').any(|p| p == "..") {
            file = dir.join("404.html");
        } else if file.is_dir() {
            file = file.join("index.html");
        }
        let (status, file) = if file.is_file() { ("200 OK", file) } else { ("404 Not Found", dir.join("404.html")) };
        let body = fs::read(&file).unwrap_or_default();
        let kind = match file.extension().and_then(|e| e.to_str()) {
            Some("html") => "text/html; charset=utf-8",
            Some("css") => "text/css",
            Some("js") => "text/javascript",
            Some("svg") => "image/svg+xml",
            _ => "application/octet-stream",
        };
        let head = format!("HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len());
        let _ = stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(&body));
    }
}

fn write(path: &PathBuf, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

// ---------------------------------------------------------------- shared chrome

fn head(title: &str, description: &str, root: &str) -> String {
    format!(
        r##"<!doctype html>
<html lang="en-GB">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{description}">
<meta name="theme-color" content="#0e0c0b">
<meta property="og:type" content="website">
<meta property="og:site_name" content="{SITE_NAME}">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{description}">
<link rel="icon" href="{root}assets/favicon.svg" type="image/svg+xml">
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
<link rel="stylesheet" href="{FONTS}">
<link rel="stylesheet" href="{root}assets/style.css">
<script>try{{var t=localStorage.getItem("nrp-theme");if(t)document.documentElement.dataset.theme=t}}catch(e){{}}</script>
<script src="{root}assets/site.js" defer></script>
</head>
<body>
<a class="skip-link" href="#main">Skip to main content</a>
"##,
        title = esc(title),
        description = esc(description),
    )
}

fn header(root: &str, current: &str) -> String {
    let nav = |href: &str, label: &str, key: &str| {
        let cur = if key == current { r#" aria-current="page""# } else { "" };
        format!(r#"<a href="{root}{href}"{cur}><span class="nav-text">{label}</span></a>"#)
    };
    format!(
        r#"<header class="site-header">
  <div class="wrap">
    <a class="brand" href="{root}" aria-label="{SITE_NAME} home">{mark}<span class="brand-name">NRP <span>Foundry</span></span></a>
    <nav class="site-nav" aria-label="Main">
      {crates}
      {why}
      {method}
      <a href="{ORG}" aria-label="NRP Foundry on GitHub">{github}</a>
      <button class="icon-btn theme-toggle" type="button" aria-label="Switch theme">{moon}{sun}</button>
    </nav>
  </div>
</header>
"#,
        mark = mark("hd", false),
        crates = nav("#crates", "Crates", "crates"),
        why = nav("#why", "Why", "why"),
        method = nav("#method", "How it's checked", "method"),
        github = icon("github"),
        moon = icon("moon"),
        sun = icon("sun"),
    )
}

fn footer(root: &str) -> String {
    let mut cols = String::new();
    for cat in Category::ALL {
        write!(cols, r#"<div><h2>{}</h2><ul>"#, cat.title()).unwrap();
        for c in CRATES.iter().filter(|c| c.category == cat) {
            write!(cols, r#"<li><a href="{root}crates/{s}/">{s}</a></li>"#, s = c.slug).unwrap();
        }
        cols.push_str("</ul></div>");
    }
    format!(
        r#"<footer class="site-footer">
  <div class="wrap">
    <div class="about">
      <a class="brand" href="{root}">{mark}<span class="brand-name">NRP <span>Foundry</span></span></a>
      <p>Native Rust ports of the C libraries software is built on: the same output as the originals, in safe Rust. Each crate keeps its original's licence and copyright notices.</p>
      <p style="margin-top:12px"><a href="{ORG}">github.com/nrp-foundry</a></p>
    </div>
    {cols}
  </div>
</footer>
</body>
</html>
"#,
        mark = mark("ft", false),
    )
}

/// The foundry mark: a crucible of molten metal inside a cog's ring of teeth.
fn mark(id: &str, standalone: bool) -> String {
    let ns = if standalone { r#" xmlns="http://www.w3.org/2000/svg""# } else { "" };
    format!(
        r##"<svg{ns} viewBox="0 0 48 48" aria-hidden="true"><defs><linearGradient id="{id}-m" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#ffe08a"/><stop offset=".45" stop-color="#ffc832"/><stop offset="1" stop-color="#ff7a1a"/></linearGradient><linearGradient id="{id}-r" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffc832"/><stop offset="1" stop-color="#d9381e"/></linearGradient></defs><circle cx="24" cy="24" r="20.5" fill="none" stroke="url(#{id}-r)" stroke-width="4.2" stroke-dasharray="3.9 2.85"/><circle cx="24" cy="24" r="16.6" fill="#15120f"/><path d="M13.5 15.5h21l-2.6 15.2c-.3 1.9-1.9 3.3-3.8 3.3h-8.2c-1.9 0-3.5-1.4-3.8-3.3z" fill="#2c241e" stroke="#5c4a3d" stroke-width="1.2"/><rect x="12.4" y="13.4" width="23.2" height="4.6" rx="2.3" fill="url(#{id}-m)"/><path d="M20 22.5h8M21 26.5h6" stroke="#5c4a3d" stroke-width="1.4" stroke-linecap="round"/></svg>"##
    )
}

fn icon(name: &str) -> &'static str {
    match name {
        "github" => r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="currentColor" aria-hidden="true"><path d="M12 .5a11.5 11.5 0 0 0-3.64 22.41c.58.1.79-.25.79-.56v-2c-3.2.7-3.88-1.54-3.88-1.54-.53-1.33-1.28-1.69-1.28-1.69-1.05-.71.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.77 2.7 1.26 3.36.96.1-.75.4-1.26.73-1.55-2.56-.29-5.25-1.28-5.25-5.69 0-1.26.45-2.29 1.19-3.09-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.17 1.18a11 11 0 0 1 5.77 0c2.2-1.49 3.17-1.18 3.17-1.18.63 1.59.23 2.76.11 3.05.74.8 1.19 1.83 1.19 3.09 0 4.42-2.7 5.39-5.27 5.68.41.36.78 1.06.78 2.14v3.17c0 .31.21.67.8.56A11.5 11.5 0 0 0 12 .5Z"/></svg>"#,
        "moon" => r#"<svg class="moon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M20.5 14.5A8.5 8.5 0 0 1 9.5 3.5a8.5 8.5 0 1 0 11 11Z"/></svg>"#,
        "sun" => r#"<svg class="sun" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><circle cx="12" cy="12" r="4.2"/><path d="M12 2v2.5M12 19.5V22M2 12h2.5M19.5 12H22M4.9 4.9l1.8 1.8M17.3 17.3l1.8 1.8M4.9 19.1l1.8-1.8M17.3 6.7l1.8-1.8"/></svg>"#,
        "box" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" aria-hidden="true"><path d="M12 2.8 20.5 7.4v9.2L12 21.2 3.5 16.6V7.4Z"/><path d="M3.5 7.4 12 12l8.5-4.6M12 12v9.2"/></svg>"#,
        "book" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" aria-hidden="true"><path d="M4 4.5A1.5 1.5 0 0 1 5.5 3H20v15H5.5A1.5 1.5 0 0 0 4 19.5Z"/><path d="M4 19.5A1.5 1.5 0 0 0 5.5 21H20v-3"/></svg>"#,
        "file" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" aria-hidden="true"><path d="M6 2.8h8.5L19 7.3v13.9H6Z"/><path d="M14 2.8v5h5M9 12.5h7M9 16h7"/></svg>"#,
        "origin" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 7 4 12l5 5M15 7l5 5-5 5"/></svg>"#,
        "arrow" => r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12h14M13 6l6 6-6 6"/></svg>"#,
        "equal" => r#"<svg class="icon" viewBox="0 0 40 40" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><rect x="4" y="6" width="13" height="28" rx="2"/><rect x="23" y="6" width="13" height="28" rx="2"/><path d="M8 13h5M8 18h5M8 23h5M27 13h5M27 18h5M27 23h5"/></svg>"#,
        "shield" => r#"<svg class="icon" viewBox="0 0 40 40" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linejoin="round" stroke-linecap="round" aria-hidden="true"><path d="M20 4 33 9v10c0 8.5-5.6 14.4-13 17-7.4-2.6-13-8.5-13-17V9Z"/><path d="m14 20 4.5 4.5L27 16"/></svg>"#,
        "gauge" => r#"<svg class="icon" viewBox="0 0 40 40" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M6 28a14 14 0 1 1 28 0"/><path d="m20 28 7-9"/><circle cx="20" cy="28" r="2.2" fill="currentColor"/></svg>"#,
        _ => "",
    }
}

// ---------------------------------------------------------------- landing page

fn index_page() -> String {
    let root = "";
    let mut s = head(
        "NRP Foundry: native Rust ports of C libraries",
        "Native Rust ports of libdeflate, miniz, zstd, zfp, stb_image, tinyexr, OpenEXR, libogg, stb_vorbis, libtheora and more: bit-identical to the originals, in safe Rust.",
        root,
    );
    s.push_str(&header(root, ""));
    s.push_str(r#"<main id="main">"#);

    // Hero.
    write!(
        s,
        r##"<section class="hero">
  <div class="wrap">
    <div>
      <span class="stamp">Native Rust ports · <code>_nrp</code></span>
      <h1>C libraries,<br><span class="hot">recast in Rust.</span></h1>
      <p class="lede">NRP Foundry makes native Rust ports of the C libraries that games, tools and pipelines are built on. Each one produces the same bytes as its original, with no <code>unsafe</code>, no C compiler and no build script.</p>
      <div class="hero-actions">
        <a class="btn btn-primary" href="#crates">Browse the crates {arrow}</a>
        <a class="btn btn-ghost" href="{ORG}">{github} GitHub</a>
      </div>
    </div>
    {ladle}
  </div>
  <ul class="stats">
    <li><b>{n}</b><span>crates on crates.io</span></li>
    <li><b>0</b><span>lines of <code>unsafe</code></span></li>
    <li><b>0</b><span>C compilers needed</span></li>
    <li><b>{n}/{n}</b><span>build for <code>#![no_std]</code></span></li>
  </ul>
</section>
"##,
        arrow = icon("arrow"),
        github = icon("github"),
        ladle = ladle_svg(),
        n = CRATES.len(),
    )
    .unwrap();

    // Why.
    s.push_str(r#"<section class="section" id="why"><div class="wrap">
  <div class="section-head"><span class="stamp">Why recast</span><h2>The output you trust, without the C</h2>
  <p>Moving a project to Rust should not change a single pixel, sample or byte it produces. These ports are checked against their originals until it does not.</p></div>
  <div class="pillars">"#);
    for (ic, title, text) in [
        ("equal", "Bit-identical", "Each port follows its original function by function, keeping its arithmetic in the same order, so files, frames and samples come out the same as the C makes them, and damaged input fails with the same reason."),
        ("shield", "Safe, with nothing to install", "Every crate is <code>#![forbid(unsafe_code)]</code> Rust: no C toolchain, no build script, no system libraries. Most have no dependencies at all, and all of them build for <code>#![no_std]</code>, embedded and WebAssembly."),
        ("gauge", "Fast, often faster", "Safe Rust does not have to be slow. rustb-vorbis decodes in 9 to 18% less time than stb_vorbis's best C build, opal_nrp beats opal by a quarter, and theora_nrp beats libtheora's plain C by 30%."),
    ] {
        write!(s, r#"<article class="pillar">{}<h3>{title}</h3><p>{text}</p></article>"#, icon(ic)).unwrap();
    }
    s.push_str("</div></div></section>");

    // Directory, grouped like Square's.
    s.push_str(r#"<section class="section section-alt" id="crates"><div class="wrap">
  <div class="section-head"><span class="stamp">The crates</span><h2>Thirteen castings</h2>
  <p>Each crate is a port of one library, named for it with an <code>_nrp</code> suffix: native Rust port.</p></div>
  <ul class="jump">"#);
    for cat in Category::ALL {
        write!(s, r##"<li><a href="#{}">{}</a></li>"##, cat.id(), cat.title()).unwrap();
    }
    s.push_str("</ul>");
    for cat in Category::ALL {
        write!(
            s,
            r#"<div class="category" id="{}"><div class="category-head"><h3>{}</h3><p>{}</p></div><div class="cards">"#,
            cat.id(),
            cat.title(),
            cat.blurb()
        )
        .unwrap();
        for c in CRATES.iter().filter(|c| c.category == cat) {
            s.push_str(&card(c, root));
        }
        s.push_str("</div></div>");
    }
    s.push_str("</div></section>");

    // How the crates fit together.
    s.push_str(r#"<section class="section" id="graph"><div class="wrap">
  <div class="section-head"><span class="stamp">One foundry</span><h2>How they fit together</h2>
  <p>The ports build on each other the way their originals do: tinyexr's ZIP is miniz's, OpenEXR's DWA is libdeflate's, and rustbcx reads every image the others can.</p></div>
  <div class="graph-frame">"#);
    s.push_str(&graph_svg(root));
    s.push_str(r#"</div><div class="graph-legend"><span>needs</span><span class="opt">optional feature</span></div></div></section>"#);

    // Method.
    s.push_str(r#"<section class="section section-alt" id="method"><div class="wrap">
  <div class="section-head"><span class="stamp">How it's checked</span><h2>Proven against the originals</h2>
  <p>"Bit-identical" is a claim each repository lets you check for yourself. Every one ships the harness that compares it with its original.</p></div>
  <ol class="steps">
    <li><h3>Ported, not reinvented</h3><p>The original is followed function by function. Floating-point operations keep their order, so the same input gives the same bits.</p></li>
    <li><h3>Differential testing</h3><p><code>compare/compare.sh</code> builds the original C beside the port. Both generate the same data from each seed and print a running hash of everything they produce, and the hashes must agree.</p></li>
    <li><h3>Damage on purpose</h3><p>Flipped bits, cut files, dropped blocks and hostile headers: the port must refuse them for the same reason, or decode them to the same result, without reading out of bounds.</p></li>
    <li><h3>Fuzzed, pinned and built everywhere</h3><p><code>cargo fuzz</code> targets, golden outputs in <code>cargo test</code>, and CI that builds for <code>thumbv7em-none-eabihf</code> and <code>wasm32-unknown-unknown</code> on every push.</p></li>
  </ol>
</div></section>"#);

    s.push_str("</main>");
    s.push_str(&footer(root));
    s
}

fn card(c: &Crate, root: &str) -> String {
    let short = c.version.trim_end_matches(".0");
    format!(
        r#"<article class="{class}">
  <div class="card-top"><h4><a href="{root}crates/{slug}/">{slug}</a></h4><span class="version">v{short}</span></div>
  <p class="port">Port of <b>{up}</b> {upv}</p>
  <p class="desc">{desc}</p>
  <ul class="chips"><li class="chip">{lic}</li><li class="chip chip-hot">no_std</li></ul>
  <div class="card-links"><a href="https://docs.rs/{slug}">Docs</a><a href="https://crates.io/crates/{slug}">crates.io</a><a href="{ORG}/{slug}">GitHub</a></div>
</article>"#,
        slug = c.slug,
        up = esc(c.upstream.name),
        upv = esc(c.upstream.version),
        desc = md(c.card),
        lic = esc(c.licence),
        class = if c.slug == "rustbcx" { "card card-wide" } else { "card" },
    )
}

fn ladle_svg() -> String {
    r##"<svg class="ladle" viewBox="0 0 440 400" role="img" aria-label="A crucible pouring molten metal into an ingot mould">
  <defs>
    <linearGradient id="hero-molten" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff3c4"/><stop offset=".35" stop-color="#ffc832"/><stop offset=".75" stop-color="#ff7a1a"/><stop offset="1" stop-color="#d9381e"/></linearGradient>
    <linearGradient id="hero-ingot" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#d9381e"/><stop offset=".5" stop-color="#ffc832"/><stop offset="1" stop-color="#ff7a1a"/></linearGradient>
    <radialGradient id="hero-glow"><stop offset="0" stop-color="#ff9a3c" stop-opacity=".75"/><stop offset="1" stop-color="#ff7a1a" stop-opacity="0"/></radialGradient>
  </defs>
  <circle cx="232" cy="196" r="160" fill="none" stroke="#ff7a1a" stroke-opacity=".12" stroke-width="22" stroke-dasharray="15 13"/>
  <ellipse class="glow-pulse" cx="272" cy="318" rx="170" ry="44" fill="url(#hero-glow)"/>
  <g transform="rotate(28 150 110)">
    <path d="M70 60h160l-16 110c-2 12-11 20-23 20h-82c-12 0-21-8-23-20Z" fill="#2c241e" stroke="#5c4a3d" stroke-width="3"/>
    <path d="M82 92h136M88 130h124" stroke="#3d322a" stroke-width="3" stroke-linecap="round"/>
    <rect x="58" y="48" width="184" height="18" rx="7" fill="#3a3029" stroke="#5c4a3d" stroke-width="2"/>
    <ellipse cx="150" cy="57" rx="84" ry="6" fill="url(#hero-ingot)"/>
    <path d="M240 50l26-4-8 16z" fill="#3a3029" stroke="#5c4a3d" stroke-width="2" stroke-linejoin="round"/>
    <rect x="34" y="96" width="30" height="12" rx="5" fill="#3a3029"/>
  </g>
  <path class="pour-stream" d="M266 106c5 50 9 110 4 190h10c3-80-1-140-4-190z" fill="url(#hero-molten)"/>
  <path d="M150 292h250l-22 62H172z" fill="#231e1a" stroke="#5c4a3d" stroke-width="3" stroke-linejoin="round"/>
  <path d="M160 294h230l-5 15H165z" fill="url(#hero-ingot)"/>
  <text x="275" y="342" text-anchor="middle" font-family="Alfa Slab One, Georgia, serif" font-size="24" fill="#5c4a3d" letter-spacing="3">NRP</text>
  <g fill="#ffc832"><circle cx="250" cy="280" r="2.6"/><circle cx="296" cy="272" r="2"/><circle cx="238" cy="266" r="1.6"/><circle cx="310" cy="284" r="1.8"/><circle cx="286" cy="258" r="1.4"/><circle cx="226" cy="284" r="1.4"/></g>
</svg>"##
        .to_string()
}

/// Draws the crates as four tiers, left to right, with each dependency as a curve.
fn graph_svg(root: &str) -> String {
    let tiers: [(&str, &[&str]); 4] = [
        ("FOUNDATIONS", &["libdeflate_nrp", "miniz_nrp", "zfp_nrp", "zstd_nrp", "ogg_nrp"]),
        ("FORMATS", &["openexr_nrp", "stb_image_nrp", "stb_image_write_nrp", "opal_nrp", "theora_nrp", "rustb-vorbis"]),
        ("FILES", &["tinyexr_nrp"]),
        ("TEXTURES", &["rustbcx"]),
    ];
    let (w, h, node_w, node_h, top) = (1000.0, 500.0, 196.0, 52.0, 48.0);
    let col_x = |i: usize| 10.0 + i as f64 * ((w - 20.0 - node_w) / 3.0);
    let mut pos = std::collections::HashMap::new();
    for (i, (_, names)) in tiers.iter().enumerate() {
        let gap = (h - top - 10.0) / names.len() as f64;
        for (j, name) in names.iter().enumerate() {
            let y = top + gap * j as f64 + (gap - node_h) / 2.0;
            pos.insert(*name, (col_x(i), y));
        }
    }
    let mut s = format!(r#"<svg class="graph" viewBox="0 0 {w} {h}" role="img" aria-labelledby="graph-title"><title id="graph-title">Which NRP Foundry crates depend on which</title>"#);
    for (i, (label, _)) in tiers.iter().enumerate() {
        write!(s, r#"<text class="tier" x="{}" y="22">{label}</text>"#, col_x(i) + 2.0).unwrap();
    }
    for c in CRATES {
        let (tx, ty) = pos[c.slug];
        for (dep, optional, _) in c.deps {
            let (fx, fy) = pos[dep];
            let (x1, y1, x2, y2) = (fx + node_w, fy + node_h / 2.0, tx, ty + node_h / 2.0);
            let mid = (x1 + x2) / 2.0;
            let class = if *optional { "edge opt" } else { "edge" };
            write!(s, r#"<path class="{class}" d="M{x1} {y1}C{mid} {y1} {mid} {y2} {x2} {y2}"/>"#).unwrap();
        }
    }
    for c in CRATES {
        let (x, y) = pos[c.slug];
        write!(
            s,
            r#"<a class="node" href="{root}crates/{slug}/"><rect x="{x}" y="{y}" width="{node_w}" height="{node_h}" rx="8"/><text x="{tx}" y="{t1}">{slug}</text><text class="sub" x="{tx}" y="{t2}">{up}</text></a>"#,
            slug = c.slug,
            tx = x + 14.0,
            t1 = y + 22.0,
            t2 = y + 39.0,
            up = esc(&format!("{} {}", c.upstream.name, c.upstream.version.split(' ').next().filter(|v| v.starts_with(|d: char| d.is_ascii_digit())).unwrap_or(""))),
        )
        .unwrap();
    }
    s.push_str("</svg>");
    s
}

// ---------------------------------------------------------------- crate pages

fn crate_page(c: &Crate) -> String {
    let root = "../../";
    let up = &c.upstream;
    let mut s = head(
        &format!("{} — {SITE_NAME}", c.slug),
        &format!("{} A native Rust port of {} {}.", strip_md(c.tagline), up.name, up.version),
        root,
    );
    s.push_str(&header(root, ""));

    let short = c.version.trim_end_matches(".0");
    write!(
        s,
        r#"<main id="main">
<div class="crate-hero"><div class="wrap">
  <nav class="breadcrumb" aria-label="Breadcrumb"><a href="{root}">NRP Foundry</a> / <a href="{root}#{cat_id}">{cat}</a> / {slug}</nav>
  <div class="crate-title"><h1>{slug}</h1><span class="version">v{version}</span></div>
  <p class="crate-tagline">{tagline}</p>
  <ul class="chips"><li class="chip chip-hot">port of {upname} {upver}</li><li class="chip">{lic}</li><li class="chip">no_std</li><li class="chip">forbid(unsafe_code)</li></ul>
</div></div>
<div class="wrap crate-layout">
"#,
        cat_id = c.category.id(),
        cat = c.category.title(),
        slug = c.slug,
        version = c.version,
        tagline = md(c.tagline),
        upname = esc(up.name),
        upver = esc(up.version),
        lic = esc(c.licence),
    )
    .unwrap();

    // Left: every crate, like rustdoc's sidebar.
    s.push_str(r#"<nav class="crate-nav" aria-label="Crates"><details open><summary>All crates</summary>"#);
    for cat in Category::ALL {
        write!(s, "<h2>{}</h2><ul>", cat.title()).unwrap();
        for o in CRATES.iter().filter(|o| o.category == cat) {
            let cur = if o.slug == c.slug { r#" aria-current="page""# } else { "" };
            write!(s, r#"<li><a href="{root}crates/{s}/"{cur}>{s}</a></li>"#, s = o.slug).unwrap();
        }
        s.push_str("</ul>");
    }
    s.push_str("</details></nav>");

    // Middle: the article.
    let mut toc: Vec<(String, String)> = Vec::new();
    let mut doc = String::new();
    let mut section = |doc: &mut String, title: &str, body: &str| {
        let id = slug(title);
        write!(doc, r##"<section id="{id}" aria-labelledby="{id}-h"><h2 id="{id}-h"><a class="anchor" href="#{id}" aria-label="Link to this section">§</a>{t}</h2>{body}</section>"##, t = md(title)).unwrap();
        toc.push((id, strip_md(title)));
    };

    // Overview, with the side-by-side of original and port.
    let mut body = String::new();
    for p in c.overview {
        write!(body, "<p>{}</p>", md(p)).unwrap();
    }
    let toolchain = if up.language.contains("ISPC") {
        "A C++ compiler and Intel's ISPC"
    } else if up.language.starts_with("C++") {
        "A C++ compiler"
    } else {
        "A C compiler"
    };
    write!(
        body,
        r#"<div class="versus" role="group" aria-label="The original and the port">
  <div class="them"><h3>The original</h3><p class="what">{upname} <span style="color:var(--text-muted)">{upver}</span></p><dl><dt>By</dt><dd>{by}</dd><dt>Language</dt><dd>{lang}</dd><dt>To build it</dt><dd>{toolchain}</dd><dt>Memory safety</dt><dd>Up to the code</dd></dl></div>
  <div class="us"><h3>The port</h3><p class="what">{slug} <span style="color:var(--text-muted)">{version}</span></p><dl><dt>By</dt><dd>NRP Foundry</dd><dt>Language</dt><dd>Rust, <code>#![no_std]</code> + <code>alloc</code></dd><dt>To build it</dt><dd><code>cargo</code>, with no build script</dd><dt>Memory safety</dt><dd><code>#![forbid(unsafe_code)]</code></dd></dl></div>
</div>"#,
        upname = esc(up.name),
        upver = esc(up.version),
        by = esc(up.by),
        lang = esc(up.language),
        slug = c.slug,
        version = c.version,
    )
    .unwrap();
    section(&mut doc, "Overview", &body);

    let mut body = String::from(r#"<ul class="highlights">"#);
    for (t, text) in c.highlights {
        write!(body, "<li><strong>{}</strong>{}</li>", md(t), md(text)).unwrap();
    }
    body.push_str("</ul>");
    section(&mut doc, "Highlights", &body);

    // Installation.
    let mut body = format!(
        r#"<p>Add it with Cargo:</p>{}<p>or to <code>Cargo.toml</code>:</p>{}"#,
        code_block("Shell", &shell(&format!("cargo add {}", c.slug))),
        code_block("TOML", &toml(&format!("[dependencies]\n{} = \"{short}\"", c.slug))),
    );
    body.push_str(r#"<p>To build for <code>#![no_std]</code> with <code>alloc</code>, turn the default features off: <code>default-features = false</code>.</p>"#);
    if !c.features.is_empty() {
        body.push_str(r#"<h3>Cargo features</h3><div class="table-wrap"><table><thead><tr><th scope="col">Feature</th><th scope="col">Default</th><th scope="col">What it adds</th></tr></thead><tbody>"#);
        for (name, default, what) in c.features {
            write!(body, r#"<tr><th scope="row"><code>{}</code></th><td>{}</td><td>{}</td></tr>"#, esc(name), if *default { "Yes" } else { "No" }, md(what)).unwrap();
        }
        body.push_str("</tbody></table></div>");
    }
    if !c.deps.is_empty() {
        body.push_str(r#"<h3>Sister crates it uses</h3><ul class="dep-list">"#);
        for (dep, optional, why) in c.deps {
            let opt = if *optional { r#"<span class="opt">optional</span>"# } else { "" };
            write!(body, r#"<li><a href="{root}crates/{dep}/" title="{w}">{dep}{opt}</a></li>"#, w = esc(&strip_md(why))).unwrap();
        }
        body.push_str("</ul>");
    } else {
        body.push_str(r#"<p>It has no dependencies.</p>"#);
    }
    let users: Vec<&Crate> = CRATES.iter().filter(|o| o.deps.iter().any(|d| d.0 == c.slug)).collect();
    if !users.is_empty() {
        body.push_str(r#"<h3>Used by</h3><ul class="dep-list">"#);
        for u in users {
            write!(body, r#"<li><a href="{root}crates/{s}/">{s}</a></li>"#, s = u.slug).unwrap();
        }
        body.push_str("</ul>");
    }
    section(&mut doc, "Installation", &body);

    let mut body = String::new();
    for snip in c.quickstart {
        body.push_str(&snippet(snip));
    }
    section(&mut doc, "Quick start", &body);

    // The comparison with the library it replaces.
    let mut body = format!(r#"<div class="callout"><p><strong>Matches {}:</strong> {}</p></div>"#, esc(up.name), md(c.parity));
    body.push_str("<h3>Where it differs</h3><ul>");
    for d in c.differences {
        write!(body, "<li>{}</li>", md(d)).unwrap();
    }
    body.push_str("</ul>");
    section(&mut doc, &format!("Compared with {}", up.name), &body);

    if !c.perf.is_empty() || !c.perf_notes.is_empty() {
        let mut body = String::new();
        for t in c.perf {
            body.push_str(&table(t));
        }
        for n in c.perf_notes {
            write!(body, "<p>{}</p>", md(n)).unwrap();
        }
        write!(
            body,
            r#"<p>Measure on your own machine with <code>cargo run --release --example bench</code>; the <a href="{ORG}/{}/blob/main/{}">performance notes</a> say how each figure was made.</p>"#,
            c.slug,
            if c.docs.iter().any(|d| d.0 == "Performance") { "docs/performance.md" } else { "README.md#speed" }
        )
        .unwrap();
        section(&mut doc, "Performance", &body);
    }

    let mut body = String::new();
    for v in c.verification {
        write!(body, "<p>{}</p>", md(v)).unwrap();
    }
    section(&mut doc, "Verification", &body);

    let mut body = String::from("<ul>");
    for v in c.scope {
        write!(body, "<li>{}</li>", md(v)).unwrap();
    }
    body.push_str("</ul>");
    section(&mut doc, "Scope", &body);

    let licence = if c.slug == "rustbcx" {
        format!(r#"<p>Apache License 2.0. The libraries it ports keep their own licences, listed in its <a href="{ORG}/rustbcx/blob/main/docs/credits.md">credits</a>.</p>"#)
    } else {
        format!(
            r#"<p>{}, as {} is. Its <a href="{ORG}/{}/blob/main/LICENSE"><code>LICENSE</code></a> keeps the original's copyright notices.</p>"#,
            esc(c.licence),
            esc(up.name),
            c.slug
        )
    };
    let licence = format!(
        r#"{licence}<p>Bug reports are welcome, above all anything the crate does differently from {}: that is the kind of bug these ports exist to rule out. <a href="{ORG}/{}/issues">Open an issue</a>.</p>"#,
        esc(up.name),
        c.slug
    );
    section(&mut doc, "Licence", &licence);

    // Previous and next crate.
    let i = CRATES.iter().position(|o| o.slug == c.slug).unwrap();
    doc.push_str(r#"<nav class="pager" aria-label="More crates">"#);
    if i > 0 {
        write!(doc, r#"<a href="{root}crates/{s}/"><span>Previous</span><b>{s}</b></a>"#, s = CRATES[i - 1].slug).unwrap();
    }
    if let Some(n) = CRATES.get(i + 1) {
        write!(doc, r#"<a class="next" href="{root}crates/{s}/"><span>Next</span><b>{s}</b></a>"#, s = n.slug).unwrap();
    }
    doc.push_str("</nav>");

    write!(s, r#"<article class="doc">{doc}</article>"#).unwrap();

    // Right: crates.io-style metadata, install line, links and contents.
    write!(
        s,
        r#"<aside class="aside" aria-label="About {slug}">
  <div class="panel"><h2>Metadata</h2><dl class="meta">
    <dt>Version</dt><dd>{version}</dd><dt>Licence</dt><dd>{lic}</dd><dt>Rust</dt><dd>1.100 or later</dd><dt>Ports</dt><dd><a href="{upurl}">{upname}</a> {upver}</dd>
  </dl></div>
  <div class="panel install"><h2>Install</h2>
    <p>Run in your project's folder:</p>
    <div class="copyline"><code>cargo add {slug}</code><button class="copy-btn" type="button" hidden>Copy</button></div>
    <p>Or add to <code>Cargo.toml</code>:</p>
    <div class="copyline"><code>{slug} = "{short}"</code><button class="copy-btn" type="button" hidden>Copy</button></div>
  </div>
  <div class="panel"><h2>Links</h2><ul class="link-list">
    <li><a href="https://docs.rs/{slug}">{book}API documentation</a></li>
    <li><a href="https://crates.io/crates/{slug}">{boxi}crates.io</a></li>
    <li><a href="{ORG}/{slug}">{github}Repository</a></li>
"#,
        slug = c.slug,
        version = c.version,
        lic = esc(c.licence),
        upurl = esc(up.url),
        upname = esc(up.name),
        upver = esc(up.version),
        book = icon("book"),
        boxi = icon("box"),
        github = icon("github"),
    )
    .unwrap();
    for (label, path) in c.docs {
        write!(s, r#"<li><a href="{ORG}/{}/blob/main/{path}">{}{label}</a></li>"#, c.slug, icon("file")).unwrap();
    }
    write!(s, r#"<li><a href="{}">{}The original: {}</a></li></ul></div>"#, esc(up.url), icon("origin"), esc(up.name)).unwrap();
    s.push_str(r#"<nav class="panel toc" aria-label="On this page"><h2>On this page</h2><ol>"#);
    for (id, title) in &toc {
        write!(s, r##"<li><a href="#{id}">{}</a></li>"##, esc(title)).unwrap();
    }
    s.push_str("</ol></nav></aside></div></main>");
    s.push_str(&footer(root));
    s
}

fn code_block(label: &str, highlighted: &str) -> String {
    format!(r#"<div class="code-label"><span>{label}</span></div><pre><code>{highlighted}</code></pre>"#)
}

fn snippet(s: &Snippet) -> String {
    let (label, html) = match s.lang {
        Lang::Rust => ("Rust", rust(s.code)),
        Lang::Toml => ("TOML", toml(s.code)),
        Lang::Shell => ("Shell", shell(s.code)),
    };
    format!(r#"<h3>{}</h3><div class="code-label"><span>{label}</span></div><pre><code>{html}</code></pre>"#, md(s.title))
}

fn table(t: &Table) -> String {
    let mut s = String::from(r#"<div class="table-wrap"><table>"#);
    write!(s, r#"<caption class="visually-hidden">{}</caption><thead><tr>"#, md(t.caption)).unwrap();
    for h in t.head {
        write!(s, r#"<th scope="col">{}</th>"#, esc(h)).unwrap();
    }
    s.push_str("</tr></thead><tbody>");
    for (i, row) in t.rows.iter().enumerate() {
        let class = if t.ours == Some(i) { r#" class="ours""# } else { "" };
        write!(s, "<tr{class}>").unwrap();
        for (j, cell) in row.iter().enumerate() {
            if j == 0 {
                write!(s, r#"<th scope="row">{}</th>"#, md(cell)).unwrap();
            } else {
                write!(s, r#"<td class="num">{}</td>"#, md(cell)).unwrap();
            }
        }
        s.push_str("</tr>");
    }
    s.push_str("</tbody></table></div>");
    write!(s, r#"<p style="font-size:15px;color:var(--text-muted);margin-top:-8px">{}"#, md(t.caption)).unwrap();
    if !t.note.is_empty() {
        write!(s, " {}", md(t.note)).unwrap();
    }
    s.push_str("</p>");
    s
}

fn strip_md(s: &str) -> String {
    s.replace(['`', '*'], "")
}

fn not_found_page() -> String {
    // A 404 can be served from any depth, so its links are absolute to the site's root.
    let root = "/";
    let mut s = head("Page not found — NRP Foundry", "This page was not cast.", root);
    s.push_str(&header(root, ""));
    let mut list = String::new();
    for c in CRATES {
        write!(list, r#"<li><a href="{root}crates/{s}/">{s}</a></li>"#, s = c.slug).unwrap();
    }
    write!(
        s,
        r#"<main id="main" class="notfound"><div class="wrap"><h1>404</h1><p>That page was never cast. Try the <a href="{root}">front page</a>, or one of the crates:</p><ul class="dep-list" style="justify-content:center">{list}</ul></div></main>"#
    )
    .unwrap();
    s.push_str(&footer(root));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dependency_is_a_crate() {
        for c in CRATES {
            for (dep, _, _) in c.deps {
                content::find(dep);
            }
        }
    }
}
