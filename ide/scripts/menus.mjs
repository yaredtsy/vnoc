// `dist/shell/menus.json`: the three menus of the extension that the shell draws, each entry with its title and icon (docs/38-standalone/04-the-shell.md §3).

export const MENUS = ["webview/context", "view/title", "view/item/context"];

/** `manifest`: `extension/package.json`. */
export function menusOf(manifest) {
  const commands = new Map(manifest.contributes.commands.map((c) => [c.command, c]));
  const entry = ({ command, when, group }) => {
    const { title, icon } = commands.get(command);
    const codicon = /^\$\((.+)\)$/.exec(icon ?? "")?.[1];
    return { command, title, ...(codicon ? { icon: codicon } : {}), when, group };
  };
  return Object.fromEntries(MENUS.map((name) => [name, manifest.contributes.menus[name].filter((e) => e.command).map(entry)]));
}
