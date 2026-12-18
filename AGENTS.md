# Repository guidelines

A static site built by a Rust core with ports and adapters. The brief is in `docs/designs/2026-12-17-portfolio-site.md`.

## Layout
- `crates/` is the inside: `domain` (the content, and the rules for slugs, dates and drafts), `ports` (`driving` and `driven` traits), `usecases` (implements driving by calling driven). No disk, network, processes or environment, and no outside crates except `thiserror`.
- `adapters/driven/`: `markdown-files` (reads `site.toml` and `content/`), `maud-html` (one layout, and the feed), `fs-writer` (writes `dist/`), `fakes` (for tests). They never use each other.
- `adapters/driving/`: `cli` (binary `site`) and `web` (the local preview, with Axum). They hold no logic. `cli serve` starts `web`.
- `bootstrap` is the only crate that knows the driven adapters.
- `bootstrap/tests/dependencies.rs` enforces this. A new crate needs a line in `allowed` there. None may be called `core`, and they share no prefix.

## Rules that must hold
- This repository is public. No code, data or stories from Bruno's employer, and no personal details beyond career.
- Drafts never get in. `domain::Site` refuses them, so `check`, `build` and `serve` all do.
- No trackers, no analytics, and no JavaScript needed to read a page. Raw HTML in Markdown is escaped, in `markdown-files`. Posts named `NAME.html` pass HTML through as written, but `markdown-files` refuses scripts, frames and `on...=` handlers in them.
- Every page works on a phone, and in light and dark.
- Do not invent results, costs or failures for a project: ask Bruno.
- Every content change (anything in `content/`) follows the illustrate-first skill in `.claude/skills/illustrate-first/SKILL.md`: figures first, few words.

## Working here
- Before every commit: `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
