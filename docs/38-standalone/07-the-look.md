# 7. The look

The list of projects and the sidebar. Drawn in [mockup/look.html](mockup/look.html): open it with `?view=home`, `empty`, `one`, `many` or `window`, and `&theme=light`.

| | dark | light |
|---|---|---|
| the list of projects | [picture](pictures/look-home-dark.png) | [picture](pictures/look-home-light.png) |
| the sidebar | [picture](pictures/look-window-dark.png) | [picture](pictures/look-window-light.png) |

**The idea:** V-NOC shows code as nodes joined by lines, and its mark is three nodes joined by lines. So the first page is that too. Everything else stays quiet.

## 1. The list of projects

- The canvas' dotted ground. One block, at most 820 px wide, in the middle, 96 px from the top.
- **The root:** the mark (38 px) and *V-NOC* (22 px). It is as high as the first node, so the line to the project opened last is straight.
- **A node:** 58 px high, 12 px apart, with the border and the stripe of a canvas card. The name, the path under it, and at the right *Opened today*, *Opened Dec 29* or *Not found*. A long path is cut with `…`, and the tooltip has all of it.
- **The lines** are one SVG, drawn from the number of nodes: the heights are fixed, so nothing is measured.
- Pointed at or focused: the line and the border take the green of the mark. That is the only green beside the mark.
- *Not found*: the ground shows through and the name is dim. It is not a link.
- *Add a project*: a dashed line and a dashed border. *Copy Command* says *Copied* for two seconds.
- Below 640 px the root stands above the nodes and there are no lines.

## 2. The sidebar

From the top:

1. **The mark and *V-NOC***, a link to the list of projects. The row is as high as the canvas' bar, and the line under both is one line.
2. **The project's name**, with *Collapse All* and *More Actions*. It is a title, not a link.
3. **The search box:** 28 px, a border and no fill.
4. **The path of the focus**, when there is one: a filled strip of the same width as the box.
5. **The rows:** 24 px. The colour under the pointer and of the selection is a rounded strip, 6 px from each side; the rows of the search results and of Tours have it too. The indent guides are always there, very faint. The arrows are dim.
6. **Tours** and **Needs Attention:** sentence case, the number in dim text with no pill, and no number when it is 0. The two headers have the same sizes, and their words, numbers and buttons stand under each other.
7. **The headers of the panels**, when an Explore is open: *Main* and *Explore: …*, in the same type as Tours.

**Folders are blue and files are grey**, as on vnoc.dev. Today both have the colour of the text, so a tree of files is one grey block.

**No name is cut without a `…`:** not in a row before its buttons, and not in the path of the focus, where the last name gives way last.

## 3. What VS Code gets

The sidebar is one page for both, and in VS Code it must look like VS Code.

| Change | In VS Code too |
|---|---|
| a name ends in `…`, before the buttons and in the path of the focus | yes: a mend |
| no number at Tours when there is none | yes: a mend. A number keeps its pill there |
| the arrows are dim | yes |
| the colours of folders and files | no: there the theme says them |
| row height, rounded strips, guides at rest, sentence case, the search box and the focus strip, the number at Needs Attention | no |
| the mark and the project's name | no: VS Code draws the title |

How: the sizes are variables in `tokens.css`, with VS Code's look as their value, and `ide/shell/look.css` gives the browser's. No page asks where it runs. The height of a row is also a number in the list's code, so it
comes as `data-row-height`, the way `data-hover-delay` does.

`look.css` holds these colours and no others:

| | dark | light |
|---|---|---|
| the mark | `#2fd27a` | `#1fae60` |
| a lit line | `#2fd27a` | `#237a4a` |
| folder | `#4e94ce` | `#2f6fa8` |
| file | `#8a8f96` | `#6f757c` |
| under the pointer | as VS Code | `#ebebeb` |
| selected, the list has the keyboard | as VS Code | `#dcebf9` |

The last two: in *Light Modern* they can hardly be told from the sidebar's own grey. Its dim text has the colour of the text, so here it is the text's colour, thinner (78%). The colours of folders and files are also those of the canvas' cards in the browser.

## Not now

A box to find a project (when somebody has more than a screen of them), *Add a project* with a button (a page cannot choose a folder; the server would have to), colours of one's own.
