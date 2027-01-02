// `dist/shell/codicons.css`: the icons of the shell, from the font the pages have. Its rules are taken out of the pages' style sheet, so there is no
// second copy of the font, and no icon of ours that theirs does not have.
export function codiconsCss(pagesCss) {
  const rules = pagesCss.match(/@font-face\{font-family:codicon;[^}]*\}|@keyframes codicon-spin\{(?:[^{}]*\{[^{}]*\})*[^{}]*\}|(?<=[}]|^)\.codicon[^{}]*\{[^{}]*\}/g) ?? [];
  if (!rules.some((rule) => rule.startsWith("@font-face"))) throw new Error("the pages' style sheet has no codicon font");
  return `${rules.join("\n").replace(/url\(\.\//g, "url(/assets/")}\n`;
}
