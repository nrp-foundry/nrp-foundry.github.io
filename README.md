# NRP Foundry website

The landing page and crate pages for [NRP Foundry](https://github.com/nrp-foundry): native Rust
ports of C libraries.

The site is plain HTML and CSS in [`docs/`](docs), which GitHub Pages serves. It is built by a
small, dependency-free Rust program in [`generator/`](generator):

| File | What it holds |
|---|---|
| `generator/src/content.rs` | Everything the site says about each crate: overview, highlights, features, quick start, differences from the original, performance, verification and scope |
| `generator/src/main.rs` | The page layouts: landing page, crate pages, dependency graph, 404 |
| `generator/src/render.rs` | HTML escaping, inline Markdown, and Rust/TOML highlighting |
| `generator/assets/` | `style.css` (the foundry theme, light and dark) and `site.js` (theme toggle, copy buttons, contents highlight) |

## Building

```sh
cd generator
cargo run              # rewrites ../docs
cargo run -- serve     # rewrites ../docs, then serves it on http://localhost:4000/
```

Commit the regenerated `docs/` with the change that produced it.

## Adding or updating a crate

Edit its entry in `generator/src/content.rs` (or add one to `CRATES`), and place it in a tier
of the dependency graph in `graph_svg` in `main.rs`. The landing page, the sidebar, the footer
and the "Used by" lists all follow from `CRATES`.

## Design

The type follows the Rust sites: Alfa Slab One for the wordmark (rust-lang.org), Fira Sans for
headings and interface (crates.io, rustdoc), Source Serif 4 for reading (rustdoc) and Fira Mono
for code. The colour is the foundry's: cast iron and charcoal, lit by molten gold (Rust's own
`#ffc832`) cooling through ember orange to slag red. The site follows the reader's light or
dark preference, and remembers a choice made with the toggle.

## Logo

The logo is drawn in code in `generator/src/logo.rs`: a cast-iron cog around a pour of molten
metal, with NRP cast across it. `cargo run -- brand` renders it, with headless Edge or Chrome,
into [`brand/`](brand):

| File | Use |
|---|---|
| `nrp-foundry-avatar.png` | 1024 × 1024 on a dark ground: the GitHub organisation's avatar |
| `nrp-foundry-logo.png`, `nrp-foundry-logo.svg` | The logo on a transparent ground |
| `nrp-foundry-mark.svg` | The small mark without letters, for favicons and the site's header |
| `nrp-foundry-social.png` | 1200 × 630 link-preview card, served as `docs/assets/og.png` |
