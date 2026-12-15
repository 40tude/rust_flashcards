# Migration Plan: Replacing Heroku

Prices and limits were read on the providers' official pages on December 15, 2026. Free plans change often, so check them again before creating an account.

## Recommendation

Use **Railway**, and keep **Render** as the fallback. Both can build the same `Dockerfile`, so changing provider later means recreating the services, not changing the application.

Railway is the closest to the Heroku workflow: a command-line tool, one command to deploy, environment variables per service, and live logs. Its free plan allows three services, which is exactly the number of decks.

## Options compared

| Provider | Free offer | Card required | Sleep | Verdict |
|---|---|---|---|---|
| [Railway](https://docs.railway.com/pricing/free-trial) | $5 of usage per month, 1 project, 3 services, 0.5 GB of RAM each | No | After 5 to 10 minutes without outbound traffic | First choice |
| [Render](https://render.com/docs/free) | 750 hours per month, 512 MB of RAM, 0.1 CPU, 5 GB of outbound traffic | Not stated as required | After 15 minutes, then about one minute to wake | Fallback |
| [Google Cloud Run](https://cloud.google.com/run/pricing) | 180,000 vCPU-seconds and 2 million requests per month | Billing account expected, to be confirmed | Scales to zero | More setup than Heroku |
| [Northflank](https://northflank.com/pricing) | 2 services | Yes | Never | Good if always-on matters more than avoiding a card |
| [Fly.io](https://docs.fly.io/about/pricing) | $5 of usage per month, up to 3 machines | Yes | Optional | Possible, but requires a card |
| [Koyeb](https://www.koyeb.com/docs/reference/instances) | 1 instance according to the documentation | Not stated | After 1 hour | The pricing page no longer lists the free instance |
| [Hugging Face Spaces](https://huggingface.co/docs/hub/en/spaces-overview) | None for Docker | Paid plan | Not applicable | Ruled out |
| [Heroku](https://www.heroku.com/pricing/) | None, Eco plan at $5 per month | Yes | After 30 minutes | The paid way back, with no migration |

### Limits to accept on Railway

- The first request after a sleep can be slow or return a 502 error. Reloading the page is then enough.
- The free plan does not let you choose the region, so the server may be far from Europe.
- Custom domains are not available for this type of service. The address ends in `.up.railway.app`.
- When the $5 runs out, the services stop until the next billing cycle, and nothing is billed. This is unlikely here: memory costs $10 per GB per month, so three services using 50 MB each, all month long, would cost about $1.50 plus a little CPU.

### When to prefer Render

Choose Render to pick a European region (Frankfurt is listed, although the documentation does not confirm it for free instances), or to avoid a usage credit. The price is a wait of about one minute after each period of inactivity.

## Step 1: Prepare the repository

Create a file named `Dockerfile`, with a capital D, at the project root:

```dockerfile
FROM rust:1-trixie AS builder
WORKDIR /app

# Copy only what the build needs. Leave out .cargo/config.toml, which is
# specific to the Windows development machine, and .env.
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY templates ./templates
RUN cargo build --release --locked

# Build one database per deck, so that the server starts immediately.
COPY static ./static
RUN set -eu; \
    for d in static/*/; do \
      id=$(basename "$d"); \
      [ -d "static/$id/md" ] || [ -d "static/$id/img" ] || continue; \
      PORT=3000 DECK_ID="$id" ./target/release/rust-flashcards & pid=$!; \
      curl -sf --retry 120 --retry-delay 1 --retry-connrefused -o /dev/null http://127.0.0.1:3000/; \
      kill "$pid"; wait "$pid" || true; \
    done

FROM debian:trixie-slim
WORKDIR /app
COPY --from=builder /app/target/release/rust-flashcards ./
COPY --from=builder /app/*.db ./
COPY --from=builder /app/static ./static
CMD ["./rust-flashcards"]
```

Create a `.dockerignore` file next to it:

```text
.git
.env
.cargo
*.db
assets
flashcards_staging
target
tests
```

The image contains every deck, and the `DECK_ID` variable selects the one to serve.

**Validation status:** the build from these files only, and the database loop, were tested on Windows. The Docker image itself has not been built yet, because Docker Desktop was not running. Test it before deploying:

```powershell
docker build -t rust-flashcards .
docker run --rm -p 3000:8080 -e PORT=8080 -e DECK_ID=rust_deck -e DECK_DISPLAY_NAME="My Rust Deck" rust-flashcards
```

The step is complete when http://localhost:3000 shows 111 cards. Then commit both files.

## Step 2: Deploy the first deck on Railway

Create an account on https://railway.com, then install the tool and sign in:

```powershell
npm i -g @railway/cli
railway login
```

Create the project and its first service:

```powershell
railway init
railway add --service rust-deck
railway link
```

Select the `rust-deck` service when `railway link` asks for it. Then configure and deploy:

```powershell
railway variable set DECK_ID=rust_deck
railway variable set "DECK_DISPLAY_NAME=My Rust Deck"
railway variable set PORT=8080
railway up
railway domain
railway logs
```

If asked for a port when creating the domain, enter 8080. These commands were not run, and `railway add --service` was not checked against the current documentation. Use `railway add --help` if it is refused, or create the service in the web dashboard.

The step is complete when the address shows 111 cards, and the page still works after 15 minutes of inactivity.

## Step 3: Deploy the other decks

Repeat step 2 in the same project, from `railway add`, with these values:

| Service | `DECK_ID` | `DECK_DISPLAY_NAME` |
|---|---|---|
| `py-deck` | `py_deck` | `Python Data Science` |
| `sample-deck` (optional) | `deck` | `My Flashcards` |

## Step 4: Deploy on each push (optional)

Connect each service to the GitHub repository in its Railway settings, with `main` as the branch. A `git push` to GitHub then replaces `git push heroku main`.

## Step 5: Remove Heroku

Do this only once the new addresses work:

```powershell
git remote remove heroku
git remote remove py-deck42
git remote remove rust-deck
```

Delete `Procfile` and `.slugignore`, then update the deployment sections of `README.md` and `CLAUDE.md`.

## Fallback: Render

1. Complete step 1, then push to GitHub.
2. On https://render.com, create a web service from the repository. Choose the Docker runtime, the free instance type, and the Frankfurt region if it is offered.
3. Set `DECK_ID` and `DECK_DISPLAY_NAME`. Do not set `PORT`: Render provides it, and the application reads it.
4. Repeat for each deck. The 750 free hours are shared by all services, but sleeping services do not use any.

Without a card on file, Render suspends the free services for the rest of the month if the traffic allowance is exceeded.

## Recommended order

1. Run the application locally by following [getting_started.md](getting_started.md).
2. Create and test the Docker image.
3. Deploy `rust_deck`, then use it for a few days.
4. Deploy `py_deck`, then remove Heroku.
5. Fix the two filter bugs described in [analysis.md](analysis.md). They are independent of the migration.
