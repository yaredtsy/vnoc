import type { Doc } from "../editor.ts";

// The one rule about a file the core may write an ID line into (*Add Doc*, *Relink*, *Write ID*).

/** The `document` the core takes with such a request: the file as the person has it. */
export interface SentDocument {
  uri: string;
  version: number;
  text: string;
}

/**
 * Asks the core, with the node's open file (`undefined` for a folder, which has none: the core writes its `.vnoc-id` itself). When the ID was written it is in the editor's buffer now: the file is
 * saved so that the core's index sees it, unless the person had unsaved work of their own.
 */
export async function askWithDocument<T>(doc: Doc | undefined, ask: (document: SentDocument | undefined) => Promise<T>, wrote: (answer: T) => boolean): Promise<T> {
  const wasDirty = doc?.dirty ?? false;
  const answer = await ask(doc && { uri: doc.uri, version: doc.version, text: doc.text() });
  if (wrote(answer) && !wasDirty) await doc?.save();
  return answer;
}
