import type { CoreLink } from "./core.ts";
import type { Editor } from "./editor.ts";

// A window that has ended says nothing. VS Code's process ends with its window, but a server goes on with other projects open, and a timer or an answer of the
// window that went would still arrive. So everything a window says goes through these two: what the pages and the person are told, and what the core is asked.

const over = () => new Error("the window has ended");

/** `editor` until the window ends: then no event, no question and nothing in the log, and a button pressed after it is nobody's answer. */
export function editorUntil(editor: Editor, ended: () => boolean): Editor {
  return {
    get folder() {
      return editor.folder;
    },
    store: editor.store,
    files: editor.files,
    show: editor.show,
    dialogs: {
      say: async (level, text, buttons) => {
        if (ended()) return undefined;
        const answer = await editor.dialogs.say(level, text, buttons);
        return ended() ? undefined : answer;
      },
      progress: (title, run) => editor.dialogs.progress(title, run),
      confirm: async (text, buttons, detail, warn) => {
        if (ended()) return undefined;
        const answer = await editor.dialogs.confirm(text, buttons, detail, warn);
        return ended() ? undefined : answer;
      },
      pick: async (items, options) => {
        if (ended()) return undefined;
        const picked = await editor.dialogs.pick(items, options);
        return ended() ? undefined : picked;
      },
      input: async (options) => {
        if (ended()) return undefined;
        const typed = await editor.dialogs.input(options);
        return ended() ? undefined : typed;
      },
    },
    pages: {
      emit: (name, data) => {
        if (!ended()) editor.pages.emit(name, data);
      },
      open: (page, how) => editor.pages.open(page, how),
      openDocs: (node, doc) => editor.pages.openDocs(node, doc),
      openSidebar: () => editor.pages.openSidebar(),
      showSidebar: () => editor.pages.showSidebar(),
      isOpen: (page) => editor.pages.isOpen(page),
      isRunning: (page) => editor.pages.isRunning(page),
      isVisible: (page) => editor.pages.isVisible(page),
    },
    setKey: (key, value) => editor.setKey(key, value),
    log: (line) => {
      if (!ended()) editor.log(line);
    },
    treeClick: () => editor.treeClick(),
    copy: (text) => editor.copy(text),
    tourStatus: (text) => editor.tourStatus(text),
    untrusted: (message) => {
      if (!ended()) editor.untrusted(message);
    },
    coreStopped: (reason, restart) => {
      if (!ended()) editor.coreStopped(reason, restart);
    },
  };
}

/** `link` until the window ends: then nothing is asked, an answer that comes later fails, and what the core says is not heard. */
export function linkUntil(link: CoreLink, ended: () => boolean): CoreLink {
  return {
    start: () => link.start(),
    request: async <T>(method: string, params?: object, signal?: AbortSignal) => {
      if (ended()) throw over();
      let answer: T;
      try {
        answer = await link.request<T>(method, params, signal);
      } catch (e) {
        throw ended() ? over() : e;
      }
      if (ended()) throw over();
      return answer;
    },
    notify: (method, params) => (ended() ? Promise.resolve() : link.notify(method, params)),
    on: (method, run) =>
      link.on(method, (params) => {
        if (!ended()) run(params);
      }),
    onRunning: (run) =>
      link.onRunning(() => {
        if (!ended()) run();
      }),
    onStopped: (run) =>
      link.onStopped((reason) => {
        if (!ended()) run(reason);
      }),
    version: () => link.version(),
    canRestart: () => link.canRestart(),
    // the button of "the core stopped", pressed late, starts no core for a window that is gone
    restart: () => (ended() ? Promise.resolve() : link.restart()),
    stop: () => link.stop(),
  };
}
