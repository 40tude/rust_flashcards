# Project Analysis

Date: December 15, 2026. Commit analyzed: `b5f916c`.

## Summary

The project is healthy. It builds without changes on Rust 1.100.1, all 178 tests pass, and all three decks load and serve cards. The only obstacle to running it locally was port 8080, which Windows had reserved on the development machine. The project now uses port 3000 (see [getting_started.md](getting_started.md)).

The application is also easy to host: it is one binary of about 4.5 MB with no external database, and it used about 9 MB of memory when tested on Windows.

## How it works

1. `src/main.rs` reads the command line, then `.env`, then resolves the configuration.
2. It opens `./<deck_id>.db`, a SQLite database.
3. If the database is empty, it converts the Markdown and image files of the deck into HTML cards and fills a full-text search table.
4. It serves the pages with Axum on `0.0.0.0` and the configured port.

| Route | Purpose |
|---|---|
| `GET /` | Filter form |
| `POST /apply_filters` | Saves the filters in the session, then redirects |
| `GET /practice` | Shows a random card not yet seen |
| `GET /reset_session` | Clears the session |
| `/static/*` | Images, CSS, and JavaScript |

| Module | Responsibility |
|---|---|
| `cli.rs`, `config.rs` | Options and configuration |
| `content/` | Markdown and image loading, syntax highlighting |
| `db/` | Schema, connection pool, and queries |
| `routes/` | Page handlers |
| `session/` | Filters and list of seen cards |

## What matters for hosting

- **The data can be rebuilt.** The database is generated from files in the repository, and nothing the user does is written to it. No persistent disk is needed.
- **Sessions are in memory.** Filters and seen cards are lost whenever the server restarts or goes to sleep. This was already the case on Heroku.
- **One process serves one deck.** Each online deck needs its own service, as on Heroku.
- **The first start is slow because of CPU work.** `markdown_to_html` reloads all the syntax definitions twice per card. Building the database took 10 seconds for `py_deck` on the development machine and would take much longer on a small shared CPU. The migration plan avoids this by building the databases into the image.
- **`.cargo/config.toml` is specific to the development machine.** It sets a Windows output path and `target-cpu=native`. It must not be used in a container build, because the binary could then fail on a different CPU.

## Problems found

| Priority | Problem | Evidence |
|---|---|---|
| High | Keywords with an accent, a hyphen, or a symbol break the home page until the session is reset | `catégorie`, `scikit-learn`, and `C++` all return `Failed to count filtered cards` |
| High | Categories with `&` or an accent match no cards | Filtering on `Cargo & Tooling` returns 0 cards |
| Medium | Image links in `py_deck` still point to the old `static/deck/` directory | 14 distinct broken paths, including the book covers |
| Low | Two book covers are neither committed nor used by any card | `clean_archi.webp` and `pragmatic_prog.webp` in `rust_deck` |
| Low | `CLAUDE.md` is out of date | It lists options such as `--deck` and `--rebuild-deck`, which are now `--deck-id` and `--rebuild-deck-id` |
| Low | Errors are returned with HTTP status 200 | Seen with the keyword error above |

The first two problems have related causes:

- `apply_filters` in `src/routes/landing.rs` decodes form data by replacing `+` with a space, and ignores sequences such as `%26`. A real URL decoder is needed, for example the `form_urlencoded` crate.
- `src/db/queries.rs` passes keywords directly to SQLite FTS5, which treats hyphens and symbols as query syntax. Each keyword should be wrapped in double quotes, with any embedded double quote doubled.

Both fixes are needed: decoding alone would not repair `scikit-learn`.

None of these problems prevents a deployment.
