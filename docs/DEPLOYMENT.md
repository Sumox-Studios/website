# Deploying Sumox Studios with Dokploy

For a local installation, see [INSTALLATION.md](INSTALLATION.md).

The stack consists of four services defined in `docker-compose.yml`:

| Service | Image | Port | Public domain |
| --- | --- | --- | --- |
| `frontend` | `frontend/Dockerfile` (Next.js standalone, non-root) | 3000 | `sumox.net` |
| `backend` | `backend/Dockerfile` (Rust, distroless, non-root) | 8080 | `api.sumox.net` |
| `postgres` | `postgres:17-alpine` | 5432 | none (internal only) |
| `redis` | `redis:7-alpine` | 6379 | none (internal only) |

No service publishes ports to the host. Traffic reaches `frontend` and `backend` through Dokploy's Traefik proxy; PostgreSQL and Redis are only reachable on the internal Compose network. The frontend reaches the API internally at `http://backend:8080`.

## 1. DNS

Create `A`/`AAAA` records for `sumox.net` and `api.sumox.net` pointing at the Dokploy server.

## 2. Create the Compose service

1. In Dokploy: **Project → Create Service → Compose**.
2. Provider: GitHub, repository `Sumox-Studios/website`, branch `main`, compose path `./docker-compose.yml`.
3. **Environment**: paste the variables below (see `.env.example` for all options).

```
NEXT_PUBLIC_SITE_URL=https://sumox.net
NEXT_PUBLIC_API_URL=https://api.sumox.net
API_BASE_URL=https://api.sumox.net
GITHUB_ORG=Sumox-Studios
GITHUB_TOKEN=<fine-grained token, public repositories read-only>
POSTGRES_PASSWORD=<openssl rand -hex 24>
IP_HASH_SALT=<openssl rand -hex 32>
CORS_ALLOWED_ORIGINS=https://sumox.net,https://www.sumox.net
RATE_LIMIT_PER_MINUTE=60
TRUST_PROXY=true
ADMIN_TOKEN=<optional, openssl rand -hex 32>
GITHUB_WEBHOOK_SECRET=<optional>
```

`NEXT_PUBLIC_*` values are build arguments: change them and **redeploy** (rebuild) the frontend.

## 3. Domains

In the Compose service's **Domains** tab:

| Host | Service | Container port | HTTPS |
| --- | --- | --- | --- |
| `sumox.net` | `frontend` | 3000 | Let's Encrypt |
| `api.sumox.net` | `backend` | 8080 | Let's Encrypt |

Dokploy attaches the routed services to `dokploy-network` automatically; the `internal` network keeps PostgreSQL and Redis private.

## 4. Deploy

Click **Deploy**. Startup order is enforced by health checks: PostgreSQL and Redis → backend (applies SQLx migrations, then serves) → frontend.

Verify:

```bash
curl https://api.sumox.net/v1/health
```

```bash
curl https://api.sumox.net/v1/org
```

## 5. Optional: GitHub webhook for instant updates

GitHub data is cached for `CACHE_TTL_SECONDS` (default 300 s). To refresh immediately on changes, add an organization webhook at **GitHub → Sumox-Studios → Settings → Webhooks**:

- Payload URL: `https://api.sumox.net/v1/webhooks/github`
- Content type: `application/json`
- Secret: the value of `GITHUB_WEBHOOK_SECRET`
- Events: pushes, releases, repositories, stars, forks

Manual invalidation:

```bash
curl -X POST https://api.sumox.net/v1/admin/cache/invalidate -H "Authorization: Bearer $ADMIN_TOKEN"
```

## Running separate Dokploy applications instead

The frontend and backend can also be deployed as two Dokploy **Applications** (build type Dockerfile, contexts `frontend/` and `backend/`) plus Dokploy-managed PostgreSQL and Redis databases. In that case set `DATABASE_URL`, `REDIS_URL` and the frontend's `API_INTERNAL_URL` to the internal hostnames Dokploy shows for those services, and do not enable external ports on the databases.

## Operations

- Logs: JSON (`LOG_FORMAT=json`), one access log line per request with route, status and latency.
- Usage analytics: `SELECT route, sum(request_count) FROM api_usage GROUP BY route;`
- Contact messages: `SELECT created_at, name, email, subject FROM contact_submissions ORDER BY created_at DESC;`
- Backups: back up the `postgres-data` volume (Dokploy → Volume backups) or schedule `pg_dump`.
