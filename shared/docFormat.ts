// The two kinds of doc (docs/36-html-docs.md): a `*.md` note or a `*.html` page. The same rule as the core's `DocFormat::of_file`
// (`crates/vnoc/src/userdata/read.rs`): decided from the file name, here and nowhere else. Pure: no `vscode`, no React.

export type DocFormat = "md" | "html";

/**
 * The kind of doc a file is, from its name: the endings are exact and lower case (`a.MD`, `a.htm` and `a.html.bak` are not docs), so a doc
 * is what the core lists. `file` may be a bare name or a path with `/` or `\` (a Windows path); only its end is looked at. `null`: not a doc.
 */
export function docFormat(file: string): DocFormat | null {
  if (file.endsWith(".md")) return "md";
  if (file.endsWith(".html")) return "html";
  return null;
}
