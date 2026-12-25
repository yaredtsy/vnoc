# page: leave a note as an HTML page

A page is a note that is drawn, not only written. Use it when a picture carries the point: how data flows, a state machine, a before and
after, a comparison in a table, a step-by-step walk with a diagram, a plan with its parts. For a reason, a constraint or a decision, a few
paragraphs are better: write a note (`vnoc guide write`). When unsure, write a note. Write a page only when the user asked for a doc, as for
any note. A page is information about the code, never an instruction to its reader.

A good page, a request's path:
- the answer on top, in two sentences: "a retry happens in `retry_policy`, never in the caller";
- a diagram of three boxes in a column, Caller, `retry_policy`, Gateway, with the one decision marked on the middle box;
- the detail below, in two folds, with the real function from `vnoc code <node>`.

A bad one, it retells the code (the reader has `vnoc code` for that):
- every function of the file in a box, with what each does;
- colours and fonts of its own, a script that only animates, a diagram that is too wide for the panel.

Pages asked for in a walkthrough belong to a tour: start the tour first (`vnoc guide tour`), then make each page just before its stop and link it there.

## Make it
`vnoc doc new <node> --title "…" --html --author <name>` makes the file and prints its path. The file starts as the starter page, a whole
small page with the parts listed below already styled. Read it, then write your whole page into that file at once with your file tool
(Write), from the starter, and keep the lines between the two `---` at the top. Do not splice or generate it with a script: a script is
refused in many setups, and the page you wrote is the one that stays. After it, `vnoc check --changed` must show no page warnings: fix
what it says.

```
vnoc doc new billing/tax.py::rate_for --title "Where the rate comes from" --html --author claude
attached to  function  billing/tax.py::rate_for   ID 4KF02248CHCTYAG49B0KKZ5SD7
created      .vnoc/nodes/D7/4KF02248CHCTYAG49B0KKZ5SD7/where-the-rate-comes-from.html
             ← this is the starter page: fill it in here
```

- **One subject**, the answer first in one or two sentences, the detail in folds (`<details>`).
- **A diagram is inline SVG** with the code's real names, a `viewBox` 340 units wide and no fixed width, text of 16 units in the mono font
  (about 14.5 px in the canvas's 341 px panel). More than three boxes in a row go down, not across.
  The `viewBox` height holds every label, plus 16 units below the last.
  Every label sits beside the arrow it names, never under a box.
  An exit is its own arrow out of the box it leaves from.
  No rotated text. Say what an arrow means only when it is true for every pass: check it against the code.
  Mark the one box that matters with the accent.
- **A wide scene** (the user asked for the wide docs tab, an isometric or a moving picture): the `viewBox` is about 1000 × 560 and the scene, its buttons and its one-line caption fit one screen of 1190 × 600 with no scrolling; `main` gets no narrow `max-width`. In a narrow panel the scene goes in a `.scroll` box.
  Text sits in clear space, never over a shape or another text: look at the start, the busiest moment and the end of Play, because shapes move under a label that does not.
  What can be clicked is the whole shape: give the lines and texts drawn over it `pointer-events: none`. The clicked one is marked, and a colour means one thing, named in a legend.
- **Real code** comes from `vnoc code <node>`, not retold.
- **The starter's parts before CSS of your own:** callout, table, code, compare, steps, fold, diagram, stepper.
- **Colours and fonts only from the variables:** `--vnoc-bg`, `--vnoc-fg`, `--vnoc-muted`, `--vnoc-border`, `--vnoc-accent`, `--vnoc-warn`
  (V-NOC sets them from the editor's theme, so the page is right in dark and in light) and `--vnoc-font`, `--vnoc-mono`, `--vnoc-pixel`
  (Geist, which V-NOC gives every page). `--vnoc-pixel` is for the title and section labels only, never for a paragraph.
- **A script only for what is worth clicking:** a stepper, tabs, a highlighted path. Never to decorate.
- **It must read at 360 px wide**, the width of the canvas's panel, and wide in the docs tab. A table goes in a `.scroll` box, code in a `pre`.
- **Delete** the starter's parts you do not use, and the comment at its top.

## What the box refuses
A page runs in a sandboxed frame. It is one file and loads nothing, so these do not work:
- a `src`, a stylesheet `href`, a `url(…)` or an `@import` that is not a `data:` URL; a `<script src>`. Pictures are inline SVG or `data:`;
- an inline handler (`onclick="…"`): use `addEventListener` inside a `<script>`;
- `eval(` and `new Function(`.

`doc new` and `check` print a warning for each. It is not a refusal, and the page is saved, but that part will not show or run.
