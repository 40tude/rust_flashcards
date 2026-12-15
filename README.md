# Rust Flashcards

A web-based flashcard application with full-text search and multi-deck support, built with Rust.

## Features

- **Markdown-based flashcards** with support for images, math formulas, and code syntax highlighting
- **Full-text search** using SQLite FTS5
- **Multi-deck support** with CLI arguments and environment variables
- **Category and subcategory filtering**
- **Image-only flashcards** support
- **Session-based practice** with spaced repetition (avoids recently seen cards)
- **Responsive design** with Bootstrap
- **Heroku deployment ready**



## Quick Start

### Clone

```powershell
git clone https://github.com/40tude/rust_flashcards
cd rust_flashcards

```
### Rename `.env.example` to `.env`
* Save the `.env` file

### Run
```powershell
cargo run
```
* Open at http://localhost:3000 (to use another port, see [Change the port](docs/getting_started.md#change-the-port))
* Press ENTER


<div align="center">
<img src="./assets/img00.webp" alt="" width="600" loading="lazy"/><br/>
<!-- <span>Optional comment</span> -->
</div>






## CLI Arguments

```bash
# Run with default deck
cargo run

# Help
cargo run -- --help

# Rebuild and load specific deck
cargo run -- --rebuild-deck-id deck --deck-id deck
cargo run -- -r deck -d deck

# Load deck with custom display name
cargo run -- --deck-id py_deck --deck-display-name "My Python Deck"
cargo run -- -d py_deck -n "My Python Deck"

# Release version and short form
cargo run --release -- -r rust_deck -d rust_deck -n "My Rust Deck"
```


### Priority Rules

Configuration priority (highest to lowest):
1. CLI arguments (`--deck-id`, `--deck-display-name`)
2. Environment variables (`DECK_DISPLAY_NAME`)
3. Default values (`deck`, uses deck_id as display name)

**Note:** When `--deck-id` is provided without `--deck-display-name`, the display name defaults to the deck ID, **not** the environment variable but the value of `--deck-id`



## Directory Structure
* Decks are located under static/

```
.
├── static/
│   ├── deck/          # Default deck
│   │   ├── md/        # Markdown flashcards
│   │   └── img/       # Images (PNG/WebP)
│   ├── rust_deck/     # Example: Rust deck
│   │   ├── md/
│   │   └── img/
│   ├── css/           # Shared CSS
│   ├── js/            # Shared JavaScript
│   └── favicon.png    # Shared favicon
├── templates/         # HTML templates (Askama)
├── src/              # Rust source code
└── .env              # Environment configuration
```

## Cards Format
* Decks are made of cards
* Cards can be either markdown files or images

### Images: my_deck/img/
* The `img/` directory is optional
* If `img/` exists, it and its subdirectories are scanned to search for images.
* Images are in `.png` or `.webp` format
* We recommend `.webp` and width=600px

### Markdown: my_deck/md
* The `md/` directory is optional
* If `md/` exists, it and its subdirectories are scanned to search for markdown files.
* Files use markdown format so they can include images, math formulas...

```markdown
<!--
############################################################
##
############################################################
-->
Question : Category - Subcategory - Do you believe in life after love?

Answer  :

## May be
Blablabla...

## Insert maths
<!-- ## Mathjax is supported -->
$V = \frac{d}{t} = \frac{D}{\frac{D}{2\cdot40} + \frac{D}{2\cdot60}} = \frac{2}{\frac{1}{40} + \frac{1}{60}}$

## Insert images
* `.png` or `.webp`
* We recommend to store the embedded images closed to the `.md` file or in a dedicated directory
* Target the images as if you are at the root of the project.
    * Below, in the deck `my_deck`, a directory `md/assets/` host the images.

<p align="center">
<img src="static/my_deck/md/assets/kitten.png" alt="harmonic" width="600"/>
</p>


```










## Heroku Deployment

### Deploy the default deck

**1. Setup Heroku**
* Create a free account on [Heroku](https://www.heroku.com/)
* Install [Heroku CLI](https://devcenter.heroku.com/articles/heroku-cli).
* Z! IMPORTANT
    * Heroku does not allow "_" in project names, use "-" instead.

**2. Deploy the deck**
Go into the project directory
* Optionally open the project with VSCode

```powershell
heroku create rust-flashcards --buildpack emk/rust # # Create Heroku app `rust-flashcards` with Rust buildpack
git remote -v # Check the 2 lines heroku  https://git.heroku.com/rust-flashcards.git (fetch and push)
heroku auth:token # Copy the generated token

# Set environment variables
heroku config:set DECK_DISPLAY_NAME="My Flashcards"

git push heroku main # When the dialog box popup, enter ANY name and paste the token.

# Open the URL displayed (https://rust-flashcards-XXXX.herokuapp.com/)
```


### Multi-Deck Deployment

```powershell
heroku create py-deck42 --buildpack emk/rust # # Create Heroku app `py-deck42` with Rust buildpack
# Keep aside : https://py-deck42-1885ac61ad10.herokuapp.com/ | https://git.heroku.com/py-deck42.git

# Set environment variables
heroku config:set DECK_ID=py_deck DECK_DISPLAY_NAME="Python Data Science" -a py-deck42

git remote add py-deck42 https://git.heroku.com/py-deck42.git
git remote -v # Check the 2 lines https://git.heroku.com/py-deck42.git (fetch and push)
heroku auth:token
git push py-deck42 main

# Open the URL displayed (https://py-deck42-1885ac61ad10.herokuapp.com/)
```

Below this is how the checklist to deploy the Rust Deck on Heroku

```powershell
heroku create rust-deck --buildpack emk/rust # https://rust-deck-befcc06ba7fa.herokuapp.com/ | https://git.heroku.com/rust-deck.git
heroku config:set DECK_ID=rust_deck DECK_DISPLAY_NAME="My Rust Deck" -a rust-deck

git remote add rust-deck https://git.heroku.com/rust-deck.git
git remote -v
heroku auth:token
git push rust-deck main

# Open the URL: https://rust-deck-befcc06ba7fa.herokuapp.com/
```






## Development

### Build

```bash
# Debug build
cargo build

# Release build (optimized for size)
cargo build --release
```

### Database Management

```bash
# Rebuild database (deletes and recreates)
cargo run -- --rebuild-deck-id deck

# The database is auto-created from content files on first run
# Subsequent runs reuse the existing database for fast startup
```

### Code Statistics

```powershell
tokei --compact --exclude assets --exclude static --exclude flashcards_staging
```

Last update: 2025-12-09

```
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
 Language              Files        Lines         Code     Comments       Blanks
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
 HTML                      3          181          161            8           12
 Markdown                  2          358            0          241          117
 Rust                     21         4719         3539          356          824
 Plain Text                1            7            0            7            0
 TOML                      1           84           44           20           20
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
 Total                    28         5872         3793         1002         1077
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
```

## Technology Stack

- **Web Framework:** Axum 0.7
- **Database:** SQLite with FTS5 (full-text search)
- **Templates:** Askama
- **Markdown:** pulldown-cmark
- **Syntax Highlighting:** syntect
- **Session Management:** tower-sessions
- **CLI:** clap

## License

MIT License - see [LICENSE](LICENSE) file for details.


## Contributing
This project is developed for personal and educational purposes. Feel free to explore and use it to enhance your own learning.

Given the nature of the project, external contributions are not actively sought nor encouraged. However, constructive feedback aimed at improving the project (in terms of speed, accuracy, comprehensiveness, etc.) is welcome. Please note that this project is being created as a hobby and is unlikely to be maintained once my initial goal has been achieved.