# Brief: portfolio site (brunodslilly.github.io)

## Goal
A fast, plain personal site for Bruno: who he is (working line), what he built (projects: what worked, what broke, what it cost), and his writing. Repo brunodslilly.github.io (GitHub user site, account brunodslilly). Served later on Bruno's own domain, not bought yet.

## Done when
1. New local git repo at ~/Code/brunodslilly.github.io, branch main, work committed locally in small commits. This brief saved as docs/designs/2026-12-17-portfolio-site.md.
2. `cargo run -p cli -- build` writes the static site to dist/; `cargo run -p cli -- serve` previews it locally (Axum); `cargo run -p cli -- check` validates content.
3. Pages in dist/: Home (working line + latest pieces), Projects (Story pictures first), Writing (list + one page per post), About, and an RSS feed (feed.xml).
4. Content is Markdown with front matter in content/ (content/projects/*.md, content/posts/*.md, content/about.md), so new writing needs no code.
5. Config in site.toml: title, author, domain (empty for now), x_handle, email (both empty for now). If domain is set: dist/CNAME holds it and canonical and RSS URLs use https:// plus the domain; if empty: no CNAME and URLs use https://brunodslilly.github.io. Empty contact fields hide the contact links.
6. `cargo test --workspace` passes, with tests for: every page and feed.xml present in dist; feed.xml parses as XML; CNAME present only when domain set; pages contain no script tags (readable with JavaScript off); check fails if any content file has draft: true (drafts stay out of this public repo); fakes-based unit tests for the use cases.
7. .github/workflows/pages.yml: on push to main, install stable Rust, cargo test --workspace, cargo run -p cli -- build, actions/upload-pages-artifact with dist/, then actions/deploy-pages (permissions pages: write, id-token: write). Current major versions of the actions.
8. README.md lists Bruno's manual steps for later: create the public repo brunodslilly.github.io on GitHub, push main, Settings > Pages > Source = "GitHub Actions"; when the domain is bought, set domain in site.toml, add the DNS records from https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site, enter the domain in Settings > Pages, tick Enforce HTTPS.

## Rules that must hold
- No GitHub repo, no remote, no push. Local commits only.
- Architecture: modular Rust Cargo workspace, DDD, ports and adapters (hexagonal); core independent of any driving adapter; web via HARM (HTMX, Axum, Rust, Maud). Keep it thin; no HTMX in v1.
  - crates/domain (Profile, Project, Post, Page, SiteConfig; slug and draft rules), crates/ports (driving: BuildSite, CheckSite; driven: ContentSource, Renderer, SiteWriter), crates/usecases.
  - adapters/driven/markdown-files (pulldown-cmark + front matter), adapters/driven/maud-html (one layout), adapters/driven/fs-writer, adapters/driven/fakes; adapters/driving/cli (build, check, serve), adapters/driving/web (Axum preview); bootstrap wires them.
  - Dependencies point inward; nothing in crates/ touches disk or network. No crate named core, no common prefix on every crate name, all publish = false.
- Nothing from Eli Lilly (Bruno's employer): no code, data or stories.
- No personal details beyond career. No trackers or analytics. No JavaScript needed to read a page.
- Works on a phone; light and dark via prefers-color-scheme. Plain, fast, good typography.

## First content
- Working line: "I'm a software engineer trained in chemical and biomolecular engineering. I build and test AI tools for hard engineering and business problems, and I show what worked, what broke and what it cost."
- About: that line plus a short placeholder paragraph marked TODO for Bruno.
- Projects: Story pictures: an app that turns the text a parent reads aloud into a printed picture booklet so a toddler can follow along in books with few pictures; Rust core, ports and adapters, AI provider swappable; every picture drawn from approved character sheets, never from the previous picture; Oz chapter 1: 1,145 words, 27 pictures, about $2.32 including tests. Command line today; web and iPhone apps designed for, not built.
- Writing: no posts yet. Show "Writing coming soon."

## Report back
What was built, commit hashes, the cargo test --workspace result, the exact commands, anything not done and why, and anything that needed a guess. When done, append one line to ~/SecondBrain/Log/2026-12-17.md (append only): "- Site coding agent: built brunodslilly.github.io locally (COMMIT); learned: ONE LINE."
