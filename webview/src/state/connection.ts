// Whether the line to the host is up. Only the browser says so (`connection`, from its shell): the server of `vnoc ui` was stopped or ended. A page's drafts stay
// with it and can be typed in; nothing can be saved until the server is back, and the shell makes the pages anew then.

import { create } from "zustand";

import { on } from "../host.ts";
import { noticeFor } from "./draftRules.ts";
import { setDraftState, setNotice, useDrafts } from "./drafts.ts";

export const useConnection = create<{ away: boolean }>(() => ({ away: false }));

on("connection", ({ connected }) => {
  useConnection.setState({ away: !connected });
  if (connected) return;
  // a Save whose answer will not come: whether the file was written is not known here. Saved again later, a written one says so and writes nothing (§6)
  for (const d of Object.values(useDrafts.getState().drafts)) {
    if (d.state !== "saving") continue;
    setDraftState(d.key, "editing");
    setNotice(d.kind === "doc" ? d.path : d.card, noticeFor("error", "", "V-NOC stopped while it was saving. Save again when it is back."));
  }
});
