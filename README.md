# toolboxes

Two ad-hoc scripting toolboxes for AI coding agents (Claude Code and others)
on Windows with WSL2. Rust is the default; Python covers tasks where its
libraries are clearly better.

| File | Purpose |
|---|---|
| `SETUP.md` | Step-by-step setup for an agent: install, precompile, verify |
| `INSTRUCTIONS.md` | Rules to add to the agent's global instruction file |
| `rules/` | Rules shared by all agents, loaded from the checkout instead of copied |
| `Cargo.toml`, `Cargo.lock` | Rust toolbox: about 75 precompiled crates |
| `rs` | Wrapper that runs single-file Rust scripts against the toolbox |
| `src/lib.rs` | Library `tb`: precompiled wrappers for slow-to-compile calls (`tb::img`) |
| `src/bin/tb.rs` | Precompiled `tb` tool: JSON/YAML/TOML/CSV/Excel inspection and conversion, counting, directory sizes, watching the log of a background run |
| `.cargo/config.toml` | mold linker for faster builds |
| `python/requirements.txt` | Package list of the Python tool venv (Linux and Windows; Windows-only packages carry a platform marker) |
| `backup.sh` | Copies the Python list here, commits and pushes |

To set up a machine, give an agent this repository and ask it to follow
`SETUP.md`.

The repository is checked out as `~/.rust-tools` in WSL. Run
`./backup.sh "<conventional commit title>"` after changing either toolbox.
