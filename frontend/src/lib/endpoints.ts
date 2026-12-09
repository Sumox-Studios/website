// Documentation model for every public endpoint. Shared by the docs and the playground.

export type HttpMethod = "GET" | "POST";

export interface ParamDoc {
  name: string;
  in: "path" | "query";
  type: string;
  required?: boolean;
  description: string;
  example?: string;
  options?: string[];
}

export interface EndpointDoc {
  id: string;
  method: HttpMethod;
  path: string;
  title: string;
  group: "Organization" | "Repositories" | "System" | "Contact";
  description: string;
  params: ParamDoc[];
  body?: string;
  exampleResponse: string;
  errors: { status: number; code: string; when: string }[];
}

const repoName: ParamDoc = {
  name: "name",
  in: "path",
  type: "string",
  required: true,
  description: "Repository name in the Sumox-Studios organization (case-insensitive).",
  example: "website",
};

const commonErrors = [
  { status: 429, code: "RATE_LIMITED", when: "The per-minute rate limit was exceeded." },
  { status: 503, code: "UPSTREAM_UNAVAILABLE", when: "GitHub is unreachable and no cached copy exists." },
];

const notFound = { status: 404, code: "NOT_FOUND", when: "The repository does not exist or is not public." };

export const endpoints: EndpointDoc[] = [
  {
    id: "get-org",
    method: "GET",
    path: "/v1/org",
    title: "Get organization",
    group: "Organization",
    description: "Public information about the Sumox-Studios GitHub organization.",
    params: [],
    exampleResponse: `{
  "success": true,
  "data": {
    "login": "Sumox-Studios",
    "name": "Sumox Studios",
    "description": null,
    "github_url": "https://github.com/Sumox-Studios",
    "avatar_url": "https://avatars.githubusercontent.com/u/305371551?v=4",
    "website": null,
    "public_repos": 1,
    "created_at": "…",
    "...": "…"
  },
  "meta": { "api_version": "v1", "cached": false }
}`,
    errors: commonErrors,
  },
  {
    id: "get-org-stats",
    method: "GET",
    path: "/v1/org/stats",
    title: "Get organization statistics",
    group: "Organization",
    description:
      "Statistics computed from all public repositories: repository counts, total stars and forks, languages, topics and the most recently updated repositories.",
    params: [],
    exampleResponse: `{
  "success": true,
  "data": {
    "public_repos": 1,
    "source_repos": 1,
    "forked_repos": 0,
    "archived_repos": 0,
    "total_stars": 0,
    "total_forks": 0,
    "languages": [{ "name": "TypeScript", "repositories": 1, "percentage": 100.0 }],
    "topics": {},
    "most_starred": null,
    "recently_updated": [ ... ],
    "last_pushed_at": "…"
  },
  "meta": { "api_version": "v1", "cached": true }
}`,
    errors: commonErrors,
  },
  {
    id: "list-repos",
    method: "GET",
    path: "/v1/repos",
    title: "List repositories",
    group: "Repositories",
    description: "All public repositories with search, language filtering, sorting and pagination.",
    params: [
      { name: "page", in: "query", type: "integer", description: "Page number (default 1).", example: "1" },
      { name: "per_page", in: "query", type: "integer", description: "Results per page, 1–100 (default 12).", example: "12" },
      {
        name: "sort",
        in: "query",
        type: "string",
        description: "Sort field (default updated).",
        options: ["updated", "pushed", "created", "stars", "forks", "name"],
      },
      { name: "direction", in: "query", type: "string", description: "asc or desc. Defaults to asc for name, otherwise desc.", options: ["asc", "desc"] },
      { name: "language", in: "query", type: "string", description: "Filter by primary language (case-insensitive).", example: "Rust" },
      { name: "search", in: "query", type: "string", description: "Search names, descriptions and topics." },
      { name: "include_forks", in: "query", type: "boolean", description: "Include forks (default true).", options: ["true", "false"] },
      { name: "include_archived", in: "query", type: "boolean", description: "Include archived repositories (default true).", options: ["true", "false"] },
    ],
    exampleResponse: `{
  "success": true,
  "data": [
    {
      "id": 1489956895,
      "name": "website",
      "full_name": "Sumox-Studios/website",
      "description": "…",
      "html_url": "https://github.com/Sumox-Studios/website",
      "language": "TypeScript",
      "topics": [],
      "stars": 0,
      "forks": 0,
      "...": "…"
    }
  ],
  "meta": {
    "api_version": "v1",
    "cached": true,
    "pagination": { "page": 1, "per_page": 12, "total": 1, "total_pages": 1 }
  }
}`,
    errors: [
      { status: 422, code: "VALIDATION_ERROR", when: "A query parameter is invalid. Details list each field." },
      ...commonErrors,
    ],
  },
  {
    id: "get-repo",
    method: "GET",
    path: "/v1/repos/{name}",
    title: "Get repository",
    group: "Repositories",
    description: "Details of a single public repository.",
    params: [repoName],
    exampleResponse: `{
  "success": true,
  "data": {
    "id": 1489956895,
    "name": "website",
    "full_name": "Sumox-Studios/website",
    "default_branch": "main",
    "license": { "key": "mit", "name": "MIT License", "spdx_id": "MIT" },
    "open_issues": 0,
    "created_at": "2026-12-09T13:47:47Z",
    "...": "…"
  },
  "meta": { "api_version": "v1", "cached": false }
}`,
    errors: [notFound, ...commonErrors],
  },
  {
    id: "get-repo-stats",
    method: "GET",
    path: "/v1/repos/{name}/stats",
    title: "Get repository statistics",
    group: "Repositories",
    description: "Stars, forks, watchers, issues, size, language count and release information.",
    params: [repoName],
    exampleResponse: `{
  "success": true,
  "data": {
    "name": "website",
    "stars": 0,
    "forks": 0,
    "watchers": 0,
    "open_issues": 0,
    "size_kb": 0,
    "language_count": 3,
    "primary_language": "TypeScript",
    "release_count": 0,
    "latest_release": null,
    "...": "…"
  },
  "meta": { "api_version": "v1", "cached": false }
}`,
    errors: [notFound, ...commonErrors],
  },
  {
    id: "get-repo-readme",
    method: "GET",
    path: "/v1/repos/{name}/readme",
    title: "Get README",
    group: "Repositories",
    description:
      "The README as raw text (usually Markdown). raw_base_url resolves relative images and links. Returns 404 when no README exists.",
    params: [repoName],
    exampleResponse: `{
  "success": true,
  "data": {
    "name": "README.md",
    "path": "README.md",
    "encoding": "utf-8",
    "content": "# website\\n…",
    "size": 1234,
    "html_url": "https://github.com/Sumox-Studios/website/blob/main/README.md",
    "download_url": "https://raw.githubusercontent.com/Sumox-Studios/website/main/README.md",
    "raw_base_url": "https://raw.githubusercontent.com/Sumox-Studios/website/main/"
  },
  "meta": { "api_version": "v1", "cached": false }
}`,
    errors: [{ ...notFound, when: "The repository or its README does not exist." }, ...commonErrors],
  },
  {
    id: "list-repo-releases",
    method: "GET",
    path: "/v1/repos/{name}/releases",
    title: "List releases",
    group: "Repositories",
    description: "Up to 30 most recent published releases, newest first. Drafts are never included.",
    params: [repoName],
    exampleResponse: `{
  "success": true,
  "data": [
    {
      "id": 1,
      "tag_name": "v1.0.0",
      "name": "v1.0.0",
      "body": "Release notes…",
      "html_url": "https://github.com/Sumox-Studios/…/releases/tag/v1.0.0",
      "prerelease": false,
      "published_at": "…",
      "assets": []
    }
  ],
  "meta": { "api_version": "v1", "cached": false }
}`,
    errors: [notFound, ...commonErrors],
  },
  {
    id: "get-repo-languages",
    method: "GET",
    path: "/v1/repos/{name}/languages",
    title: "Get languages",
    group: "Repositories",
    description: "Language breakdown in bytes, as detected by GitHub Linguist, sorted by size.",
    params: [repoName],
    exampleResponse: `{
  "success": true,
  "data": {
    "total_bytes": 1000,
    "languages": [
      { "name": "TypeScript", "bytes": 700, "percentage": 70.0 },
      { "name": "Rust", "bytes": 300, "percentage": 30.0 }
    ]
  },
  "meta": { "api_version": "v1", "cached": false }
}`,
    errors: [notFound, ...commonErrors],
  },
  {
    id: "get-status",
    method: "GET",
    path: "/v1/status",
    title: "API status",
    group: "System",
    description: "Operational status of the API and its GitHub integration, including the GitHub quota.",
    params: [],
    exampleResponse: `{
  "success": true,
  "data": {
    "status": "operational",
    "api_version": "v1",
    "version": "1.0.0",
    "uptime_seconds": 3600,
    "github": {
      "status": "operational",
      "organization": "Sumox-Studios",
      "authenticated": true,
      "rate_limit": { "limit": 5000, "remaining": 4990, "reset_at": 1765300000 }
    },
    "cache": "redis",
    "rate_limit_per_minute": 60
  },
  "meta": { "api_version": "v1" }
}`,
    errors: [{ status: 429, code: "RATE_LIMITED", when: "The per-minute rate limit was exceeded." }],
  },
  {
    id: "get-health",
    method: "GET",
    path: "/v1/health",
    title: "Health check",
    group: "System",
    description:
      "Health of the API and its dependencies (database, Redis). Not rate limited. Responds with 503 when a required dependency is down.",
    params: [],
    exampleResponse: `{
  "success": true,
  "data": {
    "status": "healthy",
    "version": "1.0.0",
    "uptime_seconds": 3600,
    "checks": [
      { "name": "database", "status": "up", "latency_ms": 1 },
      { "name": "redis", "status": "up", "latency_ms": 0 }
    ]
  },
  "meta": { "api_version": "v1" }
}`,
    errors: [{ status: 503, code: "—", when: "A required dependency is unavailable (status: unhealthy)." }],
  },
  {
    id: "get-version",
    method: "GET",
    path: "/v1/version",
    title: "API version",
    group: "System",
    description: "Name, version and API version of the running service.",
    params: [],
    exampleResponse: `{
  "success": true,
  "data": { "name": "Sumox Studios API", "version": "1.0.0", "api_version": "v1", "commit": null },
  "meta": { "api_version": "v1" }
}`,
    errors: [{ status: 429, code: "RATE_LIMITED", when: "The per-minute rate limit was exceeded." }],
  },
  {
    id: "get-openapi",
    method: "GET",
    path: "/v1/openapi.json",
    title: "OpenAPI specification",
    group: "System",
    description: "The complete OpenAPI 3.1 document describing this API.",
    params: [],
    exampleResponse: `{
  "openapi": "3.1.0",
  "info": { "title": "Sumox Studios API", "version": "1.0.0", ... },
  "paths": { ... },
  "components": { ... }
}`,
    errors: [],
  },
  {
    id: "post-contact",
    method: "POST",
    path: "/v1/contact",
    title: "Submit contact form",
    group: "Contact",
    description:
      "Sends a message to Sumox Studios. Limited to a few submissions per client per hour. Browsers may only call this endpoint from the Sumox Studios website.",
    params: [],
    body: `{
  "name": "Ada Lovelace",
  "email": "ada@example.com",
  "subject": "Project inquiry",
  "message": "Hello! I would like to talk about a project."
}`,
    exampleResponse: `{
  "success": true,
  "data": { "id": "6f1c…", "received_at": "2026-12-09T14:00:00+00:00" },
  "meta": { "api_version": "v1" }
}`,
    errors: [
      { status: 400, code: "BAD_REQUEST", when: "The body is not valid JSON." },
      { status: 422, code: "VALIDATION_ERROR", when: "A field is missing or invalid." },
      { status: 429, code: "RATE_LIMITED", when: "Too many submissions from this client." },
      { status: 503, code: "SERVICE_UNAVAILABLE", when: "The contact form is temporarily unavailable." },
    ],
  },
];

export function buildUrl(base: string, endpoint: EndpointDoc, values: Record<string, string>): string {
  let path = endpoint.path;
  const query = new URLSearchParams();
  for (const p of endpoint.params) {
    const v = (values[p.name] ?? "").trim();
    if (p.in === "path") {
      path = path.replace(`{${p.name}}`, encodeURIComponent(v || `{${p.name}}`));
    } else if (v) {
      query.set(p.name, v);
    }
  }
  const qs = query.toString();
  return `${base}${path}${qs ? `?${qs}` : ""}`;
}
