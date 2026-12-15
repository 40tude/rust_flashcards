# Getting Started

This guide gets the application running on a Windows 11 machine. All commands are for PowerShell and run from the project root.

## Prerequisites

- A Rust toolchain, version 1.85 or later (the project uses edition 2024). Check it with `rustc --version`.
- The MSVC C++ build tools, because SQLite is compiled from source.
- Internet access in the browser. Bootstrap and MathJax are loaded from CDNs.

No database, Node.js, or Docker installation is needed.

## Run a deck

If `.env` does not exist, create it first. It sets the port to 3000.

```powershell
Copy-Item .env.example .env
```

Then start the application:

```powershell
cargo run --release -- -d rust_deck -n "My Rust Deck"
```

Open http://localhost:3000 and press ENTER to start practicing. Press Ctrl+C in the terminal to stop the server.

| Deck ID | Content | Cards |
|---|---|---|
| `deck` | Small sample, loaded by default | 7 |
| `py_deck` | Python and data science | 703 |
| `rust_deck` | Rust | 111 |

The first run of a deck builds its database, for example `rust_deck.db`. This took about 2 seconds for `rust_deck` and 10 seconds for `py_deck` in a release build. Later runs reuse the file and start almost instantly.

## Change the port

The port is set by `PORT` in `.env`. Without a `.env` file, the application falls back to 8080.

The project uses 3000 because Windows can reserve blocks of ports for Hyper-V, WSL2, Docker, and Windows Sandbox. On December 15, 2026, one of these blocks covered ports 7981 to 8080 on the development machine. No program was using port 8080, but the application stopped with this error (shown here in English):

```text
Error: An attempt was made to access a socket in a way forbidden by its access permissions. (os error 10013)
```

The blocks can move when Windows restarts. If the error appears with port 3000, list the reserved ranges:

```powershell
netsh interface ipv4 show excludedportrange protocol=tcp
```

Then choose a port outside them, and set it in `.env`. To try a port once without editing the file, set it in the terminal, which takes priority over `.env`:

```powershell
$env:PORT='5555'; cargo run --release -- -d rust_deck
```

## Add or edit cards

1. Edit or add a `.md` file under `static/<deck_id>/md/`. Use this format:

   ```markdown
   Question : Category - Subcategory - What is ownership?

   Answer :

   Each value has exactly one owner.
   ```

2. Rebuild the database. Without `-r`, the application keeps the old cards.

   ```powershell
   cargo run --release -- -r rust_deck -d rust_deck -n "My Rust Deck"
   ```

Image-only cards are `.png` or `.webp` files under `static/<deck_id>/img/`. To create a deck, create a new directory under `static/` with an `md/` or `img/` subdirectory.

## Options

| Purpose | Command line | Environment variable | Default |
|---|---|---|---|
| Deck to load | `-d`, `--deck-id` | `DECK_ID` | `deck` |
| Title on the page | `-n`, `--deck-display-name` | `DECK_DISPLAY_NAME` | The deck ID |
| Delete the database first | `-r`, `--rebuild-deck-id` | None | Off |
| Port | None | `PORT` | `8080`, but `.env` sets `3000` |
| Log level | None | `RUST_LOG` | `info` |

The command line takes priority over environment variables. If `-d` is given without `-n`, the title is the deck ID.

## Run the tests

```powershell
cargo test
```

All 178 tests passed on December 15, 2026, with Rust 1.100.1.

## Troubleshooting

| Symptom | Solution |
|---|---|
| `os error 10013` at startup | The port is reserved by Windows. See [Change the port](#change-the-port). |
| The browser only shows `Failed to count filtered cards` | A keyword contained an accent, a hyphen, or a symbol. Open `/reset_session` to recover. |
| A category with `&` or an accent matches no cards | This is a known bug, described in [analysis.md](analysis.md). |
| New cards do not appear | Rebuild the deck with `-r`. |
| `target/` is missing from the project | Build output goes to the `target-dir` set in `.cargo/config.toml`, outside OneDrive. |
