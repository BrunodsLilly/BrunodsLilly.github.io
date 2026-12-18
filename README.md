# brunodslilly.github.io

My site: who I am, what I built, and what I write. Plain HTML, no JavaScript, no trackers. A small Rust program builds it from Markdown.

## Commands

```bash
cargo run -p cli -- check    # look for problems in the content
cargo run -p cli -- build    # write the site to dist/
cargo run -p cli -- serve    # preview at http://127.0.0.1:4000, edits show on reload
cargo test --workspace
```

## Writing

The name of a file is its address: `content/posts/first-post.md` becomes `/writing/first-post/`. Use lowercase letters, digits and hyphens.

A post, in `content/posts/`:

```markdown
---
title: First post
summary: One sentence for the lists and the feed.
date: 2026-12-17
---
The text, in Markdown.
```

A project, in `content/projects/`, has `order: 1` in place of the date; the lowest comes first. Start its headings at `###`. `content/about.md` has the `working_line` and the text of the About page.

- This repository is public, so drafts stay out of it. `draft: true` makes `check`, `build` and `serve` refuse, but anything that was ever pushed can be read. Write drafts somewhere else.
- Raw HTML in Markdown is shown as text. For a post drawn in HTML (inline SVG, a `<style>` block), name it `NAME.html`: the same front matter, then HTML that goes to the page as written. Scripts, frames and `on...=` handlers are refused.
- Pictures are not supported yet.

`site.toml` has the title, the author, the domain and the contact links. Empty ones are left out.

## Publishing

The site is live at https://brunodslilly.github.io. Every push to `main` tests, builds and publishes it (Settings > Pages > Source is "GitHub Actions"). The earlier site lives on in the repository `old-portfolio`, at https://brunodslilly.github.io/old-portfolio/.

When the domain is bought:

1. Add the DNS records from [GitHub's guide](https://docs.github.com/en/pages/configuring-a-custom-domain-for-your-github-pages-site/managing-a-custom-domain-for-your-github-pages-site).
2. Enter the domain in Settings > Pages.
3. Set `domain` in `site.toml`, only the name, and push.
4. When GitHub offers it, tick Enforce HTTPS in Settings > Pages.

## How it is made

See [AGENTS.md](AGENTS.md).
