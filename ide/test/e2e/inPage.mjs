// What the browser tests run in a document of the page. Plain JavaScript: the types of the tests are Node's.

/** The canvas has stopped moving: the same places for a run of drawn frames. */
export function still() {
  return new Promise((resolve) => {
    let last = "";
    let same = 0;
    const look = () => {
      const now = [...document.querySelectorAll(".react-flow__viewport, .react-flow__node")].map((e) => e.style.transform).join();
      same = now === last ? same + 1 : 0;
      last = now;
      if (same >= 20) resolve();
      else requestAnimationFrame(look);
    };
    look();
  });
}

/** Which of the computer's two VS Code's class on `<body>` says. */
export const kind = () => document.body.className.split(" ").filter((c) => c.startsWith("vscode-")).join(" ");
/** the HTML is there and its style sheets are read */
export const styled = () => document.body !== null && [...document.querySelectorAll("link[rel=stylesheet]")].every((link) => link.sheet !== null);
export const back = () => getComputedStyle(document.body).backgroundColor;
export const backgroundOf = (element) => getComputedStyle(element).backgroundColor;
export const fillOf = (element) => getComputedStyle(element).fill;
export const bordersOf = (elements) => elements.map((element) => getComputedStyle(element).borderTopWidth);
/** how large a drawing is, in its own units */
export const sizeOf = (svg) => ({ width: svg.viewBox.baseVal.width, height: svg.viewBox.baseVal.height });
/** a mark that a new load of the document would not have */
export const mark = () => void (window.marked = true);
export const marked = () => window.marked === true;
/** of a row of the sidebar: whether its name is cut, where the name ends, and where the first of the buttons drawn after it begins */
export function nameAndButton(row, text) {
  const name = [...row.querySelectorAll("span")].find((span) => span.children.length === 0 && span.textContent === text);
  const after = [...row.querySelectorAll("button")].filter((button) => name.compareDocumentPosition(button) & Node.DOCUMENT_POSITION_FOLLOWING && button.getClientRects().length > 0);
  return { cut: name.scrollWidth > name.clientWidth, end: name.getBoundingClientRect().right, button: Math.min(...after.map((button) => button.getBoundingClientRect().left)) };
}
/** what a page that wants another theme could post */
export function post() {
  for (const to of [window, window.parent, window.top]) {
    to.postMessage({ vnocShell: "theme", theme: "light" }, "*");
    to.postMessage({ theme: true }, "*");
  }
}

/** Every colour the browser computed for what is drawn in the document, that is not one the theme would draw. `own`, `other`: the values of it and of the other one. */
export function wrongColours({ theme, own, other }) {
  const context = new OffscreenCanvas(1, 1).getContext("2d", { willReadFrequently: true });
  const rgba = (css) => {
    context.clearRect(0, 0, 1, 1);
    context.fillStyle = css;
    context.fillRect(0, 0, 1, 1);
    return [...context.getImageData(0, 0, 1, 1).data];
  };
  const key = (css) => rgba(css).join(",");
  const mine = new Set(own.map(key));
  const theirs = new Set(other.map(key).filter((k) => !mine.has(k)));
  /** 0 black, 1 white */
  const light = ([r, g, b]) => {
    const part = (c) => (c / 255 <= 0.04045 ? c / 255 / 12.92 : ((c / 255 + 0.055) / 1.055) ** 2.4);
    return 0.2126 * part(r) + 0.7152 * part(g) + 0.0722 * part(b);
  };
  const over = (top, under) => [0, 1, 2].map((i) => (top[i] * top[3] + under[i] * (255 - top[3])) / 255).concat(255);
  const behind = (element) => {
    const layers = [];
    for (let at = element; at; at = at.parentElement) {
      const colour = rgba(getComputedStyle(at).backgroundColor);
      if (colour[3] > 0) layers.push(colour);
      if (colour[3] === 255) break;
    }
    return layers.reverse().reduce((under, top) => over(top, under), theme === "dark" ? [31, 31, 31, 255] : [255, 255, 255, 255]);
  };
  const faded = (element) => {
    for (let at = element; at; at = at.parentElement) if (Number(getComputedStyle(at).opacity) < 0.9) return true;
    return element.closest(":disabled, [aria-disabled=true]") !== null;
  };
  const found = new Set();
  for (const element of document.querySelectorAll("html, body, body *")) {
    const style = getComputedStyle(element);
    const box = element.getBoundingClientRect();
    if (style.visibility !== "visible" || (element !== document.documentElement && (box.width < 1 || box.height < 1))) continue;
    const name = `${element.tagName.toLowerCase()}.${String(element.getAttribute("class") ?? "").split(" ").slice(0, 3).join(".")}`;
    const say = (what, value) => found.add(`${name} ${what} ${value}`);
    const words = [...element.childNodes].some((node) => node.nodeType === 3 && node.textContent.trim() !== "");
    const drawn = [["background", style.backgroundColor]];
    if (words) drawn.push(["color", style.color]);
    if (parseFloat(style.borderTopWidth) > 0 && style.borderTopStyle !== "none") drawn.push(["border", style.borderTopColor]);
    if (parseFloat(style.borderLeftWidth) > 0 && style.borderLeftStyle !== "none") drawn.push(["border", style.borderLeftColor]);
    for (const [what, value] of drawn) if (rgba(value)[3] > 0 && theirs.has(key(value))) say(`${what} of the other theme`, value);
    const back = rgba(style.backgroundColor);
    if (back[3] > 230 && box.width * box.height > 600 && !mine.has(key(style.backgroundColor)) && light(back) > 0.4 !== (theme === "light")) say("a background of the wrong brightness", style.backgroundColor);
    // the numbers of the code's lines are faint in the cards' own theme (github-light, github-dark), in VS Code too
    if (words && !faded(element) && !element.matches(".line-numbers")) {
      const under = behind(element);
      const text = over(rgba(style.color), under);
      const [a, b] = [light(text), light(under)];
      const contrast = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
      if (contrast < 2) say(`words that cannot be read (${contrast.toFixed(1)})`, `${style.color} on ${under.slice(0, 3).map(Math.round).join(",")}`);
    }
  }
  return [...found];
}
/** what the code editor of the browser shows: the crumbs, the sentence that is over it, and the lines that are on the screen with their numbers */
export function codePage() {
  const words = (element) => element.textContent.replaceAll("\u00a0", " ");
  const view = document.querySelector(".editor")?.getBoundingClientRect() ?? { top: 0, bottom: window.innerHeight };
  // Monaco draws some lines above and below what can be seen
  const inOrder = (selector) =>
    [...document.querySelectorAll(selector)]
      .map((element) => [element.getBoundingClientRect(), element])
      .filter(([box]) => box.top + box.height / 2 > view.top && box.top < view.bottom)
      .sort(([a], [b]) => a.top - b.top)
      .map(([, element]) => words(element));
  const sentence = document.querySelector(".sentence");
  return {
    crumbs: [...document.querySelectorAll(".crumbs .folders, .crumbs button, .crumbs .crumb > span:not([aria-hidden])")].map(words).join(" › "),
    sentence: sentence === null ? null : words(sentence),
    numbers: inOrder(".editor .line-numbers").filter((number) => number !== ""),
    lines: inOrder(".editor .view-line"),
    // what Monaco marks: found words, the word at the cursor, its bracket
    found: document.querySelectorAll(".editor .findMatch, .editor .currentFindMatch").length,
    words: document.querySelectorAll(".editor .wordHighlight, .editor .wordHighlightStrong, .editor .wordHighlightText").length,
    brackets: document.querySelectorAll(".editor .bracket-match").length,
    selected: document.querySelectorAll(".editor .selected-text").length,
  };
}
