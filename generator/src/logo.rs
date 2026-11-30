//! The NRP Foundry logo, drawn in code so every size comes from one design: a cast-iron cog
//! framing a pour of molten metal into a ladle, with slab-serif NRP letters cast across it.
//!
//! The letters are shapes, not text, so the logo needs no font wherever it is shown.

use std::f64::consts::PI;
use std::fmt::Write as _;

const C: f64 = 256.0;

fn pt(r: f64, a: f64) -> (f64, f64) {
    (C + r * a.cos(), C + r * a.sin())
}

/// A cog ring: `n` teeth between `root` and `tip`, an opening of radius `inner`, and `holes`
/// bolt holes of radius `hole_r` around the middle of the band. Fill with `evenodd`.
fn cog(n: usize, tip: f64, root: f64, inner: f64, holes: usize, hole_r: f64) -> String {
    let pitch = 2.0 * PI / n as f64;
    let mut d = String::new();
    for i in 0..n {
        let a = i as f64 * pitch - PI / 2.0;
        let (a0, a1, a2, a3) = (a - 0.27 * pitch, a - 0.16 * pitch, a + 0.16 * pitch, a + 0.27 * pitch);
        let p0 = pt(root, a0);
        if i == 0 {
            write!(d, "M{:.2} {:.2}", p0.0, p0.1).unwrap();
        }
        let (p1, p2, p3, p4) = (pt(tip, a1), pt(tip, a2), pt(root, a3), pt(root, a0 + pitch));
        write!(
            d,
            "L{:.2} {:.2}A{tip} {tip} 0 0 1 {:.2} {:.2}L{:.2} {:.2}A{root} {root} 0 0 1 {:.2} {:.2}",
            p1.0, p1.1, p2.0, p2.1, p3.0, p3.1, p4.0, p4.1
        )
        .unwrap();
    }
    d.push('Z');
    let circle = |d: &mut String, cx: f64, cy: f64, r: f64| {
        write!(d, "M{:.2} {:.2}a{r} {r} 0 1 0 {} 0a{r} {r} 0 1 0 {} 0Z", cx - r, cy, 2.0 * r, -2.0 * r).unwrap();
    };
    circle(&mut d, C, C, inner);
    let band = (root + inner) / 2.0;
    for i in 0..holes {
        let (x, y) = pt(band, i as f64 * 2.0 * PI / holes as f64 - PI / 2.0);
        circle(&mut d, x, y, hole_r);
    }
    d
}

/// "NRP" in slab-serif strokes, 324 units wide and 120 tall, centred on the cog.
const LETTERS: &str = "\
M104 196h26v120h-26zM94 298h46v18h-46zM94 196h36v18h-36zM104 196h30l64 120h-30z\
M172 196h26v120h-26zM162 196h46v18h-46z\
M214 196h56c22 0 36 15 36 36s-14 36-36 36h-56zM240 214v36h26c11 0 16-8 16-18s-5-18-16-18z\
M214 196h26v120h-26zM204 298h50v18h-50zM204 196h20v18h-20z\
M254 262h28l28 54h-30zM272 298h44v18h-44z\
M324 196h56c24 0 38 16 38 40s-14 40-38 40h-56zM350 214v44h26c12 0 18-9 18-22s-6-22-18-22z\
M324 196h26v120h-26zM314 298h50v18h-50zM314 196h20v18h-20z";

fn defs(id: &str) -> String {
    format!(
        r##"<defs>
<linearGradient id="{id}-iron" x1=".2" y1="0" x2=".8" y2="1"><stop offset="0" stop-color="#94806e"/><stop offset=".35" stop-color="#5e4e42"/><stop offset=".7" stop-color="#3a3029"/><stop offset="1" stop-color="#211c18"/></linearGradient>
<radialGradient id="{id}-bg" cx=".5" cy=".62" r=".62"><stop offset="0" stop-color="#4a1d0c"/><stop offset=".55" stop-color="#1f120c"/><stop offset="1" stop-color="#0e0c0b"/></radialGradient>
<linearGradient id="{id}-molten" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff3c4"/><stop offset=".3" stop-color="#ffc832"/><stop offset=".75" stop-color="#ff7a1a"/><stop offset="1" stop-color="#d9381e"/></linearGradient>
<linearGradient id="{id}-rim" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#ffe08a"/><stop offset=".5" stop-color="#ff7a1a"/><stop offset="1" stop-color="#d9381e"/></linearGradient>
<linearGradient id="{id}-surface" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#d9381e"/><stop offset=".5" stop-color="#ffd86b"/><stop offset="1" stop-color="#ff7a1a"/></linearGradient>
<linearGradient id="{id}-steel" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fbf6ef"/><stop offset=".55" stop-color="#d9cfc4"/><stop offset="1" stop-color="#9c8d80"/></linearGradient>
<radialGradient id="{id}-heat" cx=".5" cy=".78" r=".75"><stop offset="0" stop-color="#ff7a1a" stop-opacity=".75"/><stop offset=".45" stop-color="#8a2a12" stop-opacity=".45"/><stop offset="1" stop-color="#15120f" stop-opacity="0"/></radialGradient>
<clipPath id="{id}-inside"><circle cx="256" cy="256" r="166"/></clipPath>
<filter id="{id}-glow" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur stdDeviation="6"/></filter>
</defs>"##
    )
}

/// The pour and the ladle, clipped to the cog's opening.
fn pour(id: &str) -> String {
    format!(
        r##"<g clip-path="url(#{id}-inside)">
<circle cx="256" cy="256" r="166" fill="#15120f"/>
<circle cx="256" cy="256" r="166" fill="url(#{id}-heat)"/>
<path d="M296 96c14 70 6 168-42 274h26c44-106 54-204 40-274z" fill="url(#{id}-molten)" filter="url(#{id}-glow)" opacity=".7"/>
<path d="M300 96c13 70 5 168-40 272h16c42-104 50-202 38-272z" fill="url(#{id}-molten)"/>
<path d="M164 372h184c-4 50-44 64-92 64s-88-14-92-64z" fill="#2c241e" stroke="#5c4a3d" stroke-width="4" stroke-linejoin="round"/>
<ellipse cx="256" cy="372" rx="92" ry="13" fill="url(#{id}-surface)"/>
<g fill="#ffc832"><circle cx="240" cy="352" r="3.5"/><circle cx="292" cy="344" r="3"/><circle cx="226" cy="338" r="2.2"/><circle cx="306" cy="358" r="2.6"/><circle cx="276" cy="330" r="2"/></g>
</g>"##
    )
}

fn ring(id: &str, n: usize, holes: usize) -> String {
    let body = cog(n, 248.0, 220.0, 166.0, holes, 11.0);
    format!(
        r##"<path d="{body}" fill="url(#{id}-iron)" fill-rule="evenodd" stroke="#1a1512" stroke-width="3" stroke-linejoin="round"/>
<circle cx="256" cy="256" r="166" fill="none" stroke="url(#{id}-rim)" stroke-width="10" filter="url(#{id}-glow)" opacity=".85"/>
<circle cx="256" cy="256" r="167" fill="none" stroke="url(#{id}-rim)" stroke-width="4"/>
<circle cx="256" cy="256" r="232" fill="none" stroke="#9c8470" stroke-opacity=".35" stroke-width="2"/>"##
    )
}

/// The full logo on a 512 unit square; `background` paints a square behind it (for avatars).
pub fn full(id: &str, background: bool) -> String {
    let (open, close) = if background {
        (format!(r##"<rect width="512" height="512" fill="url(#{id}-bg)"/><g transform="translate(32 32) scale(.875)">"##), "</g>")
    } else {
        (String::new(), "")
    };
    // The letters: a dark casting outline behind, then the bright steel face.
    let letters = format!(
        r##"<path d="{LETTERS}" fill="#0e0c0b" stroke="#0e0c0b" stroke-width="11" stroke-linejoin="round" fill-rule="nonzero"/>
<path d="{LETTERS}" fill="url(#{id}-steel)"/>"##
    );
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" role="img" aria-label="NRP Foundry">{defs}{open}{pour}{ring}{letters}{close}</svg>"##,
        defs = defs(id),
        pour = pour(id),
        ring = ring(id, 24, 5),
    )
}

/// The small mark for favicons and the header: the same cog and pour, without letters, with
/// fewer, bolder teeth so it still reads at 16 pixels.
pub fn mark(id: &str, standalone: bool) -> String {
    let ns = if standalone { r#" xmlns="http://www.w3.org/2000/svg""# } else { "" };
    format!(
        r##"<svg{ns} viewBox="0 0 512 512" aria-hidden="true">{defs}{pour}{ring}</svg>"##,
        defs = defs(id),
        pour = pour(id),
        ring = ring(id, 16, 0),
    )
}
