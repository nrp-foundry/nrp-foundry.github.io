//! `cargo run -- brand`: renders the logo to PNG files with headless Microsoft Edge (or
//! Chrome): an avatar for the GitHub organisation, a transparent logo, and the social card
//! that link previews show.

use crate::logo;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const BROWSERS: &[&str] = &[
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/usr/bin/google-chrome",
    "/usr/bin/chromium",
];

fn page(width: u32, height: u32, background: &str, body: &str) -> String {
    format!(
        r#"<!doctype html><html><head><meta charset="utf-8">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Alfa+Slab+One&family=Fira+Mono:wght@500&family=Fira+Sans:wght@600&family=Source+Serif+4:opsz,wght@8..60,400&display=block">
<style>html,body{{margin:0;width:{width}px;height:{height}px;overflow:hidden;background:{background}}} svg{{display:block}}</style>
</head><body>{body}</body></html>"#
    )
}

fn social_card() -> String {
    let body = format!(
        r##"<div style="position:relative;width:1200px;height:630px;background:#0e0c0b;overflow:hidden;font-family:'Fira Sans',sans-serif">
  <div style="position:absolute;left:-180px;top:-160px;width:900px;height:900px;background:radial-gradient(closest-side,rgba(255,122,26,.30),rgba(217,56,30,.10) 55%,transparent 72%)"></div>
  <div style="position:absolute;inset:auto 0 0 0;height:8px;background:linear-gradient(90deg,#ffe08a,#ffc832 22%,#ff7a1a 62%,#d9381e)"></div>
  <div style="position:absolute;left:70px;top:95px;width:440px;height:440px">{logo}</div>
  <div style="position:absolute;left:575px;top:118px;right:60px;color:#efe7dd">
    <div style="font:600 18px 'Fira Sans';letter-spacing:.22em;color:#8f8174">NATIVE RUST PORTS · _NRP</div>
    <div style="font:400 96px/1 'Alfa Slab One';margin:22px 0 26px">NRP <span style="color:#ffc832">Foundry</span></div>
    <div style="font:400 34px/1.4 'Source Serif 4';color:#c4b7a9">C libraries, recast in Rust.<br>The same bytes as the originals,<br>in safe <span style="font-family:'Fira Mono';font-size:30px">#![no_std]</span> Rust.</div>
    <div style="font:500 24px 'Fira Mono';color:#ffb347;margin-top:34px">nrp-foundry.github.io</div>
  </div>
</div>"##,
        logo = logo::full("og", false).replacen("<svg ", r#"<svg width="440" height="440" "#, 1),
    );
    page(1200, 630, "#0e0c0b", &body)
}

fn find_browser() -> Option<PathBuf> {
    BROWSERS.iter().map(PathBuf::from).find(|p| p.exists())
}

fn file_url(path: &Path) -> String {
    let p = path.to_string_lossy().replace('\\', "/").replace(' ', "%20");
    if p.starts_with('/') { format!("file://{p}") } else { format!("file:///{p}") }
}

pub fn render(here: &Path, site: &Path) {
    let Some(browser) = find_browser() else {
        eprintln!("No Edge or Chrome found; skipping the PNGs.");
        return;
    };
    let work = here.join("target").join("brand");
    let out = here.parent().unwrap().join("brand");
    fs::create_dir_all(&work).unwrap();
    fs::create_dir_all(&out).unwrap();
    fs::write(out.join("nrp-foundry-logo.svg"), logo::full("logo", false)).unwrap();
    fs::write(out.join("nrp-foundry-mark.svg"), logo::mark("mark", true)).unwrap();

    let sized = |svg: String, n: u32| svg.replacen("<svg ", &format!(r#"<svg width="{n}" height="{n}" "#), 1);
    let jobs: [(&str, u32, u32, String, PathBuf); 3] = [
        ("avatar", 1024, 1024, page(1024, 1024, "#0e0c0b", &sized(logo::full("av", true), 1024)), out.join("nrp-foundry-avatar.png")),
        ("logo", 1024, 1024, page(1024, 1024, "transparent", &sized(logo::full("lg", false), 1024)), out.join("nrp-foundry-logo.png")),
        ("social", 1200, 630, social_card(), out.join("nrp-foundry-social.png")),
    ];
    for (name, w, h, html, png) in jobs {
        let src = work.join(format!("{name}.html"));
        fs::write(&src, html).unwrap();
        let status = Command::new(&browser)
            .args([
                "--headless=new",
                "--disable-gpu",
                "--hide-scrollbars",
                "--force-device-scale-factor=1",
                "--default-background-color=00000000",
                "--virtual-time-budget=6000",
            ])
            .arg(format!("--user-data-dir={}", work.join("profile").display()))
            .arg(format!("--window-size={w},{h}"))
            .arg(format!("--screenshot={}", png.display()))
            .arg(file_url(&src))
            .status()
            .expect("run the browser");
        println!("{name}: {} ({status})", png.display());
    }
    let _ = fs::copy(out.join("nrp-foundry-social.png"), site.join("assets").join("og.png"));
}
