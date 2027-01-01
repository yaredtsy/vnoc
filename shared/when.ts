// What a menu's `when` clause says, and the order of a menu's entries (`contributes.menus` of extension/package.json). VS Code reads them itself; a side that
// draws its own menus, and the tests of the menus, read them here. Pure: no `vscode`.

export interface MenuEntry {
  command?: string;
  submenu?: string;
  when?: string;
  group?: string;
}

/**
 * The part of `when` clauses these menus use: `&&`, `||`, `!`, parentheses, `==`, `!=`, `=~` with a regular expression, `>` and `<` on numbers, and `key in list` (a context key that holds a list), and a bare key
 * (true when set). A bare word on the right of `==` is a string. A clause it cannot read throws.
 */
export function evalWhen(source: string, context: Record<string, unknown>): boolean {
  const unread = () => new Error(`could not read the whole clause: ${source}`);
  const regexes: string[] = [];
  const text = source.replace(/\/(?:\\.|[^/\\])+\//g, (re) => (regexes.push(re.slice(1, -1)), `__re${regexes.length - 1}__`));
  const token = /\(|\)|&&|\|\||==|!=|=~|!|>|<|[^\s()!&|=<>]+/g;
  const tokens = text.match(token) ?? [];
  if (text.replace(token, "").trim() !== "") throw unread(); // a lone `&`, `|` or `=`, which no operator is made of
  let at = 0;
  /** the next token, which must be there and must not be an operator */
  const word = () => {
    const t = tokens[at++];
    if (t === undefined || /^(\(|\)|&&|\|\||==|!=|=~|!|>|<)$/.test(t)) throw unread();
    return t;
  };
  const literal = (t: string) => (t.startsWith("'") ? t.slice(1, -1) : t === "true" ? true : t === "false" ? false : t);
  const or = (): boolean => {
    let v = and();
    while (tokens[at] === "||") (at++, (v = and() || v));
    return v;
  };
  const and = (): boolean => {
    let v = not();
    while (tokens[at] === "&&") (at++, (v = not() && v));
    return v;
  };
  const not = (): boolean => (tokens[at] === "!" ? (at++, !not()) : atom());
  const atom = (): boolean => {
    if (tokens[at] === "(") {
      at++;
      const v = or();
      if (tokens[at++] !== ")") throw unread();
      return v;
    }
    const key = word();
    const op = tokens[at];
    if (op === "==" || op === "!=") {
      at++;
      const same = context[key] === literal(word());
      return op === "==" ? same : !same;
    }
    if (op === "in") {
      at++;
      const list = context[word()];
      return Array.isArray(list) && list.includes(context[key]);
    }
    if (op === "=~") {
      at++;
      const regex = /^__re(\d+)__$/.exec(word());
      if (!regex) throw unread();
      return new RegExp(regexes[Number(regex[1])]).test(String(context[key] ?? ""));
    }
    if (op === ">" || op === "<") {
      at++;
      const number = Number(context[key]);
      const bound = Number(word());
      return op === ">" ? number > bound : number < bound;
    }
    return Boolean(context[key]);
  };
  const result = or();
  if (at !== tokens.length) throw unread();
  return result;
}

/** The entries with a command that a right-click would show: those whose `when` is true for `context` (or that have none), in menu order (group, then position). */
export function shownEntries<E extends MenuEntry>(menu: readonly E[], context: Record<string, unknown>): E[] {
  return menu
    .filter((e) => e.command && (e.when === undefined || evalWhen(e.when, context)))
    .sort((a, b) => (a.group ?? "").localeCompare(b.group ?? "", undefined, { numeric: true }));
}
