import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as net from "node:net";
import { test } from "node:test";

import { isStranger, ownerOf } from "../server/peer.ts";

// Whose the other end of a connection is, from the text of `/proc/net/tcp` and `tcp6` (docs/38-standalone/03-the-server.md §3). The texts are made here,
// so these run everywhere; one test asks a real connection, on Linux only.

const HEAD = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n";
/** 127.0.0.1, as a little-endian machine writes it, alone and in an IPv6 socket */
const V4 = "0100007F";
const V6 = "0000000000000000FFFF00000100007F";
const row = (local: string, remote: string, uid: number, inode = 4242, state = "01") => `   0: ${local} ${remote} ${state} 00000000:00000000 00:00000000 00000000 ${String(uid).padStart(5)}        0 ${inode} 1 0000000000000000 20 4 30 10 -1\n`;

/** our port 4870 (0x1306), the client's 51000 (0xC738) */
const client = { address: "127.0.0.1", port: 51000 };
const server = { address: "127.0.0.1", port: 4870 };
const theirs = (ip: string) => [`${ip}:C738`, `${ip}:1306`] as const;
/** the server's own end of the same connection, which is in the table too */
const ours = row(`${V4}:1306`, `${V4}:C738`, 1000);
const listening = row(`${V4}:1306`, "00000000:0000", 1000, 4000, "0A");

test("the owner of the client's socket, in either table", () => {
  assert.equal(ownerOf(HEAD + listening + ours + row(...theirs(V4), 1001), HEAD, client, server), 1001);
  assert.equal(ownerOf(HEAD + ours, HEAD + row(...theirs(V6), 1002), client, server), 1002, "a client may use ::ffff:127.0.0.1");
  assert.equal(ownerOf(HEAD + row(...theirs(V4), 0), "", client, server), 0);
});

test("only the row of this connection says it", () => {
  const others = [
    row(`${V4}:C739`, `${V4}:1306`, 7), // another port of theirs
    row(`${V4}:C738`, `${V4}:1307`, 7), // to another port
    row(`${V4}:C738`, "0101A8C0:1306", 7), // to another computer's 4870
    row("0101A8C0:C738", `${V4}:1306`, 7),
  ];
  assert.equal(ownerOf(HEAD + ours + listening + others.join(""), HEAD, client, server), undefined);
});

test("a socket that its program has closed says nothing of whose it was", () => {
  // the kernel writes user 0 and inode 0 for one in TIME_WAIT, and for one that no program holds
  assert.equal(ownerOf(HEAD + row(...theirs(V4), 0, 0, "06"), HEAD, client, server), "closed");
});

test("this person's socket, root's, and one that is in no table pass; another user's does not", () => {
  const socket = { remoteAddress: client.address, remotePort: client.port, localAddress: server.address, localPort: server.port } as net.Socket;
  const asked = (tcp: string, platform: NodeJS.Platform = "linux") => isStranger(socket, { platform, uid: 1000, read: (file) => (file === "/proc/net/tcp" ? HEAD + tcp : HEAD) });
  assert.equal(asked(row(...theirs(V4), 1000)), false);
  assert.equal(asked(row(...theirs(V4), 0)), false, "root: the way from Windows into WSL");
  assert.equal(asked(""), false, "from outside this system");
  assert.equal(asked(row(...theirs(V4), 1001)), true);
  assert.equal(asked(row(...theirs(V4), 0, 0, "06")), true, "closed");
  assert.equal(asked(row(...theirs(V4), 1001), "darwin"), false, "only Linux has the tables");
  assert.equal(isStranger({} as net.Socket, { platform: "linux", uid: 1000, read: () => HEAD }), true, "a connection that is over has no addresses");
});

test("a real connection of this person is found in the tables", { skip: process.platform !== "linux" && "/proc/net/tcp is Linux's" }, async (t) => {
  const accepted: net.Socket[] = [];
  const listener = net.createServer((socket) => accepted.push(socket));
  await new Promise<void>((resolve) => listener.listen(0, "127.0.0.1", resolve));
  t.after(() => void listener.close());
  const { port } = listener.address() as net.AddressInfo;
  // over IPv4, and from an IPv6 socket
  for (const host of ["127.0.0.1", "::ffff:127.0.0.1"]) {
    const connected = net.connect({ host, port });
    t.after(() => void connected.destroy());
    await new Promise<void>((resolve, reject) => connected.once("connect", resolve).once("error", reject));
    while (accepted.length === 0) await new Promise((resolve) => setTimeout(resolve, 5));
    const socket = accepted.pop()!;
    t.after(() => void socket.destroy());
    const owner = ownerOf(fs.readFileSync("/proc/net/tcp", "utf8"), fs.readFileSync("/proc/net/tcp6", "utf8"), { address: socket.remoteAddress!, port: socket.remotePort! }, { address: socket.localAddress!, port: socket.localPort! });
    assert.equal(owner, process.getuid!(), host);
    assert.equal(isStranger(socket), false, host);
  }
});
