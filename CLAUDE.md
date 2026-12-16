# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Important Notes

- When modifying Rust code, always use the `ms-rust` skill first (mandatory)
- A push to `main` on GitHub redeploys every online deck if the tests and Clippy pass (see [Deployment](#deployment))

## Project Overview

A flashcard web application written in Rust, translated from a Python version. It serves cards written in Markdown or stored as images, with support for math formulas, code syntax highlighting, and full-text search. It uses the Axum web framework and SQLite with FTS5, and is hosted on Render.

Each running process serves one deck. The decks are the directories of `static/` that contain `md/` or `img/`: `deck` (default, small sample), `py_deck`, and `rust_deck`.

## Build and Run Commands

Commands are for PowerShell, from the project root. The port is 3000 when `.env` is a copy of `.env.example`, and 8080 without a `.env` file.

```powershell
# Build
cargo build
cargo build --release

# Run the default deck
cargo run

# Load a specific deck
cargo run -- --deck-id rust_deck --deck-display-name "My Rust Deck"
cargo run -- -d rust_deck -n "My Rust Deck"

# Rebuild the database of a deck, then load it (needed after editing cards)
cargo run -- --rebuild-deck-id rust_deck --deck-id rust_deck
cargo run -- -r rust_deck -d rust_deck

# Help and version
cargo run -- --help
cargo run -- --version

# Stop a running server
Stop-Process -Name rust-flashcards -Force
```

`-r` only deletes the database file. It does not select the deck to load, so pass `-d` with the same deck ID.

Build output goes to the `target-dir` set in `.cargo/config.toml`, outside OneDrive. There is no `target/` in the project.

## Testing

```powershell
cargo test                                  # All tests
cargo test -- --list                        # List the tests
cargo test --lib                            # Unit tests only
cargo test --test 'integration_*'           # Integration tests only
cargo test proptests                        # Property-based tests only
cargo test -- --nocapture --test-threads=1  # Sequential, with output

# Clippy, as in the CI: any warning is an error
cargo clippy --all-targets -- -D warnings

# More cases for the property-based tests
$env:PROPTEST_CASES='1000'; cargo test proptests
```

- **Unit tests** are in `#[cfg(test)]` modules in the source files. `config.rs`, `db/queries.rs`, and `content/images.rs` also contain property-based tests.
- **Integration tests** are in `tests/`: `integration_content_loading.rs` (files to database) and `integration_routes.rs` (HTTP routes).
- **Shared helpers** are in `tests/common/`.
- Tests that change environment variables must be marked `#[serial]`.

## Deployment

- **Host:** Render, free plan. Each deck is a separate web service built from the `Dockerfile`.
- **Online:** `rust_deck` at https://rust-deck.onrender.com and `py_deck` at https://py-deck.onrender.com
- **Deploy:** push `main` to GitHub. GitHub Actions runs the tests and Clippy (`.github/workflows/ci.yml`). If both pass, Render rebuilds every connected service.
- **Do not remove the workflow** without changing the Auto-Deploy setting of each service: Render deploys nothing if it finds no test result.
- **Configuration:** `DECK_ID` and `DECK_DISPLAY_NAME` are set on each service. Render sets `PORT`.
- **Image:** it contains every deck, with databases built in advance. `.dockerignore` lists the files left out of the build.
- **Sleep:** a service stops after 15 minutes without traffic, and takes about one minute to wake up. This is accepted.

See [docs/render.md](docs/render.md) to create or update a service, and [docs/getting_started.md](docs/getting_started.md#run-in-a-docker-container) to test the image locally.

## Architecture Overview

### Startup (src/main.rs)

1. Parse the command line.
2. Load `.env`, if present.
3. Resolve the configuration.
4. If `--rebuild-deck-id` is given, delete the database of that deck.
5. Open the connection pool and create the tables if needed.
6. If the database is empty, load `md/` then `img/`, and fill the full-text search table. If neither directory is usable, exit with an error.
7. Start the web server on `0.0.0.0`.

### Configuration

Priority: command line, then environment variables (including `.env`), then defaults.

| Setting | Command line | Environment variable | Default |
|---|---|---|---|
| Deck to load | `-d`, `--deck-id` | `DECK_ID` | `deck` |
| Title on the page | `-n`, `--deck-display-name` | `DECK_DISPLAY_NAME` | The deck ID |
| Database to delete first | `-r`, `--rebuild-deck-id` | None | None |
| Port | None | `PORT` | `8080` |
| Log level | None | `RUST_LOG` | `info` |

If `-d` is given without `-n`, the title is the deck ID, even if `DECK_DISPLAY_NAME` is set.

The database is `./<deck_id>.db`. `DATABASE_URL` overrides this path, but is ignored if it ends with `.db`.

### Directory Structure

```text
static/
    css/, js/, favicon.png    # Shared by all decks
    <deck_id>/
        md/                   # Markdown cards, scanned recursively
            assets/           # Images used in the cards (by convention)
        img/                  # Image-only cards (.png, .webp), scanned recursively
templates/                    # Askama templates
flashcards_staging/           # Cards in progress, not loaded by the application
docs/                         # Current documentation
assets/                       # Old plans and notes, kept as history: do not rely on them
```

A deck needs `md/`, `img/`, or both.

### Modules (src/)

| Module | Responsibility |
|---|---|
| `cli.rs` | Command-line options (clap) |
| `config.rs` | Configuration priority, database and content paths |
| `content/markdown.rs` | Finds and parses the cards, converts them to HTML, highlights code |
| `content/images.rs` | Creates one card per image |
| `db/connection.rs` | r2d2 connection pool |
| `db/schema.rs` | Table creation |
| `db/models.rs` | `Flashcard` and `FilterCriteria` |
| `db/queries.rs` | Inserts, full-text search, filtered queries |
| `routes/landing.rs` | Filter form and its submission |
| `routes/practice.rs` | Card display |
| `routes/debug.rs` | Session reset |
| `session/mod.rs` | `SessionData`: filters, seen cards, error message |

`lib.rs` exposes the modules to the integration tests.

### Routes and User Flow

| Route | Purpose |
|---|---|
| `GET /` | Filter form: keywords, categories, subcategories, images |
| `POST /apply_filters` | Saves the filters, clears the seen cards, redirects to `/practice` |
| `GET /practice` | Shows a random card that matches the filters and has not been seen |
| `GET /reset_session` | Clears the session |
| `/static/*` | Images, CSS, and JavaScript |

- When all matching cards have been seen, the list of seen cards is cleared and practice continues.
- If no card matches, `/practice` redirects to `/`, which shows an error message.
- If categories are selected without any subcategory, `/apply_filters` redirects to `/` with an error message.
- Sessions are in memory. They are lost when the server restarts or goes to sleep.

### Database

| Table | Content |
|---|---|
| `flashcards` | `id`, `category`, `subcategory`, `question_html`, `answer_html` |
| `flashcards_fts` | FTS5 copy of the cards, for keyword search |

`category` and `subcategory` are null for image-only cards, and for questions without a category. After inserting cards, call `db::queries::populate_fts_table()`, or the search will not find them.

## Card Format

```markdown
Question : Math - Algebra - What is 2+2?
Answer : 4

Question : What is the capital of France?
Answer : Paris
```

- `Question :` and `Answer :` must start a line. Case and the space before the colon do not matter.
- A card ends at the next `Question :`, so an answer can contain several paragraphs.
- The category and subcategory come from the question line, separated by ` - ` (with spaces). Use both or neither. Hyphens without spaces are allowed, as in `Machine-Learning`.
- HTML comments are removed before parsing.
- Image paths in cards start from the project root: `static/<deck_id>/md/assets/example.webp`.
