# Installation

This guide sets up Sumox Studios on your own machine. There are two ways:

- **[Option A: Docker Compose](#option-a-docker-compose)**: the whole stack in containers with one command. Best for trying it out.
- **[Option B: Local development](#option-b-local-development)**: run the frontend and backend directly, with hot reload. Best for working on the code.

To deploy to production, see [DEPLOYMENT.md](DEPLOYMENT.md).

## What gets installed

| Part | Technology | Local URL |
| --- | --- | --- |
| Website | Next.js (`frontend/`) | http://localhost:3000 |
| Public API | Rust + Axum (`backend/`) | http://localhost:8080 |
| Database | PostgreSQL (external in production; a local container for development) | internal |
| Cache and rate limits | Redis (optional) | internal |

The website gets all its data from the API, and the API gets project data from GitHub. Nothing is hardcoded.

## Get the code

```bash
git clone https://github.com/Sumox-Studios/website.git
```

```bash
cd website
```

## A GitHub token (recommended)

Without a token, GitHub allows only 60 requests per hour, which runs out quickly while developing. With one, it allows 5,000.

1. Go to **GitHub → Settings → Developer settings → Personal access tokens → Fine-grained tokens → Generate new token**.
2. Under **Repository access**, choose **Public repositories (read-only)**. No other permissions are needed.
3. Copy the token. You'll paste it into `GITHUB_TOKEN` below.

The token only ever lives in the backend. The API never returns it, and the website never sees it.

---

## Option A: Docker Compose

### Requirements

- [Docker](https://docs.docker.com/get-docker/) with Docker Compose v2 (`docker compose version` should work)

### 1. Create the `.env` file

```bash
cp .env.example .env
```

Open `.env` and set at least these:

```bash
IP_HASH_SALT=any-long-random-string
GITHUB_TOKEN=github_pat_your_token_here
```

Leave `DATABASE_URL` as it is: for local use, `docker-compose.local.yml` starts a PostgreSQL container and connects the API to it. In production the database is external (see [DEPLOYMENT.md](DEPLOYMENT.md)).

To generate random values:

```bash
openssl rand -hex 32
```

### 2. Start everything

```bash
docker compose -f docker-compose.yml -f docker-compose.local.yml up --build
```

The first build takes several minutes (the Rust compile is the slowest part). Later starts are fast. `docker-compose.local.yml` publishes ports 3000 and 8080, points the URLs at `localhost`, and adds a local PostgreSQL container; PostgreSQL and Redis stay internal.

The services start in order: PostgreSQL and Redis, then the API (which creates the database tables), then the website.

### 3. Open it

- Website: http://localhost:3000
- API: http://localhost:8080/v1/health

A healthy API answers with `"status": "healthy"` and both `database` and `redis` marked `up`.

### Stop or reset

Stop the stack (your data is kept):

```bash
docker compose -f docker-compose.yml -f docker-compose.local.yml down
```

Stop and delete the local database too:

```bash
docker compose -f docker-compose.yml -f docker-compose.local.yml down -v
```

---

## Option B: Local development

### Requirements

| Tool | Version | Check |
| --- | --- | --- |
| Node.js | 22 or newer | `node -v` |
| pnpm | 10 | `pnpm -v` (install with `corepack enable`) |
| Rust | latest stable | `cargo --version` (install from [rustup.rs](https://rustup.rs)) |
| PostgreSQL | 14 or newer | `psql --version` |
| Redis | 6 or newer, optional | `redis-cli ping` |

PostgreSQL is only needed for the contact form and usage statistics; without it, the API still serves all GitHub data. Without Redis, the API caches in memory instead.

If you don't want to install PostgreSQL and Redis, you can run just those two in Docker:

```bash
docker run -d --name sumox-postgres -e POSTGRES_USER=sumox -e POSTGRES_PASSWORD=sumox -e POSTGRES_DB=sumox -p 5432:5432 postgres:17-alpine
```

```bash
docker run -d --name sumox-redis -p 6379:6379 redis:7-alpine
```

### 1. Create the database

Skip this if you used the Docker commands above.

```bash
psql -U postgres -c "CREATE USER sumox WITH PASSWORD 'sumox';" -c "CREATE DATABASE sumox OWNER sumox;"
```

You don't need to create any tables. The API runs its migrations automatically every time it starts.

### 2. Configure the backend

Create `backend/.env`:

```bash
API_HOST=127.0.0.1
API_PORT=8080
API_BASE_URL=http://localhost:8080
SITE_URL=http://localhost:3000
GITHUB_ORG=Sumox-Studios
GITHUB_TOKEN=github_pat_your_token_here
DATABASE_URL=postgres://sumox:sumox@localhost:5432/sumox
REDIS_URL=redis://localhost:6379
CORS_ALLOWED_ORIGINS=http://localhost:3000
RATE_LIMIT_PER_MINUTE=600
IP_HASH_SALT=local-dev-salt
```

Leave out `REDIS_URL` if you don't run Redis, or `DATABASE_URL` if you don't run PostgreSQL. A higher rate limit is convenient while developing.

### 3. Start the backend

```bash
cd backend
```

```bash
cargo run
```

The first build downloads and compiles the dependencies, which takes a few minutes. When you see `Sumox Studios API listening`, check it in another terminal:

```bash
curl http://localhost:8080/v1/health
```

### 4. Configure the frontend

In a new terminal, from the repository root, create `frontend/.env.local`:

```bash
NEXT_PUBLIC_SITE_URL=http://localhost:3000
NEXT_PUBLIC_API_URL=http://localhost:8080
API_INTERNAL_URL=http://localhost:8080
```

### 5. Start the frontend

```bash
cd frontend
```

```bash
pnpm install
```

```bash
pnpm dev
```

Open http://localhost:3000. Pages load instantly and the GitHub data streams in a moment later.

---

## Check the installation

Run these from the repository root with the backend running.

| Check | Command | Expected |
| --- | --- | --- |
| API health | `curl localhost:8080/v1/health` | `"status": "healthy"` (or `"degraded"` without Redis or PostgreSQL) |
| GitHub data | `curl localhost:8080/v1/org` | The Sumox-Studios organization |
| GitHub quota | `curl localhost:8080/v1/status` | `"authenticated": true` when a token is set |
| Website | open http://localhost:3000/projects | The organization's repositories |
| Contact form | send a message at http://localhost:3000/contact | "Message sent" |

The API documentation and a live playground are at http://localhost:3000/docs/api.

## Run the tests and checks

Frontend:

```bash
cd frontend && pnpm lint && pnpm typecheck && pnpm build
```

Backend (no database or GitHub access needed; the tests use a mock GitHub server):

```bash
cd backend && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Optional extras

**Create an API key** with a higher rate limit (requires PostgreSQL). From `backend/`:

```bash
cargo run -- create-api-key "my-app" 600
```

With Docker Compose:

```bash
docker compose exec backend /usr/local/bin/sumox-api create-api-key "my-app" 600
```

The key is printed once. Send it in the `X-API-Key` header.

**Clear the GitHub cache** without waiting for it to expire: set `ADMIN_TOKEN` (at least 32 characters) in the backend environment, restart, then:

```bash
curl -X POST http://localhost:8080/v1/admin/cache/invalidate -H "Authorization: Bearer YOUR_ADMIN_TOKEN"
```

## All environment variables

Every variable, with a description, is listed in [`.env.example`](../.env.example). The ones that matter most:

| Variable | Used by | Purpose |
| --- | --- | --- |
| `NEXT_PUBLIC_API_URL` | frontend | API URL the browser calls (playground, contact form). Built into the bundle, so rebuild after changing it. |
| `NEXT_PUBLIC_SITE_URL` | frontend | Public website URL, used for SEO links. |
| `API_INTERNAL_URL` | frontend | API URL the Next.js server calls. |
| `GITHUB_TOKEN` | backend | Raises the GitHub quota to 5,000 requests per hour. |
| `DATABASE_URL` | backend | PostgreSQL connection. Required in production (external database); optional in development. |
| `REDIS_URL` | backend | Redis connection. Optional; falls back to memory. |
| `CORS_ALLOWED_ORIGINS` | backend | Origins allowed to submit the contact form. |
| `IP_HASH_SALT` | backend | Salt for hashing client IPs before storage. |

## Troubleshooting

**Website shows "Live GitHub data is temporarily unavailable".** The frontend can't reach the API, or the API can't reach GitHub. Check that the backend is running and that `API_INTERNAL_URL` points at it, then look at `curl localhost:8080/v1/status`.

**`UPSTREAM_RATE_LIMITED` errors.** GitHub's hourly quota ran out. Set `GITHUB_TOKEN` and restart the backend.

**Contact form says it is temporarily unavailable.** The API has no database. Set `DATABASE_URL` and restart; the log should say `database migrations applied`.

**Contact form fails with a network error in the browser.** The website's origin isn't in `CORS_ALLOWED_ORIGINS`. For local development it must be exactly `http://localhost:3000`.

**Changed `NEXT_PUBLIC_API_URL` but the browser still calls the old URL.** These values are built into the frontend. Restart `pnpm dev`, or rebuild with `--build` when using Docker.

**Port 3000 or 8080 already in use.** Stop the other process, or change `API_PORT` for the backend and use `pnpm dev -p 3001` for the frontend (then update the URLs and `CORS_ALLOWED_ORIGINS` to match).

**`/v1/health` shows Redis as `not_configured` although `REDIS_URL` is set.** Redis was not reachable when the API started, so it fell back to its in-memory cache. Start Redis, then restart the API.

**A value in `backend/.env` seems to be ignored.** Variables already set in your shell take precedence over `.env` files. Check with `echo $GITHUB_TOKEN` (or the variable in question) and `unset` it if needed.

**`cargo run` fails with `environment variable ... has an invalid value`.** A value in `backend/.env` is malformed, for example a non-numeric `API_PORT`. The message names the variable.
