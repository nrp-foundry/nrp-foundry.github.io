# Architecture Overview — NRP Foundry Website

> Keep this document concise and high-signal so any engineer or coding agent can understand the system in one read. Update it when boundaries or data flows change.

## System Summary

Two-directory static site pipeline: `generator/` is a zero-dependency Rust 2024 program (`content.rs`, `main.rs`, `render.rs`, `logo.rs`, `brand.rs`, `assets/`) that wipes and writes plain HTML/CSS/SVG/JS pages into `docs/` for GitHub Pages and renders brand PNGs/SVGs into `brand/`.

## Components & Boundaries

| Component | Location | Responsibility |
| :--- | :--- | :--- |
| _TBD_ | _TBD_ | _Populate as core modules are created._ |

## Key Invariants & Contracts

Zero external Rust or npm dependencies, `docs/` always matches `cd generator && cargo run` byte-for-byte, proper HTML escaping in `render.rs`, and strictly relative asset/page links.

## External Integrations & Data Stores

- _List external APIs, databases, queues, or third-party services as they are added._

## Decision History

Significant architectural choices are recorded in [`docs/decisions/`](./decisions/0000-template.md).
