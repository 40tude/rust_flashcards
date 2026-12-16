# Deploy on Render

This guide puts one deck online with the free plan of [Render](https://render.com). Render builds the `Dockerfile` of the repository each time `main` changes on GitHub and the tests pass.

Each deck needs its own service. The same image serves all the decks, and the `DECK_ID` variable selects the one to show.

On Render, a **service** is one running application, with its own address. A **project** is only a folder that groups services. Keep all the decks in the same project: one project, one service per deck.

## Before you start

- Check that the application works [in a Docker container](getting_started.md#run-in-a-docker-container).
- Push `main` to GitHub, including `Dockerfile` and `.dockerignore`.
- Create a Render account. No payment card was requested in December 2026. The workspace uses the Hobby plan, which is free.

## Create the service

1. Open https://dashboard.render.com, then select **New** and **Web Service**. If a deck is already online, start from [Deploy another deck](#deploy-another-deck) instead.
2. Connect your GitHub account, and give Render access to the `rust_flashcards` repository only. Select the repository.
3. Fill in the form:

   | Field | Value |
   |---|---|
   | Name | `rust-deck` |
   | Language | Docker |
   | Branch | `main` |
   | Region | Frankfurt (EU Central) |
   | Root Directory | Leave empty |
   | Compute | **$0 / month** (0.1 CPU, 512 MB RAM) |

4. Under **Environment Variables**, add:

   | Key | Value |
   |---|---|
   | `DECK_ID` | `rust_deck` |
   | `DECK_DISPLAY_NAME` | `My Rust Deck` |

   Do not add `PORT`. Render sets it, and the application reads it.

5. Start the deployment, and follow the build in the logs.

The region cannot be changed later. To move a service, create a new one.

## Deploy only if the tests pass

At each push to `main`, GitHub runs the tests and checks the code with Clippy, as described in `.github/workflows/ci.yml`. Render does not wait for the results by default, so change this setting for each service:

1. Open the service in the Render dashboard, then select **Settings**.
2. Set **Auto-Deploy** to **After CI Checks Pass**, then select **Save changes**.

   <img src="assets/ci_cd.webp" alt="Auto-Deploy setting in Render, set to After CI Checks Pass, with the Save changes button" width="700"/>

If a test fails or Clippy reports a warning, Render does not deploy, and the previous version stays online. To see the results, open the **Actions** tab of the repository on GitHub.

With this setting, Render also does not deploy when it finds no test result for a commit. If you remove the workflow, set **Auto-Deploy** back to **On Commit**.

## Check the result

Wait until the status is **Live**. The first deployment took 2 minutes and 19 seconds. The logs can stay silent during the last compilation step.

<img src="assets/render_deploy.webp" alt="Render page showing a successful deployment, its duration, and the startup logs of the application" width="700"/>

The warning `Failed to load .env: path not found` is normal. The settings come from the environment variables, not from a `.env` file.

The address is usually `https://<name>.onrender.com`. It is also shown at the end of the logs.

<img src="assets/py_deck_log.webp" alt="End of the Render logs, with the message Your service is live and the address of the application" width="700"/>

The home page must show 111 cards for `rust_deck`, or 690 for `py_deck`.

<img src="assets/render_card.webp" alt="A card of the Rust deck displayed by the online application" width="700"/>

<img src="assets/py_deck_running.webp" alt="A card of the Python deck with a highlighted code snippet, displayed by the online application" width="700"/>

| Deck | Address | Deployed |
|---|---|---|
| `rust_deck` | https://rust-deck.onrender.com | December 16, 2026 |
| `py_deck` | https://py-deck.onrender.com | December 16, 2026 |

The filters, cards, and images of both decks were checked online on that date. A card took about 0.1 seconds to load from France.

## Deploy another deck

Add a service to the existing project. Do not create a new project.

1. In the Render dashboard, open the project that contains the first deck (**My project** by default).
2. Under the list of services, select **+ New**, then **Web Service**.

   <img src="assets/py_deck_new.webp" alt="Project page in Render, with the rust-deck service and the New button below it" width="700"/>

3. Follow [Create the service](#create-the-service) from step 2, with the same repository. Change only the name and the environment variables:

   | Name | `DECK_ID` | `DECK_DISPLAY_NAME` | Cards |
   |---|---|---|---|
   | `py-deck` | `py_deck` | `Python Data Science` | 690 |
   | `sample-deck` | `deck` | `My Flashcards` | 7 |

   The name uses a hyphen, but `DECK_ID` uses an underscore, like the directory in `static/`.

   <img src="assets/py_deck_env.webp" alt="Environment variables of the py_deck service in the Render form" width="700"/>

4. Set [Auto-Deploy](#deploy-only-if-the-tests-pass) for the new service.

## Update a deck

Push to `main`. If the tests pass, Render builds and deploys the new version, including new cards. Every service connected to the repository is rebuilt.

## Limits of the free plan

| Limit | Effect |
|---|---|
| The service sleeps after 15 minutes without traffic | The next visit takes about one minute. Filters and the list of seen cards are lost. |
| 750 hours per month, shared by all services | Sleeping services do not use any hours. |
| 5 GB of outbound traffic per month | Without a payment card, the free services are suspended until the next month. |
| 500 build minutes per month | Without a payment card, new builds are disabled until the next month. |

As long as no payment card is added, Render cannot charge for extra usage. Current limits are listed in the [Render documentation](https://render.com/docs/free).

## Stop using a service

There is nothing to do between two periods of use, because the service goes to sleep on its own. To take it offline, suspend or delete it in its settings. It can be created again at any time from the repository.
