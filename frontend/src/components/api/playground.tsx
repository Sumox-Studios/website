"use client";

import { useState } from "react";
import { LoaderCircleIcon, PlayIcon } from "lucide-react";

import { CopyButton } from "@/components/api/copy-button";
import { MethodBadge } from "@/components/api/method-badge";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import { buildUrl, endpoints, type HttpMethod } from "@/lib/endpoints";
import { siteConfig } from "@/lib/site";
import { cn } from "@/lib/utils";

interface PlaygroundResult {
  status: number;
  statusText: string;
  durationMs: number;
  body: string;
  headers: [string, string][];
}

const SHOWN_HEADERS = [
  "content-type",
  "cache-control",
  "x-ratelimit-limit",
  "x-ratelimit-remaining",
  "x-ratelimit-reset",
  "x-request-id",
  "retry-after",
];

/** Performs the request and measures its duration (kept outside the component). */
async function timedFetch(url: string, init: RequestInit) {
  const started = performance.now();
  const res = await fetch(url, init);
  const text = await res.text();
  return { res, text, durationMs: Math.round(performance.now() - started) };
}

function defaults(id: string): Record<string, string> {
  const ep = endpoints.find((e) => e.id === id);
  const values: Record<string, string> = {};
  for (const p of ep?.params ?? []) if (p.in === "path" && p.example) values[p.name] = p.example;
  return values;
}

export function ApiPlayground() {
  const [method, setMethod] = useState<HttpMethod>("GET");
  const [endpointId, setEndpointId] = useState("list-repos");
  const [values, setValues] = useState<Record<string, string>>(() => defaults("list-repos"));
  const [body, setBody] = useState("");
  const [loading, setLoading] = useState(false);
  const [result, setResult] = useState<PlaygroundResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  const available = endpoints.filter((e) => e.method === method);
  const endpoint = endpoints.find((e) => e.id === endpointId) ?? available[0];
  const url = buildUrl(siteConfig.apiUrl, endpoint, values);
  const missingPath = endpoint.params.some((p) => p.in === "path" && !(values[p.name] ?? "").trim());

  function selectEndpoint(id: string) {
    const ep = endpoints.find((e) => e.id === id);
    setEndpointId(id);
    setValues(defaults(id));
    setBody(ep?.body ?? "");
    setResult(null);
    setError(null);
  }

  function selectMethod(m: HttpMethod) {
    setMethod(m);
    const first = endpoints.find((e) => e.method === m);
    if (first) selectEndpoint(first.id);
  }

  async function execute() {
    setLoading(true);
    setError(null);
    try {
      const init: RequestInit = { method: endpoint.method, headers: { Accept: "application/json" } };
      if (endpoint.method === "POST") {
        try {
          JSON.parse(body);
        } catch {
          setError("The request body is not valid JSON.");
          setLoading(false);
          return;
        }
        init.headers = { ...init.headers, "Content-Type": "application/json" };
        init.body = body;
      }
      const { res, text, durationMs } = await timedFetch(url, init);
      let pretty = text;
      try {
        pretty = JSON.stringify(JSON.parse(text), null, 2);
      } catch {
        /* not JSON: show raw text */
      }
      const headers: [string, string][] = [];
      res.headers.forEach((v, k) => {
        if (SHOWN_HEADERS.includes(k.toLowerCase())) headers.push([k, v]);
      });
      setResult({
        status: res.status,
        statusText: res.statusText,
        durationMs,
        body: pretty,
        headers,
      });
    } catch {
      setResult(null);
      setError("The request failed. The API may be unreachable from your network, or blocked by the browser.");
    } finally {
      setLoading(false);
    }
  }

  const statusTone =
    result && result.status < 300
      ? "text-emerald-600 dark:text-emerald-400"
      : result && result.status < 500
        ? "text-amber-600 dark:text-amber-400"
        : "text-destructive";

  return (
    <div className="overflow-hidden rounded-xl border bg-card">
      <div className="grid gap-4 border-b p-5 md:grid-cols-[140px_1fr]">
        <div className="space-y-2">
          <Label htmlFor="pg-method">Method</Label>
          <Select value={method} onValueChange={(v) => selectMethod(v as HttpMethod)}>
            <SelectTrigger id="pg-method" className="font-mono">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="GET">GET</SelectItem>
              <SelectItem value="POST">POST</SelectItem>
            </SelectContent>
          </Select>
        </div>
        <div className="space-y-2">
          <Label htmlFor="pg-endpoint">Endpoint</Label>
          <Select value={endpoint.id} onValueChange={selectEndpoint}>
            <SelectTrigger id="pg-endpoint" className="font-mono">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              {available.map((e) => (
                <SelectItem key={e.id} value={e.id} className="font-mono">
                  {e.path}
                </SelectItem>
              ))}
            </SelectContent>
          </Select>
        </div>
      </div>

      {(endpoint.params.length > 0 || endpoint.method === "POST") && (
        <div className="space-y-4 border-b p-5">
          {endpoint.params.length > 0 && (
            <div className="grid gap-4 sm:grid-cols-2">
              {endpoint.params.map((p) => (
                <div key={p.name} className="space-y-1.5">
                  <Label htmlFor={`pg-${p.name}`} className="font-mono text-xs">
                    {p.name}
                    <span className="font-sans font-normal text-muted-foreground">
                      {p.in}
                      {p.required ? " · required" : ""}
                    </span>
                  </Label>
                  {p.options ? (
                    <Select
                      value={values[p.name] || "__unset__"}
                      onValueChange={(v) => setValues((s) => ({ ...s, [p.name]: v === "__unset__" ? "" : v }))}
                    >
                      <SelectTrigger id={`pg-${p.name}`}>
                        <SelectValue />
                      </SelectTrigger>
                      <SelectContent>
                        <SelectItem value="__unset__">(default)</SelectItem>
                        {p.options.map((o) => (
                          <SelectItem key={o} value={o}>
                            {o}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                  ) : (
                    <Input
                      id={`pg-${p.name}`}
                      value={values[p.name] ?? ""}
                      placeholder={p.example ?? p.type}
                      onChange={(e) => setValues((s) => ({ ...s, [p.name]: e.target.value }))}
                    />
                  )}
                </div>
              ))}
            </div>
          )}
          {endpoint.method === "POST" && (
            <div className="space-y-1.5">
              <Label htmlFor="pg-body">Request body (JSON)</Label>
              <Textarea
                id="pg-body"
                value={body}
                onChange={(e) => setBody(e.target.value)}
                rows={7}
                className="font-mono text-xs"
                spellCheck={false}
              />
              <p className="text-xs text-muted-foreground">
                This sends a real message. Only use it for genuine inquiries.
              </p>
            </div>
          )}
        </div>
      )}

      <div className="flex flex-col gap-3 border-b bg-muted/30 p-5 sm:flex-row sm:items-center">
        <div className="flex min-w-0 flex-1 items-center gap-2 rounded-md border bg-background px-3 py-2">
          <MethodBadge method={endpoint.method} />
          <code className="truncate font-mono text-xs sm:text-sm" title={url}>
            {url}
          </code>
          <span className="ml-auto">
            <CopyButton value={url} label="Copy request URL" />
          </span>
        </div>
        <Button onClick={execute} disabled={loading || missingPath} variant="brand" className="sm:w-32">
          {loading ? <LoaderCircleIcon className="animate-spin" aria-hidden="true" /> : <PlayIcon aria-hidden="true" />}
          Send
        </Button>
      </div>

      <div className="p-5" aria-live="polite">
        {error && <p className="text-sm text-destructive">{error}</p>}
        {!error && !result && (
          <p className="text-sm text-muted-foreground">
            Press <span className="font-medium text-foreground">Send</span> to call the live API. The response appears
            here.
          </p>
        )}
        {result && (
          <div className="space-y-4">
            <div className="flex flex-wrap items-center gap-3 text-sm">
              <span className={cn("font-mono font-semibold", statusTone)}>
                {result.status} {result.statusText}
              </span>
              <Badge variant="outline">{result.durationMs} ms</Badge>
              <span className="ml-auto">
                <CopyButton value={result.body} label="Copy response JSON" />
              </span>
            </div>
            {result.headers.length > 0 && (
              <dl className="grid gap-x-4 gap-y-1 rounded-md border bg-muted/30 p-3 font-mono text-xs sm:grid-cols-[auto_1fr]">
                {result.headers.map(([k, v]) => (
                  <div key={k} className="contents">
                    <dt className="text-muted-foreground">{k}</dt>
                    <dd className="break-all">{v}</dd>
                  </div>
                ))}
              </dl>
            )}
            <pre className="max-h-[480px] overflow-auto rounded-md border bg-muted/40 p-4 font-mono text-xs leading-relaxed dark:bg-black/30">
              <code>{result.body}</code>
            </pre>
          </div>
        )}
      </div>
    </div>
  );
}
