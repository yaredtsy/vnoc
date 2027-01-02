# 38.05 npm

## 1. The packages

```
@v-noc/ide                    the launcher, the server, the shell, the pages. Command: vnoc
├── @v-noc/ide-darwin-arm64   vnoc and every vnoc-driver-*          about 22 MB to download (0.6.0's archives)
├── @v-noc/ide-darwin-x64
├── @v-noc/ide-linux-x64      libc: glibc
├── @v-noc/ide-linux-arm64    libc: glibc                           new: Docker on an M-series Mac, many cloud agents
└── @v-noc/ide-win32-x64
```

- The five are `optionalDependencies` of the first, each at **exactly** its version. Each says its `os` and `cpu`, so npm installs one.
- **No install script.** Some setups block them, and nothing here needs one.
- The Rust program finds its drivers beside itself, as it does today, so all of them go in one package.
- `engines: node >= 22`. The only other dependency is `@parcel/watcher`; the rest is bundled.
- `repository` names `yaredtsy/vnoc`: npm checks that it is the repository the build ran in.

`programs.ts` finds the package with `require.resolve("@v-noc/ide-<system>/package.json")`. If it is not there it says which builds exist, and that
`npm i` with `--omit=optional` leaves it out. `VNOC_PROGRAMS` names a folder with the programs instead: for development and tests.

**The command passes through.** For anything but `ui`, the launcher starts the Rust program with the same arguments and the same streams, and ends with its
code. That costs one start of Node for each command (measure it in S8). Agents that run many commands can use `install.sh`, which has no Node in it.

## 2. How they are made

`scripts/npm.mjs` compiles nothing. It takes what a release has already built:

```
vnoc-cli-<system>.tar.gz  (scripts/package.mjs, five systems)  ─┐
ide/dist/                 (pnpm --filter @vnoc/ide build)      ─┴─►  scripts/npm.mjs  ─►  npm/*.tgz, six files
```

It unpacks the programs from the archives, and not from a CI artifact's folder, because an artifact loses the mode that makes a file run. It writes each
`package.json`, adds `LICENSE` and `THIRD_PARTY_NOTICES.md`, and runs `npm pack`. `scripts/notices.mjs` learns the packages that `ide/` bundles.

`linux-arm64` is new in `package.mjs`, `package.yml` (an `ubuntu-22.04-arm` runner), `install.sh`, and the counts in `publish.yml`. The extension gets it for
free: a fifth VSIX.

## 3. The test before a release

`npm pack` files can be installed with no registry. On each of the five systems CI does what a person does:

1. `npm i -g` the two files, into an empty folder;
2. `vnoc --version` and `vnoc status --json` in a small project;
3. `vnoc ui --no-open`, then a WebSocket client asks for the structure and a call tree;
4. `vnoc ui stop`, and no process of ours is left.

## 4. Publishing

A job in **`publish.yml`** (npm ties its trust to that file's name, as the Marketplace does), after the same approval, with no stored secret: npm's trusted
publishing. The five programs' packages go first and `@v-noc/ide` last, so nobody can install a version whose programs are not there yet. A version that is
there already is skipped, so running a failed job again is safe.

**The first time is by hand,** because npm sets up trust only for a package that exists (docs.npmjs.com, read 2026-12-31):

| # | Who | What |
|---|---|---|
| 1 | the user | `npm login`, with two-factor on |
| 2 | the user, one command | publish the six names once as `0.0.1`, each with one line that says what it is |
| 3 | the user, one command | `npm trust github` for the six: this repository, `publish.yml`, the environment `release` |
| 4 | **within 2 days** | the first real release. npm drops a trust that has published nothing in 2 days |

So 2 and 3 are done on the day of the release, not before. The job needs npm 11.5.1 and Node 22.14 or newer. The pages of npm do not agree on some limits, so read
them again on that day.

## 5. One version

`extension/package.json`, `Cargo.toml` and `ide/package.json` always say the same version. The `check` job of `publish.yml` compares them.
