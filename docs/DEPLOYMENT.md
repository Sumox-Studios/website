# Deploying Sumox Studios with Dokploy

For a local installation, see [INSTALLATION.md](INSTALLATION.md).

Production consists of:

| Part | Source | Port | Public domain |
| --- | --- | --- | --- |
| Website | `frontend/Dockerfile` (Next.js standalone, non-root) | 3000 | `www.sumox.net` (and `sumox.net`, which redirects to it) |
| API | `backend/Dockerfile` (Rust, distroless, non-root) | 8080 | `api.sumox.net` |
| PostgreSQL | **external** database, connected via `DATABASE_URL` | 5432 | none |
| Redis | optional, internal only | 6379 | none |

PostgreSQL is not part of this repository's deployment. Use a database you manage separately, for example a **Dokploy PostgreSQL database service**, a managed cloud database, or your own server. The API creates and updates its tables automatically at startup (SQLx migrations), so an empty database is all it needs.

There are two ways to deploy. Pick one:

- **[Option 1: two Dokploy Applications](#option-1-two-dokploy-applications)**: one for the website, one for the API. This is the setup to use if you created services such as `sumox-frontend` and `sumox-backend`.
- **[Option 2: one Dokploy Compose service](#option-2-one-dokploy-compose-service)**: `docker-compose.yml` builds the website, the API and Redis together.

Either way, first create the DNS records and the database.

## Before you start

### DNS

Create `A` (and `AAAA`) records for `sumox.net`, `www.sumox.net` and `api.sumox.net`, all pointing at the Dokploy server. (`www` can also be a `CNAME` to `sumox.net`.)

### `sumox.net` → `www.sumox.net`

The main address is `https://www.sumox.net`. The website itself permanently redirects (HTTP 308) every request for the bare domain `sumox.net` to `www.sumox.net`, keeping the path, so `sumox.net/projects` lands on `www.sumox.net/projects`. For this to work:

- `NEXT_PUBLIC_SITE_URL` must be `https://www.sumox.net` (a build argument: rebuild after changing it).
- **Both** `sumox.net` and `www.sumox.net` must be added as domains of the website, so both reach it and both get an HTTPS certificate.

To use the bare domain as the main address instead, set `NEXT_PUBLIC_SITE_URL=https://sumox.net`; the redirect then switches off automatically.

### The external database

**With Dokploy** (recommended):

1. **Project → Create Service → Database → PostgreSQL**. Choose a database name (e.g. `sumox`), a user and a strong password, then **Deploy** it.
2. Copy its **Internal Connection URL**. It looks like `postgresql://sumox:PASSWORD@sumox-db-xxxxxx:5432/sumox`; the host is the database's internal app name. Use this as `DATABASE_URL`.
3. Leave its external port disabled. The API reaches it over Dokploy's internal network.

**Elsewhere** (managed cloud database or your own server): create an empty database and a user that owns it, and use its connection URL as `DATABASE_URL`. If the provider requires TLS, append `?sslmode=require`, for example `postgres://user:password@db.example.com:5432/sumox?sslmode=require`. Make sure the Dokploy server is allowed to connect.

### Values to generate

```bash
openssl rand -hex 32
```

Run it once for `IP_HASH_SALT`, and once more for `ADMIN_TOKEN` if you want the cache-invalidation endpoint.

---

## Option 1: two Dokploy Applications

### Fixing "dockerfile parse error … unknown instruction: name:"

This error means the Application's **Docker File** setting points at `docker-compose.yml`. An Application builds a single Dockerfile, so it must point at `frontend/Dockerfile` (website) or `backend/Dockerfile` (API). The Compose file is only for Option 2.

### 1. API application (`sumox-backend`)

**Create Service → Application**, then:

| Setting | Value |
| --- | --- |
| Provider | GitHub, repository `Sumox-Studios/website`, branch `main` |
| Build Path | `/` |
| Build Type | `Dockerfile` |
| Docker File | `backend/Dockerfile` |
| Docker Context Path | `backend` |

If your Dokploy version resolves paths relative to the Build Path instead, use **Build Path** `/backend` with **Docker File** `Dockerfile` (and an empty or `.` context). Either way the build must run inside the `backend/` folder.

**Environment** tab:

```
DATABASE_URL=<Internal Connection URL of your PostgreSQL>
API_BASE_URL=https://api.sumox.net
SITE_URL=https://www.sumox.net
GITHUB_ORG=Sumox-Studios
GITHUB_TOKEN=<fine-grained token, public repositories read-only>
CORS_ALLOWED_ORIGINS=https://www.sumox.net,https://sumox.net
IP_HASH_SALT=<openssl rand -hex 32>
TRUST_PROXY=true
RATE_LIMIT_PER_MINUTE=60
ADMIN_TOKEN=<optional, openssl rand -hex 32>
GITHUB_WEBHOOK_SECRET=<optional>
```

Redis is optional. To use it, create a Dokploy **Redis** database service and add its internal connection URL as `REDIS_URL`; without it the API caches in memory.

**Domains** tab: host `api.sumox.net`, container port `8080`, HTTPS on (Let's Encrypt).

**Deploy**, then check:

```bash
curl https://api.sumox.net/v1/health
```

`database` should be `up`. Note the API application's **App Name** (shown in Dokploy, e.g. `sumox-backend-xxxxxx`): the website uses it to reach the API internally.

### 2. Website application (`sumox-frontend`)

| Setting | Value |
| --- | --- |
| Provider | GitHub, repository `Sumox-Studios/website`, branch `main` |
| Build Path | `/` |
| Build Type | `Dockerfile` |
| Docker File | `frontend/Dockerfile` |
| Docker Context Path | `frontend` |

(Or **Build Path** `/frontend` with **Docker File** `Dockerfile`, as above.)

**Environment** tab: runtime variables:

```
API_INTERNAL_URL=http://<API app name>:8080
```

**Build-time arguments** (in the Environment tab; they are baked into the browser bundle, so rebuild after changing them):

```
NEXT_PUBLIC_SITE_URL=https://www.sumox.net
NEXT_PUBLIC_API_URL=https://api.sumox.net
NEXT_PUBLIC_GITHUB_ORG=Sumox-Studios
```

If `API_INTERNAL_URL` is not set, the website falls back to calling the public API at `NEXT_PUBLIC_API_URL`. That works too, just with an extra hop through the proxy.

**Domains** tab: add two domains, both container port `3000` with HTTPS on: `www.sumox.net` and `sumox.net`. The website redirects `sumox.net` to `www.sumox.net` itself.

Deploy the API first, then the website.

---

## Option 2: one Dokploy Compose service

1. **Project → Create Service → Compose**.
2. Provider: GitHub, repository `Sumox-Studios/website`, branch `main`, compose path `./docker-compose.yml`.
3. **Environment**:

```
DATABASE_URL=<connection URL of your external PostgreSQL>
NEXT_PUBLIC_SITE_URL=https://www.sumox.net
NEXT_PUBLIC_API_URL=https://api.sumox.net
API_BASE_URL=https://api.sumox.net
GITHUB_ORG=Sumox-Studios
GITHUB_TOKEN=<fine-grained token, public repositories read-only>
IP_HASH_SALT=<openssl rand -hex 32>
CORS_ALLOWED_ORIGINS=https://www.sumox.net,https://sumox.net
RATE_LIMIT_PER_MINUTE=60
TRUST_PROXY=true
ADMIN_TOKEN=<optional, openssl rand -hex 32>
GITHUB_WEBHOOK_SECRET=<optional>
```

The deployment stops with `DATABASE_URL is required` if it is missing. `NEXT_PUBLIC_*` values are build arguments: change them and redeploy.

4. **Domains** tab:

| Host | Service | Container port | HTTPS |
| --- | --- | --- | --- |
| `www.sumox.net` | `frontend` | 3000 | Let's Encrypt |
| `sumox.net` (redirects to www) | `frontend` | 3000 | Let's Encrypt |
| `api.sumox.net` | `backend` | 8080 | Let's Encrypt |

5. **Deploy**. Redis starts first, then the API (which applies migrations to your database), then the website.

If the database is a Dokploy PostgreSQL service, the Compose services must be able to resolve its internal hostname. When the API logs `database connection failed`, use the database's external connection instead (enable its external port, restricted by firewall to the Dokploy server) or deploy with Option 1.

---

## Verify

```bash
curl https://api.sumox.net/v1/health
```

```bash
curl https://api.sumox.net/v1/org
```

Then open https://sumox.net: it should land on https://www.sumox.net. Browse `/projects`, and send a test message from `/contact`.

## Optional: GitHub webhook for instant updates

GitHub data is cached for `CACHE_TTL_SECONDS` (default 300 s). To refresh immediately on changes, add an organization webhook at **GitHub → Sumox-Studios → Settings → Webhooks**:

- Payload URL: `https://api.sumox.net/v1/webhooks/github`
- Content type: `application/json`
- Secret: the value of `GITHUB_WEBHOOK_SECRET`
- Events: pushes, releases, repositories, stars, forks

Manual invalidation:

```bash
curl -X POST https://api.sumox.net/v1/admin/cache/invalidate -H "Authorization: Bearer $ADMIN_TOKEN"
```

## Troubleshooting

| Symptom | Cause and fix |
| --- | --- |
| `dockerfile parse error … unknown instruction: name:` | The Application's Docker File points at `docker-compose.yml`. Set it to `frontend/Dockerfile` or `backend/Dockerfile`. |
| `failed to compute cache key … not found` (e.g. `Cargo.lock`, `package.json`) | Wrong build context. The context must be `backend/` or `frontend/`, not the repository root. |
| `/v1/health` shows `database: down` or `not_configured` | `DATABASE_URL` is missing, wrong, or the database is unreachable. Check the API logs for `database connection failed`, the host name, and `?sslmode=require` for TLS-only databases. |
| Website shows "Live GitHub data is temporarily unavailable" | The website cannot reach the API. Check `API_INTERNAL_URL` (API app name and port 8080), or remove it to use the public URL. |
| Contact form fails in the browser | `CORS_ALLOWED_ORIGINS` must contain the exact website origin, e.g. `https://www.sumox.net`. |
| `sumox.net` does not redirect to `www` | Add `sumox.net` as a domain of the website (port 3000) and make sure `NEXT_PUBLIC_SITE_URL` is `https://www.sumox.net`, then rebuild. |
| Browser still calls an old API URL | `NEXT_PUBLIC_*` are build arguments: change them and rebuild the website. |

## Operations

- Logs: JSON (`LOG_FORMAT=json`), one access log line per request with route, status and latency.
- Usage analytics: `SELECT route, sum(request_count) FROM api_usage GROUP BY route;`
- Contact messages: `SELECT created_at, name, email, subject FROM contact_submissions ORDER BY created_at DESC;`
- Backups: the data lives in your external database. With a Dokploy PostgreSQL service, enable its scheduled backups; otherwise schedule `pg_dump`.
