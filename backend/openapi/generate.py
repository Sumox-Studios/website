#!/usr/bin/env python3
"""Generates openapi.json (OpenAPI 3.1) for the Sumox Studios public API.

Run from the repository root:  python3 backend/openapi/generate.py
The server URL is replaced at runtime with API_BASE_URL.
"""
import json
import pathlib

def ref(name):
    return {"$ref": f"#/components/schemas/{name}"}

def nullable(t, **kw):
    return {"type": [t, "null"], **kw}

def envelope(data_schema, paginated=False):
    meta = ref("MetaPaginated") if paginated else ref("Meta")
    return {
        "type": "object",
        "required": ["success", "data", "meta"],
        "properties": {
            "success": {"type": "boolean", "const": True},
            "data": data_schema,
            "meta": meta,
        },
    }

def ok(description, data_schema, example=None, paginated=False, status="200", headers=True):
    content = {"application/json": {"schema": envelope(data_schema, paginated)}}
    if example is not None:
        content["application/json"]["example"] = {
            "success": True,
            "data": example,
            "meta": {"api_version": "v1", "cached": False} if not paginated else {
                "api_version": "v1", "cached": False,
                "pagination": {"page": 1, "per_page": 12, "total": 1, "total_pages": 1},
            },
        }
    r = {"description": description, "content": content}
    if headers:
        r["headers"] = {
            "X-RateLimit-Limit": {"$ref": "#/components/headers/X-RateLimit-Limit"},
            "X-RateLimit-Remaining": {"$ref": "#/components/headers/X-RateLimit-Remaining"},
            "X-RateLimit-Reset": {"$ref": "#/components/headers/X-RateLimit-Reset"},
        }
    return {status: r}

def err(*codes):
    out = {}
    for c in codes:
        out[str(c)] = {"$ref": f"#/components/responses/E{c}"}
    return out

name_param = {
    "name": "name", "in": "path", "required": True,
    "description": "Repository name within the Sumox-Studios organization (case-insensitive).",
    "schema": {"type": "string", "pattern": "^[A-Za-z0-9][A-Za-z0-9._-]{0,99}$", "example": "website"},
}

repo_example = {
    "id": 1489956895, "name": "website", "full_name": "Sumox-Studios/website",
    "description": "Sumox Studios website and public API", "html_url": "https://github.com/Sumox-Studios/website",
    "homepage": "https://sumox.net", "language": "TypeScript", "topics": ["nextjs", "rust"],
    "stars": 0, "forks": 0, "watchers": 0, "open_issues": 0, "size_kb": 0, "default_branch": "main",
    "license": {"key": "mit", "name": "MIT License", "spdx_id": "MIT"}, "fork": False, "archived": False,
    "is_template": False, "owner_login": "Sumox-Studios",
    "owner_avatar_url": "https://avatars.githubusercontent.com/u/305371551?v=4",
    "created_at": "2026-12-09T13:47:47Z", "updated_at": "2026-12-09T13:47:49Z", "pushed_at": "2026-12-09T13:47:49Z",
}

schemas = {
    "Meta": {
        "type": "object", "required": ["api_version"],
        "properties": {
            "api_version": {"type": "string", "example": "v1"},
            "cached": {"type": "boolean", "description": "True when the data was served from the API cache."},
        },
    },
    "Pagination": {
        "type": "object", "required": ["page", "per_page", "total", "total_pages"],
        "properties": {
            "page": {"type": "integer", "minimum": 1},
            "per_page": {"type": "integer", "minimum": 1, "maximum": 100},
            "total": {"type": "integer", "minimum": 0},
            "total_pages": {"type": "integer", "minimum": 1},
        },
    },
    "MetaPaginated": {
        "allOf": [ref("Meta"), {"type": "object", "required": ["pagination"], "properties": {"pagination": ref("Pagination")}}],
    },
    "FieldError": {
        "type": "object", "required": ["field", "message"],
        "properties": {"field": {"type": "string"}, "message": {"type": "string"}},
    },
    "Error": {
        "type": "object", "required": ["success", "error", "meta"],
        "properties": {
            "success": {"type": "boolean", "const": False},
            "error": {
                "type": "object", "required": ["code", "message"],
                "properties": {
                    "code": {"type": "string", "enum": [
                        "NOT_FOUND", "BAD_REQUEST", "VALIDATION_ERROR", "UNAUTHORIZED", "METHOD_NOT_ALLOWED", "RATE_LIMITED",
                        "UPSTREAM_RATE_LIMITED", "UPSTREAM_UNAVAILABLE", "SERVICE_UNAVAILABLE", "INTERNAL_ERROR"]},
                    "message": {"type": "string"},
                    "details": {"type": "array", "items": ref("FieldError")},
                },
            },
            "meta": ref("Meta"),
        },
    },
    "Organization": {
        "type": "object",
        "required": ["login", "name", "github_url", "avatar_url", "is_verified", "public_repos", "created_at"],
        "properties": {
            "login": {"type": "string", "example": "Sumox-Studios"},
            "name": {"type": "string", "example": "Sumox Studios"},
            "description": nullable("string"),
            "github_url": {"type": "string", "format": "uri"},
            "avatar_url": {"type": "string", "format": "uri"},
            "website": nullable("string"),
            "location": nullable("string"),
            "email": nullable("string"),
            "twitter_username": nullable("string"),
            "is_verified": {"type": "boolean"},
            "public_repos": {"type": "integer"},
            "followers": nullable("integer"),
            "created_at": {"type": "string", "format": "date-time"},
            "updated_at": nullable("string", format="date-time"),
        },
    },
    "LanguageShare": {
        "type": "object", "required": ["name", "repositories", "percentage"],
        "properties": {
            "name": {"type": "string"},
            "repositories": {"type": "integer", "description": "Repositories whose primary language is this language."},
            "percentage": {"type": "number", "description": "Share of repositories with a detected language (0–100)."},
        },
    },
    "RepositorySummary": {
        "type": "object", "required": ["name", "html_url", "stars", "forks", "updated_at"],
        "properties": {
            "name": {"type": "string"}, "description": nullable("string"),
            "html_url": {"type": "string", "format": "uri"}, "language": nullable("string"),
            "stars": {"type": "integer"}, "forks": {"type": "integer"},
            "updated_at": {"type": "string", "format": "date-time"},
            "pushed_at": nullable("string", format="date-time"),
        },
    },
    "OrganizationStats": {
        "type": "object",
        "required": ["public_repos", "source_repos", "forked_repos", "archived_repos", "total_stars", "total_forks",
                     "total_watchers", "total_open_issues", "languages", "topics", "recently_updated"],
        "properties": {
            "public_repos": {"type": "integer"}, "source_repos": {"type": "integer"},
            "forked_repos": {"type": "integer"}, "archived_repos": {"type": "integer"},
            "total_stars": {"type": "integer"}, "total_forks": {"type": "integer"},
            "total_watchers": {"type": "integer"}, "total_open_issues": {"type": "integer"},
            "languages": {"type": "array", "items": ref("LanguageShare")},
            "topics": {"type": "object", "additionalProperties": {"type": "integer"}},
            "most_starred": {"oneOf": [ref("RepositorySummary"), {"type": "null"}]},
            "recently_updated": {"type": "array", "items": ref("RepositorySummary"), "maxItems": 5},
            "last_pushed_at": nullable("string", format="date-time"),
        },
    },
    "License": {
        "type": "object",
        "properties": {"key": nullable("string"), "name": nullable("string"), "spdx_id": nullable("string")},
    },
    "Repository": {
        "type": "object",
        "required": ["id", "name", "full_name", "html_url", "topics", "stars", "forks", "watchers", "open_issues",
                     "size_kb", "default_branch", "fork", "archived", "is_template", "owner_login",
                     "owner_avatar_url", "created_at", "updated_at"],
        "properties": {
            "id": {"type": "integer"}, "name": {"type": "string"}, "full_name": {"type": "string"},
            "description": nullable("string"), "html_url": {"type": "string", "format": "uri"},
            "homepage": nullable("string"), "language": nullable("string"),
            "topics": {"type": "array", "items": {"type": "string"}},
            "stars": {"type": "integer"}, "forks": {"type": "integer"}, "watchers": {"type": "integer"},
            "open_issues": {"type": "integer"}, "size_kb": {"type": "integer"},
            "default_branch": {"type": "string"},
            "license": {"oneOf": [ref("License"), {"type": "null"}]},
            "fork": {"type": "boolean"}, "archived": {"type": "boolean"}, "is_template": {"type": "boolean"},
            "owner_login": {"type": "string"}, "owner_avatar_url": {"type": "string", "format": "uri"},
            "created_at": {"type": "string", "format": "date-time"},
            "updated_at": {"type": "string", "format": "date-time"},
            "pushed_at": nullable("string", format="date-time"),
        },
    },
    "RepositoryStats": {
        "type": "object",
        "required": ["name", "stars", "forks", "watchers", "open_issues", "size_kb", "language_count",
                     "release_count", "created_at", "updated_at"],
        "properties": {
            "name": {"type": "string"}, "stars": {"type": "integer"}, "forks": {"type": "integer"},
            "watchers": {"type": "integer"}, "open_issues": {"type": "integer"}, "size_kb": {"type": "integer"},
            "language_count": {"type": "integer"}, "primary_language": nullable("string"),
            "release_count": {"type": "integer"}, "latest_release": nullable("string"),
            "created_at": {"type": "string", "format": "date-time"},
            "updated_at": {"type": "string", "format": "date-time"},
            "pushed_at": nullable("string", format="date-time"),
        },
    },
    "Readme": {
        "type": "object",
        "required": ["name", "path", "encoding", "content", "size", "raw_base_url"],
        "properties": {
            "name": {"type": "string", "example": "README.md"}, "path": {"type": "string"},
            "encoding": {"type": "string", "const": "utf-8"},
            "content": {"type": "string", "description": "Raw README content (usually Markdown)."},
            "size": {"type": "integer"},
            "html_url": nullable("string", format="uri"), "download_url": nullable("string", format="uri"),
            "raw_base_url": {"type": "string", "format": "uri", "description": "Base URL for resolving relative links and images."},
        },
    },
    "ReleaseAsset": {
        "type": "object", "required": ["name", "size", "download_count", "content_type", "download_url"],
        "properties": {
            "name": {"type": "string"}, "size": {"type": "integer"}, "download_count": {"type": "integer"},
            "content_type": {"type": "string"}, "download_url": {"type": "string", "format": "uri"},
        },
    },
    "Release": {
        "type": "object",
        "required": ["id", "tag_name", "name", "html_url", "prerelease", "created_at", "assets"],
        "properties": {
            "id": {"type": "integer"}, "tag_name": {"type": "string"}, "name": {"type": "string"},
            "body": nullable("string"), "html_url": {"type": "string", "format": "uri"},
            "prerelease": {"type": "boolean"}, "created_at": {"type": "string", "format": "date-time"},
            "published_at": nullable("string", format="date-time"),
            "assets": {"type": "array", "items": ref("ReleaseAsset")},
        },
    },
    "Language": {
        "type": "object", "required": ["name", "bytes", "percentage"],
        "properties": {"name": {"type": "string"}, "bytes": {"type": "integer"}, "percentage": {"type": "number"}},
    },
    "Languages": {
        "type": "object", "required": ["total_bytes", "languages"],
        "properties": {"total_bytes": {"type": "integer"}, "languages": {"type": "array", "items": ref("Language")}},
    },
    "Status": {
        "type": "object",
        "required": ["status", "api_version", "version", "uptime_seconds", "github", "cache", "rate_limit_per_minute"],
        "properties": {
            "status": {"type": "string", "enum": ["operational", "degraded"]},
            "api_version": {"type": "string"}, "version": {"type": "string"},
            "uptime_seconds": {"type": "integer"},
            "github": {
                "type": "object", "required": ["status", "organization", "authenticated", "rate_limit"],
                "properties": {
                    "status": {"type": "string", "enum": ["operational", "unavailable"]},
                    "organization": {"type": "string"},
                    "authenticated": {"type": "boolean"},
                    "rate_limit": {
                        "type": "object",
                        "properties": {
                            "limit": nullable("integer"), "remaining": nullable("integer"),
                            "reset_at": nullable("integer", description="Unix timestamp"),
                        },
                    },
                },
            },
            "cache": {"type": "string", "enum": ["redis", "memory"]},
            "rate_limit_per_minute": {"type": "integer"},
        },
    },
    "Health": {
        "type": "object", "required": ["status", "version", "uptime_seconds", "checks"],
        "properties": {
            "status": {"type": "string", "enum": ["healthy", "degraded", "unhealthy"]},
            "version": {"type": "string"}, "uptime_seconds": {"type": "integer"},
            "checks": {"type": "array", "items": {
                "type": "object", "required": ["name", "status"],
                "properties": {
                    "name": {"type": "string", "enum": ["database", "redis"]},
                    "status": {"type": "string", "enum": ["up", "down", "not_configured"]},
                    "latency_ms": {"type": "integer"},
                },
            }},
        },
    },
    "Version": {
        "type": "object", "required": ["name", "version", "api_version"],
        "properties": {
            "name": {"type": "string"}, "version": {"type": "string"},
            "api_version": {"type": "string"}, "commit": nullable("string"),
        },
    },
    "ContactRequest": {
        "type": "object", "required": ["name", "email", "subject", "message"],
        "properties": {
            "name": {"type": "string", "minLength": 1, "maxLength": 100},
            "email": {"type": "string", "format": "email", "maxLength": 254},
            "subject": {"type": "string", "minLength": 3, "maxLength": 150},
            "message": {"type": "string", "minLength": 20, "maxLength": 5000},
            "website": {"type": "string", "description": "Honeypot. Must be left empty."},
            "started_at": {"type": "integer", "description": "Unix epoch milliseconds when the form was rendered."},
        },
    },
    "ContactAccepted": {
        "type": "object", "required": ["id", "received_at"],
        "properties": {"id": {"type": "string", "format": "uuid"}, "received_at": {"type": "string", "format": "date-time"}},
    },
}

def error_response(desc, code, message):
    return {
        "description": desc,
        "content": {"application/json": {
            "schema": ref("Error"),
            "example": {"success": False, "error": {"code": code, "message": message}, "meta": {"api_version": "v1"}},
        }},
    }

responses = {
    "E400": error_response("Malformed request.", "BAD_REQUEST", "Invalid query string"),
    "E401": error_response("Invalid API key or credentials.", "UNAUTHORIZED", "Missing or invalid credentials"),
    "E404": error_response("Resource not found.", "NOT_FOUND", "Repository not found"),
    "E422": error_response("Validation failed.", "VALIDATION_ERROR", "One or more fields are invalid"),
    "E429": {
        **error_response("Rate limit exceeded.", "RATE_LIMITED", "Rate limit exceeded. Try again in 30 seconds"),
        "headers": {"Retry-After": {"schema": {"type": "integer"}, "description": "Seconds until the limit resets."}},
    },
    "E500": error_response("Unexpected server error.", "INTERNAL_ERROR", "An unexpected error occurred"),
    "E503": error_response("GitHub or a dependency is temporarily unavailable.", "UPSTREAM_UNAVAILABLE", "GitHub is temporarily unavailable"),
}

paths = {
    "/v1/org": {"get": {
        "tags": ["Organization"], "operationId": "getOrganization", "summary": "Get organization",
        "description": "Public information about the Sumox-Studios GitHub organization.",
        "responses": {**ok("Organization information.", ref("Organization"), {
            "login": "Sumox-Studios", "name": "Sumox Studios", "description": None,
            "github_url": "https://github.com/Sumox-Studios",
            "avatar_url": "https://avatars.githubusercontent.com/u/305371551?v=4",
            "website": None, "location": None, "email": None, "twitter_username": None, "is_verified": False,
            "public_repos": 1, "followers": 0, "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-12-09T00:00:00Z"}),
            **err(429, 500, 503)},
    }},
    "/v1/org/stats": {"get": {
        "tags": ["Organization"], "operationId": "getOrganizationStats", "summary": "Get organization statistics",
        "description": "Statistics aggregated from all public repositories: stars, forks, languages, topics and recent activity.",
        "responses": {**ok("Organization statistics.", ref("OrganizationStats")), **err(429, 500, 503)},
    }},
    "/v1/repos": {"get": {
        "tags": ["Repositories"], "operationId": "listRepositories", "summary": "List repositories",
        "description": "All public repositories of the organization with filtering, sorting and pagination.",
        "parameters": [
            {"name": "page", "in": "query", "schema": {"type": "integer", "minimum": 1, "default": 1}, "description": "Page number."},
            {"name": "per_page", "in": "query", "schema": {"type": "integer", "minimum": 1, "maximum": 100, "default": 12}, "description": "Results per page."},
            {"name": "sort", "in": "query", "schema": {"type": "string", "enum": ["updated", "pushed", "created", "stars", "forks", "name"], "default": "updated"}, "description": "Sort field."},
            {"name": "direction", "in": "query", "schema": {"type": "string", "enum": ["asc", "desc"]}, "description": "Sort direction. Defaults to `asc` for `name`, otherwise `desc`."},
            {"name": "language", "in": "query", "schema": {"type": "string", "maxLength": 50}, "description": "Filter by primary language (case-insensitive)."},
            {"name": "search", "in": "query", "schema": {"type": "string", "maxLength": 100}, "description": "Search names, descriptions and topics."},
            {"name": "include_forks", "in": "query", "schema": {"type": "boolean", "default": True}, "description": "Include forked repositories."},
            {"name": "include_archived", "in": "query", "schema": {"type": "boolean", "default": True}, "description": "Include archived repositories."},
        ],
        "responses": {**ok("A page of repositories.", {"type": "array", "items": ref("Repository")}, [repo_example], paginated=True), **err(400, 422, 429, 500, 503)},
    }},
    "/v1/repos/{name}": {"get": {
        "tags": ["Repositories"], "operationId": "getRepository", "summary": "Get repository",
        "parameters": [name_param],
        "responses": {**ok("Repository details.", ref("Repository"), repo_example), **err(404, 429, 500, 503)},
    }},
    "/v1/repos/{name}/stats": {"get": {
        "tags": ["Repositories"], "operationId": "getRepositoryStats", "summary": "Get repository statistics",
        "parameters": [name_param],
        "responses": {**ok("Repository statistics.", ref("RepositoryStats")), **err(404, 429, 500, 503)},
    }},
    "/v1/repos/{name}/readme": {"get": {
        "tags": ["Repositories"], "operationId": "getRepositoryReadme", "summary": "Get README",
        "description": "The repository README as raw text. Returns 404 when the repository has no README.",
        "parameters": [name_param],
        "responses": {**ok("README content.", ref("Readme")), **err(404, 429, 500, 503)},
    }},
    "/v1/repos/{name}/releases": {"get": {
        "tags": ["Repositories"], "operationId": "listRepositoryReleases", "summary": "List releases",
        "description": "Up to 30 most recent published releases (drafts are never included).",
        "parameters": [name_param],
        "responses": {**ok("Releases, newest first.", {"type": "array", "items": ref("Release")}), **err(404, 429, 500, 503)},
    }},
    "/v1/repos/{name}/languages": {"get": {
        "tags": ["Repositories"], "operationId": "getRepositoryLanguages", "summary": "Get languages",
        "description": "Language breakdown in bytes as detected by GitHub Linguist.",
        "parameters": [name_param],
        "responses": {**ok("Languages.", ref("Languages"), {"total_bytes": 1000, "languages": [
            {"name": "TypeScript", "bytes": 700, "percentage": 70.0}, {"name": "Rust", "bytes": 300, "percentage": 30.0}]}),
            **err(404, 429, 500, 503)},
    }},
    "/v1/status": {"get": {
        "tags": ["System"], "operationId": "getStatus", "summary": "API status",
        "description": "Operational status of the API and its GitHub integration.",
        "responses": {**ok("Status.", ref("Status")), **err(429, 500)},
    }},
    "/v1/health": {"get": {
        "tags": ["System"], "operationId": "getHealth", "summary": "Health check",
        "description": "Health of the API and its dependencies. Not rate limited. Returns 503 when a required dependency is down.",
        "responses": {**ok("Healthy or degraded.", ref("Health"), headers=False),
                      "503": {"description": "Unhealthy.", "content": {"application/json": {"schema": envelope(ref("Health"))}}}},
    }},
    "/v1/version": {"get": {
        "tags": ["System"], "operationId": "getVersion", "summary": "API version",
        "responses": {**ok("Version information.", ref("Version"), {"name": "Sumox Studios API", "version": "1.0.0", "api_version": "v1", "commit": None}), **err(429)},
    }},
    "/v1/openapi.json": {"get": {
        "tags": ["System"], "operationId": "getOpenApi", "summary": "OpenAPI specification",
        "description": "This document (OpenAPI 3.1).",
        "responses": {"200": {"description": "OpenAPI document.", "content": {"application/json": {"schema": {"type": "object"}}}}},
    }},
    "/v1/contact": {"post": {
        "tags": ["Contact"], "operationId": "submitContact", "summary": "Submit contact form",
        "description": "Sends a message to Sumox Studios. Limited to a few submissions per client per hour. Browsers may only call this endpoint from allowed origins.",
        "requestBody": {"required": True, "content": {"application/json": {"schema": ref("ContactRequest"), "example": {
            "name": "Ada Lovelace", "email": "ada@example.com", "subject": "Project inquiry",
            "message": "Hello! I would like to talk about a project."}}}},
        "responses": {**ok("Submission received.", ref("ContactAccepted"), status="201", headers=False), **err(400, 422, 429, 500, 503)},
    }},
}

spec = {
    "openapi": "3.1.0",
    "info": {
        "title": "Sumox Studios API",
        "version": "1.0.0",
        "summary": "Public API for Sumox Studios projects and GitHub data.",
        "description": (
            "The Sumox Studios API is a free, public, read-only JSON API for the open-source work of "
            "[Sumox Studios](https://github.com/Sumox-Studios). No authentication is required.\n\n"
            "All responses use a consistent envelope: `success`, `data` (or `error`) and `meta`. "
            "Requests are rate limited per client; check the `X-RateLimit-*` response headers. "
            "An optional API key (sent in the `X-API-Key` header) grants a higher limit."
        ),
        "contact": {"name": "Sumox Studios", "url": "https://sumox.net/contact"},
        "license": {"name": "MIT", "identifier": "MIT"},
    },
    "servers": [{"url": "https://api.sumox.net", "description": "Production"}],
    "tags": [
        {"name": "Organization", "description": "The Sumox-Studios GitHub organization."},
        {"name": "Repositories", "description": "Public repositories of the organization."},
        {"name": "System", "description": "Status, health, version and specification."},
        {"name": "Contact", "description": "Contact form submissions."},
    ],
    "paths": paths,
    "components": {
        "schemas": schemas,
        "responses": responses,
        "headers": {
            "X-RateLimit-Limit": {"description": "Requests allowed per minute.", "schema": {"type": "integer"}},
            "X-RateLimit-Remaining": {"description": "Requests left in the current window.", "schema": {"type": "integer"}},
            "X-RateLimit-Reset": {"description": "Seconds until the window resets.", "schema": {"type": "integer"}},
        },
        "securitySchemes": {
            "ApiKey": {"type": "apiKey", "in": "header", "name": "X-API-Key",
                       "description": "Optional. Grants a higher rate limit. Public endpoints never require it."},
        },
    },
    "security": [{}, {"ApiKey": []}],
}

out = pathlib.Path(__file__).with_name("openapi.json")
out.write_text(json.dumps(spec, indent=2) + "\n")
print(f"wrote {out}")
