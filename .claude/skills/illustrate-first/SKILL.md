---
name: illustrate-first
description: House style for every page and post on this site. Use before writing or changing any content in content/, so information is shown with figures, not paragraphs.
---

# Illustrate first

Bruno's rule (Dec 18, 2026): "Maintain discipline of illustrations and figures to represent data and information and cut down on text."

## The rules
1. **A figure for every idea.** Each section leads with one figure: a diagram, a chart, a scorecard, a flow or a set of icon cards. Text explains the figure; it never replaces it.
2. **Numbers become visuals.** Counts, scores and comparisons are stat tiles, bars or colored status badges, never only a sentence.
3. **Processes become flows.** Steps are boxes and arrows or numbered tiles. Cycles are circles.
4. **Cut the words.** One-line lede. At most two short sentences under any figure. Lists of 3 to 7 short items. No paragraph over three lines.
5. **Define before you use.** A term like loop, lead or flywheel links to the post that defines it (writing/ambitions-methods-and-loops/) on first use.
6. **Link related pages** with relative links (../slug/), so the site works under any base path.

## How to build figures here
- Posts that need figures are `.html` files in content/posts/ with the usual front matter. No scripts, iframes, event handlers or javascript: links (the adapter rejects them).
- Inline SVG with a viewBox, `width:100%`. Text in SVG uses `fill: currentColor` so it reads in light and dark; fixed colors only on solid shapes, with white or near-black text on them.
- Scope CSS under one class per post (for example `.wk`, `.lp`). Prefer compact figures: a viewBox about 440 wide with 16px+ text fits a phone without scrolling (cap it with `max-width: 440px` on desktop). A flow of boxes is better as wrapping HTML chips than a wide SVG. A wide SVG sits in a `.fig` wrapper that scrolls sideways under 600px, with `min-width` at least viewBox width × 12 ÷ its smallest font size, so no text renders under 12px.
- Palette: green #00a86b (working, done), red #d62839 (stuck, failing), amber #f4a259 (waiting, half), gray #8a94a6 (not started), blue #2f7fd0 (process, meta). Same meaning on every page.
- Every SVG gets a role="img" and an aria-label that says what the figure shows.

## Before you commit
- Look at the page at desktop and phone widths, in light and dark.
- Check no figure text is under 12px on a phone, and nothing overlaps.
- Privacy: career may be public; family never; nothing from the employer's work; no money details, local paths or private account names.
