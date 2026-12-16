# Getting Started

This guide gets the application running on a Windows 11 machine. All commands are for PowerShell and run from the project root.

## Prerequisites

- A Rust toolchain, version 1.88 or later (the project uses edition 2024 and `if let` chains). Check it with `rustc --version`.
- The MSVC C++ build tools, because SQLite is compiled from source.
- Internet access in the browser. Bootstrap and MathJax are loaded from CDNs.

No database or Node.js installation is needed. Docker is only needed to [run the application in a container](#run-in-a-docker-container).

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
| `py_deck` | Python and data science | 690 |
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

All tests passed on December 16, 2026, with Rust 1.100.1.

## Run in a Docker container

This checks that the application works as it will on a hosting platform: compiled for Linux, with the databases built into the image. It is not needed for everyday development.

Docker Desktop must be running. A Rust toolchain is not required.

1. Build the image. The first build takes about two minutes. Later builds are faster if the Rust code has not changed.

   ```powershell
   docker build -t rust-flashcards .
   ```

2. Start a container with the deck of your choice:

   ```powershell
   docker run --rm --init --name flashcards -p 127.0.0.1:3000:8080 -e PORT=8080 -e DECK_ID=rust_deck -e DECK_DISPLAY_NAME="My Rust Deck" rust-flashcards
   ```

3. Open http://localhost:3000. The page must show 111 cards for `rust_deck`.

4. Press Ctrl+C to stop the container, or run `docker stop flashcards` in another terminal.

The image contains all the decks. To try another one, change `DECK_ID` and start a new container. There is no need to rebuild the image.

| Option | Purpose |
|---|---|
| `--rm` | Deletes the container when it stops |
| `--init` | Lets Ctrl+C stop the application |
| `-p 127.0.0.1:3000:8080` | Makes port 8080 of the container available on port 3000, from this computer only |
| `--cpus 0.1 --memory 512m` | Optional. Simulates a small free server |

After you edit cards or code, build the image again. Cards are read during the build, so restarting the container is not enough.

To delete the image:

```powershell
docker rmi rust-flashcards
```

## Troubleshooting

| Symptom | Solution |
|---|---|
| `os error 10013` at startup | The port is reserved by Windows. See [Change the port](#change-the-port). |
| New cards do not appear | Rebuild the deck with `-r`. |
| `target/` is missing from the project | Build output goes to the `target-dir` set in `.cargo/config.toml`, outside OneDrive. |
| `port is already allocated` when starting a container | Another program or container uses port 3000. Stop it, or replace 3000 in the `-p` option. |
| `failed to connect to the docker API` | Docker Desktop is not running. Start it and try again. |
