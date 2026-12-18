---
title: Story pictures
summary: An app that turns the text a parent reads aloud into a printed picture booklet, so a toddler can follow along in books with few pictures.
order: 1
---
See [the example books](https://brunodslilly.github.io/story-pictures/), the first chapter of *The Wonderful Wizard of Oz* and *A Chair for the Dragon*, or read [the code](https://github.com/BrunodsLilly/story-pictures).

### How it works

It cuts the text into scenes and draws one picture for each. Every picture is drawn from approved character sheets, never from the previous picture.

The core is written in Rust, with ports and adapters around it, so the AI provider can be swapped.

### What broke

- **The first plan was gray and still.** Five of the first seven pictures for the Oz chapter showed nobody. One request for bright colors, lively poses and a character in nearly every picture fixed it, and that is now the default look.
- **The house came back down.** Six pictures show sun or the ground outside while the house should be up in the cyclone. The plan never said that the house was in the air.
- **Some pictures get the mood or the details wrong.** Some smile where the text is bleak or tense, and two show a farmhouse and trees where the text says there were none.
- **The reference sheets were too big to send.** Four of them saved as PNG went over Google's 20 MB limit for a request, so sheets are now saved as JPEG.
- **Looks still drift a little.** In one test picture, Dorothy's checked collar came out white.

### What it cost

Chapter 1 of *The Wonderful Wizard of Oz*: 1,145 words, 27 pictures, about $2.32 including tests.

### Where it stands

It runs from the command line today. Web and iPhone apps are designed for, not built.
