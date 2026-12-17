---
title: Story pictures
summary: An app that turns the text a parent reads aloud into a printed picture booklet, so a toddler can follow along in books with few pictures.
order: 1
---
### How it works

It cuts the text into scenes and draws one picture for each. Every picture is drawn from approved character sheets, never from the previous picture.

The core is written in Rust, with ports and adapters around it, so the AI provider can be swapped.

### What it cost

Chapter 1 of *The Wonderful Wizard of Oz*: 1,145 words, 27 pictures, about $2.32 including tests.

### Where it stands

It runs from the command line today. Web and iPhone apps are designed for, not built.
