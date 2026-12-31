# Security

Report a vulnerability privately: GitHub → Security → Report a vulnerability (private vulnerability reporting is on).
Please do not open a public issue. You get an answer within a week.

What V-NOC does on your machine: the extension starts the core, and the core one driver per language. They read the files of the folder you
open and write ID lines into the code you attach docs to. In Restricted Mode, the paths to those programs from workspace settings are ignored
(`vnoc.server.path`, `vnoc.drivers`, `vnoc.driver.path`).

For Rust, a call tree also runs `cargo` and `rustc` in the project, and those can run programs the folder names (a `rustc-wrapper` in
`.cargo/config.toml`, for example). For tours and `vnoc check --changed`, V-NOC runs `git`, and a folder's git settings can name programs
too (`core.fsmonitor`, a filter, a hook).

The extension does neither in Restricted Mode: there a tour has no offer to commit, is not pinned, and does not show the code of its
pinned commit. The `vnoc` command line counts the folder as trusted, because a person started it there: do not run `vnoc calls` or
`vnoc tour route` on Rust code you do not trust, and no `vnoc tour` command or `vnoc check --changed` in a folder whose git settings you
do not trust.
