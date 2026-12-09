import type { Metadata } from "next";
import Link from "next/link";
import { ArrowUpRightIcon, BookOpenIcon } from "lucide-react";

import { CodeBlock } from "@/components/api/code-block";
import { MethodBadge } from "@/components/api/method-badge";
import { ApiPlayground } from "@/components/api/playground";
import { GitHubMark } from "@/components/github/github-mark";
import { Container } from "@/components/layout/container";
import { Button } from "@/components/ui/button";
import { endpoints, type EndpointDoc } from "@/lib/endpoints";
import { siteConfig } from "@/lib/site";

export const metadata: Metadata = {
  title: "API documentation",
  description:
    "Documentation for the free, public Sumox Studios API: endpoints, response format, rate limits and an interactive playground.",
  alternates: { canonical: "/docs/api" },
  openGraph: { title: "API documentation · Sumox Studios", url: "/docs/api" },
};

const guide = [
  { id: "introduction", label: "Introduction" },
  { id: "base-url", label: "Base URL" },
  { id: "authentication", label: "Authentication" },
  { id: "rate-limits", label: "Rate limits" },
  { id: "response-format", label: "Response format" },
  { id: "errors", label: "Errors" },
];

const groups = ["Organization", "Repositories", "System", "Contact"] as const;

function H2({ id, children }: { id: string; children: React.ReactNode }) {
  return (
    <h2 id={id} className="scroll-mt-24 text-2xl font-semibold tracking-tight">
      <a href={`#${id}`} className="hover:underline">
        {children}
      </a>
    </h2>
  );
}

function ParamTable({ endpoint }: { endpoint: EndpointDoc }) {
  if (endpoint.params.length === 0) return null;
  const sections = (["path", "query"] as const)
    .map((where) => ({ where, params: endpoint.params.filter((p) => p.in === where) }))
    .filter((s) => s.params.length > 0);
  return (
    <>
      {sections.map((s) => (
        <div key={s.where} className="mt-5">
          <h4 className="text-sm font-medium">{s.where === "path" ? "Path parameters" : "Query parameters"}</h4>
          <div className="mt-2 overflow-x-auto rounded-lg border">
            <table className="w-full text-left text-sm">
              <thead className="bg-muted/50 text-xs text-muted-foreground">
                <tr>
                  <th className="px-3 py-2 font-medium">Name</th>
                  <th className="px-3 py-2 font-medium">Type</th>
                  <th className="px-3 py-2 font-medium">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y">
                {s.params.map((p) => (
                  <tr key={p.name}>
                    <td className="whitespace-nowrap px-3 py-2 font-mono text-xs">
                      {p.name}
                      {p.required && <span className="ml-1 text-destructive">*</span>}
                    </td>
                    <td className="px-3 py-2 font-mono text-xs text-muted-foreground">{p.type}</td>
                    <td className="px-3 py-2 text-muted-foreground">
                      {p.description}
                      {p.options && (
                        <span className="mt-1 block font-mono text-xs">{p.options.join(" | ")}</span>
                      )}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </div>
      ))}
    </>
  );
}

function exampleRequest(e: EndpointDoc): string {
  let path = e.path;
  for (const p of e.params) if (p.in === "path") path = path.replace(`{${p.name}}`, p.example ?? p.name);
  if (e.id === "list-repos") path += "?sort=stars&per_page=5";
  const url = `${siteConfig.apiUrl}${path}`;
  if (e.method === "POST") {
    return `curl -X POST ${url} \\\n  -H "Content-Type: application/json" \\\n  -d '${(e.body ?? "{}").replace(/\n\s*/g, " ")}'`;
  }
  return `curl ${url}`;
}

function EndpointSection({ e }: { e: EndpointDoc }) {
  return (
    <section id={e.id} className="scroll-mt-24 border-t pt-10" aria-labelledby={`${e.id}-title`}>
      <div className="flex flex-wrap items-center gap-3">
        <MethodBadge method={e.method} />
        <code className="font-mono text-sm font-medium">{e.path}</code>
      </div>
      <h3 id={`${e.id}-title`} className="mt-3 text-xl font-semibold tracking-tight">
        {e.title}
      </h3>
      <p className="mt-2 text-muted-foreground">{e.description}</p>
      <ParamTable endpoint={e} />
      {e.body && (
        <div className="mt-5">
          <h4 className="mb-2 text-sm font-medium">Request body</h4>
          <CodeBlock code={e.body} title="application/json" />
        </div>
      )}
      <div className="mt-5 grid gap-4 xl:grid-cols-2">
        <div>
          <h4 className="mb-2 text-sm font-medium">Example request</h4>
          <CodeBlock code={exampleRequest(e)} title="cURL" />
        </div>
        <div>
          <h4 className="mb-2 text-sm font-medium">Example response</h4>
          <CodeBlock code={e.exampleResponse} title="JSON" />
        </div>
      </div>
      {e.errors.length > 0 && (
        <div className="mt-5">
          <h4 className="text-sm font-medium">Possible errors</h4>
          <ul className="mt-2 divide-y rounded-lg border text-sm">
            {e.errors.map((err) => (
              <li key={`${err.status}-${err.code}`} className="flex flex-wrap items-baseline gap-x-3 gap-y-1 px-3 py-2">
                <span className="font-mono text-xs font-semibold">{err.status}</span>
                <span className="font-mono text-xs text-muted-foreground">{err.code}</span>
                <span className="text-muted-foreground">{err.when}</span>
              </li>
            ))}
          </ul>
        </div>
      )}
    </section>
  );
}

function Sidebar() {
  return (
    <nav aria-label="API documentation" className="space-y-6 text-sm">
      <div>
        <p className="mb-2 font-mono text-[11px] uppercase tracking-[0.14em] text-muted-foreground">Getting started</p>
        <ul className="space-y-1">
          {guide.map((g) => (
            <li key={g.id}>
              <a href={`#${g.id}`} className="block rounded px-2 py-1 text-muted-foreground hover:bg-accent hover:text-foreground">
                {g.label}
              </a>
            </li>
          ))}
        </ul>
      </div>
      {groups.map((group) => (
        <div key={group}>
          <p className="mb-2 font-mono text-[11px] uppercase tracking-[0.14em] text-muted-foreground">{group}</p>
          <ul className="space-y-1">
            {endpoints
              .filter((e) => e.group === group)
              .map((e) => (
                <li key={e.id}>
                  <a
                    href={`#${e.id}`}
                    className="flex items-center gap-2 rounded px-2 py-1 text-muted-foreground hover:bg-accent hover:text-foreground"
                  >
                    <MethodBadge method={e.method} className="h-4 min-w-10 text-[10px]" />
                    <span className="truncate">{e.title}</span>
                  </a>
                </li>
              ))}
          </ul>
        </div>
      ))}
      <div>
        <p className="mb-2 font-mono text-[11px] uppercase tracking-[0.14em] text-muted-foreground">Tools</p>
        <ul className="space-y-1">
          <li>
            <a href="#playground" className="block rounded px-2 py-1 text-muted-foreground hover:bg-accent hover:text-foreground">
              Playground
            </a>
          </li>
          <li>
            <Link href="/docs/api/reference" className="block rounded px-2 py-1 text-muted-foreground hover:bg-accent hover:text-foreground">
              Interactive reference
            </Link>
          </li>
        </ul>
      </div>
    </nav>
  );
}

export default function ApiDocsPage() {
  const base = siteConfig.apiUrl;
  return (
    <Container className="py-14 md:py-20">
      <div className="max-w-3xl">
        <p className="font-mono text-xs font-medium uppercase tracking-[0.14em] text-brand">Developers</p>
        <h1 className="mt-3 text-4xl font-semibold tracking-tight sm:text-5xl">Sumox Studios API</h1>
        <p className="mt-4 text-lg text-muted-foreground">
          A free, public, read-only JSON API for the open-source work of Sumox Studios. No sign-up, no API key.
        </p>
        <div className="mt-6 flex flex-wrap gap-3">
          <Button asChild variant="brand">
            <a href="#playground">Open the playground</a>
          </Button>
          <Button asChild variant="outline">
            <Link href="/docs/api/reference">
              <BookOpenIcon aria-hidden="true" />
              Interactive reference
            </Link>
          </Button>
          <Button asChild variant="ghost">
            <a href={`${base}/v1/openapi.json`} target="_blank" rel="noopener noreferrer">
              openapi.json <ArrowUpRightIcon aria-hidden="true" />
            </a>
          </Button>
        </div>
      </div>

      <div className="mt-14 grid gap-12 lg:grid-cols-[220px_1fr]">
        <aside className="hidden lg:block">
          <div className="sticky top-24 max-h-[calc(100dvh-7rem)] overflow-y-auto pb-8">
            <Sidebar />
          </div>
        </aside>

        <div className="min-w-0 space-y-12">
          <section id="introduction" className="scroll-mt-24 space-y-4">
            <H2 id="introduction-h">Introduction</H2>
            <p className="text-muted-foreground">
              The API exposes public information about the{" "}
              <a href={siteConfig.githubUrl} className="inline-flex items-center gap-1 font-medium text-foreground underline-offset-4 hover:underline" target="_blank" rel="noopener noreferrer">
                <GitHubMark size={14} /> {siteConfig.githubOrg}
              </a>{" "}
              GitHub organization and its repositories, plus system endpoints and the contact form that powers this
              website. Data is fetched from GitHub, cached, and served in a consistent format. Private repositories are
              never exposed.
            </p>
          </section>

          <section id="base-url" className="scroll-mt-24 space-y-4">
            <H2 id="base-url-h">Base URL</H2>
            <p className="text-muted-foreground">All endpoints are versioned under <code className="font-mono text-foreground">/v1</code> and served over HTTPS.</p>
            <CodeBlock code={base} title="Base URL" />
          </section>

          <section id="authentication" className="scroll-mt-24 space-y-4">
            <H2 id="authentication-h">Authentication</H2>
            <p className="text-muted-foreground">
              None required. Every public endpoint can be called anonymously from servers, scripts and browsers (CORS is
              enabled for read requests from any origin).
            </p>
            <p className="text-muted-foreground">
              Optional API keys raise your rate limit. If you have one, send it in the{" "}
              <code className="font-mono text-foreground">X-API-Key</code> header. Requests with an invalid key are
              rejected with <code className="font-mono text-foreground">401 UNAUTHORIZED</code>.
            </p>
            <CodeBlock code={`curl ${base}/v1/repos \\\n  -H "X-API-Key: sk_sumox_..."`} title="Optional API key" />
          </section>

          <section id="rate-limits" className="scroll-mt-24 space-y-4">
            <H2 id="rate-limits-h">Rate limits</H2>
            <p className="text-muted-foreground">
              Requests are limited per client IP per minute (60 by default). Every response includes the current
              limit state:
            </p>
            <div className="overflow-x-auto rounded-lg border">
              <table className="w-full text-left text-sm">
                <tbody className="divide-y">
                  <tr><td className="px-3 py-2 font-mono text-xs">X-RateLimit-Limit</td><td className="px-3 py-2 text-muted-foreground">Requests allowed per minute.</td></tr>
                  <tr><td className="px-3 py-2 font-mono text-xs">X-RateLimit-Remaining</td><td className="px-3 py-2 text-muted-foreground">Requests left in the current window.</td></tr>
                  <tr><td className="px-3 py-2 font-mono text-xs">X-RateLimit-Reset</td><td className="px-3 py-2 text-muted-foreground">Seconds until the window resets.</td></tr>
                  <tr><td className="px-3 py-2 font-mono text-xs">Retry-After</td><td className="px-3 py-2 text-muted-foreground">Sent with 429 responses: seconds to wait before retrying.</td></tr>
                </tbody>
              </table>
            </div>
            <p className="text-muted-foreground">
              Health checks (<code className="font-mono text-foreground">/v1/health</code>) are not rate limited. The
              contact form has a separate, stricter hourly limit. GitHub data is cached for a few minutes, so polling
              faster than that returns the same result.
            </p>
          </section>

          <section id="response-format" className="scroll-mt-24 space-y-4">
            <H2 id="response-format-h">Response format</H2>
            <p className="text-muted-foreground">
              Every response is JSON with the same envelope. <code className="font-mono text-foreground">meta.cached</code>{" "}
              tells you whether the data came from the API cache; list endpoints add{" "}
              <code className="font-mono text-foreground">meta.pagination</code>.
            </p>
            <div className="grid gap-4 xl:grid-cols-2">
              <CodeBlock
                title="Success"
                code={`{
  "success": true,
  "data": {
    "name": "Sumox Studios",
    "github_url": "https://github.com/${siteConfig.githubOrg}"
  },
  "meta": {
    "api_version": "v1",
    "cached": false
  }
}`}
              />
              <CodeBlock
                title="Error"
                code={`{
  "success": false,
  "error": {
    "code": "NOT_FOUND",
    "message": "Repository not found"
  },
  "meta": {
    "api_version": "v1"
  }
}`}
              />
            </div>
          </section>

          <section id="errors" className="scroll-mt-24 space-y-4">
            <H2 id="errors-h">Errors</H2>
            <p className="text-muted-foreground">
              Errors use standard HTTP status codes and a machine-readable <code className="font-mono text-foreground">error.code</code>.
              Validation errors include a <code className="font-mono text-foreground">details</code> array with one entry per invalid field.
            </p>
            <div className="overflow-x-auto rounded-lg border">
              <table className="w-full text-left text-sm">
                <thead className="bg-muted/50 text-xs text-muted-foreground">
                  <tr><th className="px-3 py-2 font-medium">Status</th><th className="px-3 py-2 font-medium">Code</th><th className="px-3 py-2 font-medium">Meaning</th></tr>
                </thead>
                <tbody className="divide-y">
                  {[
                    ["400", "BAD_REQUEST", "Malformed request (e.g. invalid JSON)."],
                    ["401", "UNAUTHORIZED", "An invalid API key was supplied."],
                    ["404", "NOT_FOUND", "The resource or endpoint does not exist."],
                    ["405", "METHOD_NOT_ALLOWED", "The HTTP method is not supported by the endpoint."],
                    ["422", "VALIDATION_ERROR", "Parameters or body fields are invalid."],
                    ["429", "RATE_LIMITED", "Too many requests. Wait for Retry-After seconds."],
                    ["500", "INTERNAL_ERROR", "Unexpected server error. Details are never exposed."],
                    ["503", "UPSTREAM_UNAVAILABLE", "GitHub is unavailable and no cached data exists."],
                    ["503", "UPSTREAM_RATE_LIMITED", "The API's GitHub quota is exhausted for now."],
                    ["503", "SERVICE_UNAVAILABLE", "A dependency such as the database is unavailable."],
                  ].map(([s, c, m]) => (
                    <tr key={c}>
                      <td className="px-3 py-2 font-mono text-xs">{s}</td>
                      <td className="px-3 py-2 font-mono text-xs">{c}</td>
                      <td className="px-3 py-2 text-muted-foreground">{m}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </section>

          <div className="space-y-10">
            <H2 id="endpoints">Endpoints</H2>
            {endpoints.map((e) => (
              <EndpointSection key={e.id} e={e} />
            ))}
          </div>

          <section id="playground" className="scroll-mt-24 space-y-4 border-t pt-10">
            <H2 id="playground-h">API playground</H2>
            <p className="text-muted-foreground">
              Send real requests to <code className="font-mono text-foreground">{base}</code> from your browser and
              inspect the status code, headers and JSON response.
            </p>
            <ApiPlayground />
          </section>
        </div>
      </div>
    </Container>
  );
}
