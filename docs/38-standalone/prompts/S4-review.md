# The prompt for the security review of S4

Paste it into a new session that did not write this code.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. **Review the security of V-NOC's local server. Change no file of the repository**, commit nothing, push nothing. This is our own product, and the review is asked for by its owner.

**What it is:** `vnoc ui` starts a Node server on `127.0.0.1` that shows a person's code in their browser. A later step will let them edit it there. Read `docs/38-standalone/03-the-server.md` first: §3 says who may connect, and what we know it does not stop. Do not report those again, but say so if one is worse than it is written.

**Read whole:** `ide/server/{guard,main,api,http,socket,home,projects,project,client}.ts`, `ide/server/editor/{files,pages,show}.ts`, `ide/launcher/*.ts`, `ide/shell/*`, `ide/wire.ts`. Then, as far as a message of a page reaches it, `host/{relay,window}.ts` and `host/commands/`. The branch is large: `/security-review` over all of it
would look mostly at moved code, so use its method on these files.

**Who attacks, and what they must not get**
1. **A website the person visits**, also one whose name points at 127.0.0.1, one that opens our address in a window or a frame, and one that sends a form.
2. **Another local server** on another port of 127.0.0.1 or `localhost`.
3. **The project itself**, cloned from a stranger: its file names, its symbolic links, its code, its docs, and an HTML doc with a script. It must not read a file outside the project, reach the key, trust the folder, or start a program.
4. **Another user of the same computer**: the files of the home folder and their modes, `server.json`, the ports.
They must not read code, not write anything, not get the token, the key or a ticket, not start a program, and not stop the server.

**Look also at:** a race between two requests (a ticket, taking over, closing, stopping); what a very large or very slow request does; what goes to the log and the terminal; what is taken from `server.json` after a crash, when another program has the port by then; how the browser is started on Windows (`cmd /c start`).

**Prove it.** A finding needs a request, a page or a file that shows it on a running server, or the exact lines when it cannot be shown. Try with `node ide/dist/vnoc.js ui <a copy of a small project> --no-open`, always with `VNOC_PROGRAMS=ide/.programs` and `VNOC_HOME` set to a new folder under `/tmp`, and `vnoc ui stop` at the end.
Never look for processes by the name `vnoc`: the owner's editor runs some. The disk has little room: no cargo, no install, and delete what you made under `/tmp`.

**Report**, worst first, for each finding: who can do it, what they get, the steps, the file and line, the smallest fix, and how sure you are. Then a list of what you tried that held. "Nothing found" for an attacker is a good answer. No style remarks.
