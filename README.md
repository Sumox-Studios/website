# Sumox Studios

Website and public API of [Sumox Studios](https://www.sumox.net), an independent development studio building software, tools, and digital experiences.

- **Website:** https://www.sumox.net (Next.js, `frontend/`; `sumox.net` redirects there)
- **Public API:** https://api.sumox.net (Rust + Axum, `backend/`)
- **GitHub:** https://github.com/Sumox-Studios

All project and statistics data on the website is loaded live from GitHub through the API. Nothing is hardcoded.

## Repository layout

```
.
├── frontend/            Next.js 16 (App Router), React 19, TypeScript, Tailwind CSS v4, shadcn/ui
├── backend/             Rust API: Axum, Tokio, SQLx, Reqwest, Redis
│   ├── src/             config, errors, state, models, routes, services, middleware
│   ├── migrations/      SQLx migrations (applied automatically at startup)
│   ├── openapi/         OpenAPI 3.1 specification (+ generator script)
│   └── tests/           HTTP integration tests against a mock GitHub server
├── docker-compose.yml        Production stack: frontend, backend, Redis (PostgreSQL is external)
├── docker-compose.local.yml  Local overrides (ports 3000/8080, localhost URLs, local PostgreSQL)
├── .env.example              All environment variables
└── docs/
    ├── INSTALLATION.md       Installation and local setup
    └── DEPLOYMENT.md         Dokploy deployment guide
```

## Website

| Route | Description |
| --- | --- |
| `/` | Hero with the live GitHub organization card, featured projects, GitHub statistics, technology, about, API intro, GitHub CTA |
| `/projects` | Repository explorer: search, language filter, sorting, pagination (URL-driven) |
| `/projects/[name]` | Repository details: stats, README, latest release, languages, license, dates |
| `/about` | Studio, mission, development philosophy, technologies |
| `/contact` | Contact form (client + server validation, honeypot, rate limit, stored in PostgreSQL) |
| `/docs/api` | API documentation and live playground |
| `/docs/api/reference` | Interactive Swagger UI reference generated from the OpenAPI spec |

The frontend never calls GitHub and holds no credentials: server components call the API over the internal network (`API_INTERNAL_URL`), and the browser calls the public API (`NEXT_PUBLIC_API_URL`) for the playground and contact form.

## Public API

Base URL: `https://api.sumox.net` (configurable via `API_BASE_URL`). No authentication required.

| Method | Path | Description |
| --- | --- | --- |
| GET | `/v1/org` | Organization information |
| GET | `/v1/org/stats` | Aggregated statistics (repos, stars, forks, languages, topics, recent updates) |
| GET | `/v1/repos` | Repositories: `page`, `per_page`, `sort`, `direction`, `language`, `search`, `include_forks`, `include_archived` |
| GET | `/v1/repos/{name}` | Repository details |
| GET | `/v1/repos/{name}/stats` | Repository statistics |
| GET | `/v1/repos/{name}/readme` | README content |
| GET | `/v1/repos/{name}/releases` | Published releases |
| GET | `/v1/repos/{name}/languages` | Language breakdown |
| GET | `/v1/status` | Operational status |
| GET | `/v1/health` | Health of the API and its dependencies |
| GET | `/v1/version` | Version information |
| GET | `/v1/openapi.json` | OpenAPI 3.1 specification |
| POST | `/v1/contact` | Contact form submission |

Operational (not part of the public docs):

- `POST /v1/admin/cache/invalidate` with `Authorization: Bearer $ADMIN_TOKEN` clears cached GitHub data.
- `POST /v1/webhooks/github` receives an organization webhook (HMAC-verified with `GITHUB_WEBHOOK_SECRET`) and invalidates the cache on push, release and repository events.
- `GET /health` is a lightweight liveness probe.

Every response uses the envelope `{ "success", "data" | "error", "meta" }` with correct HTTP status codes. Internal errors are logged, never returned.

**Security and performance:** per-client fixed-window rate limits (Redis-backed, in-memory fallback) with `X-RateLimit-*` headers; optional API keys for higher limits; two-tier cache (memory + Redis) with stale-on-error fallback and negative caching; GitHub quota tracking; strict input validation (repository names cannot alter upstream URLs); private repositories filtered at every level; CORS open for reads and restricted to the website for writes; security headers; request timeouts, body-size limits, panic catching, request IDs and structured JSON logs.

### Optional API keys

```bash
docker compose exec backend /usr/local/bin/sumox-api create-api-key "partner-name" 600
```

The key is printed once; only its SHA-256 hash is stored. Clients send it as `X-API-Key`.

## Database

PostgreSQL, external to the deployment: the API connects through `DATABASE_URL` (for example a Dokploy-managed PostgreSQL service) and applies the migrations in `backend/migrations/` at startup:

- `contact_submissions`: contact form messages (client IPs are stored only as salted SHA-256 hashes)
- `api_usage`: aggregated per-minute request counts and latency by route, method and status (no personal data)
- `api_keys`: optional API keys (hashed) with per-key rate limits

GitHub data is not stored in PostgreSQL; it is cached in Redis/memory.

## Installation

Step-by-step setup with Docker Compose or for local development, verification checks and troubleshooting: see [docs/INSTALLATION.md](docs/INSTALLATION.md).

Quick start with Docker:

```bash
cp .env.example .env
```

```bash
docker compose -f docker-compose.yml -f docker-compose.local.yml up --build
```

## Local development

Requirements: Node.js 22+, pnpm 10, Rust (stable), PostgreSQL and Redis (optional for development).

```bash
cp .env.example .env
```

```bash
cd backend && cargo run
```

```bash
cd frontend && pnpm install && pnpm dev
```

Set `NEXT_PUBLIC_API_URL=http://localhost:8080`, `API_BASE_URL=http://localhost:8080` and `CORS_ALLOWED_ORIGINS=http://localhost:3000` for local work. Without `DATABASE_URL` the API still serves GitHub data; the contact form reports that it is unavailable.

## Checks

```bash
cd frontend && pnpm lint && pnpm typecheck && pnpm build
```

```bash
cd backend && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

After editing `backend/openapi/generate.py`, regenerate the spec with `python3 backend/openapi/generate.py`.

## Deployment

See [docs/DEPLOYMENT.md](docs/DEPLOYMENT.md).

## License

[MIT](LICENSE). GitHub and the Invertocat logo are trademarks of GitHub, Inc.; they are used here only to link to GitHub.
