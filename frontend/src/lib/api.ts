import "server-only";

import type {
  ApiEnvelope,
  Languages,
  Meta,
  Organization,
  OrganizationStats,
  Readme,
  Release,
  Repository,
  RepositoryStats,
} from "@/types/api";

/**
 * Server-side client for the Sumox Studios API. Inside the Docker network the
 * frontend talks to the backend directly via API_INTERNAL_URL; GitHub is never
 * called from the frontend.
 */
const API_BASE = (
  process.env.API_INTERNAL_URL ??
  process.env.NEXT_PUBLIC_API_URL ??
  "http://localhost:8080"
).replace(/\/$/, "");

export type Result<T> =
  | { ok: true; data: T; meta: Meta }
  | { ok: false; status: number; code: string; message: string };

async function request<T>(path: string): Promise<Result<T>> {
  try {
    const res = await fetch(`${API_BASE}${path}`, {
      cache: "no-store",
      headers: { Accept: "application/json" },
      signal: AbortSignal.timeout(12_000),
    });
    const body = (await res.json().catch(() => null)) as ApiEnvelope<T> | null;
    if (!body) {
      return { ok: false, status: res.status, code: "BAD_RESPONSE", message: "Unexpected API response" };
    }
    if (body.success) return { ok: true, data: body.data, meta: body.meta };
    return { ok: false, status: res.status, code: body.error.code, message: body.error.message };
  } catch {
    return {
      ok: false,
      status: 503,
      code: "API_UNREACHABLE",
      message: "The Sumox Studios API could not be reached",
    };
  }
}

export interface RepoQuery {
  page?: number;
  per_page?: number;
  sort?: string;
  direction?: string;
  language?: string;
  search?: string;
}

function toQuery(q: RepoQuery): string {
  const params = new URLSearchParams();
  for (const [k, v] of Object.entries(q)) {
    if (v !== undefined && v !== null && v !== "") params.set(k, String(v));
  }
  const s = params.toString();
  return s ? `?${s}` : "";
}

const enc = encodeURIComponent;

export const api = {
  organization: () => request<Organization>("/v1/org"),
  organizationStats: () => request<OrganizationStats>("/v1/org/stats"),
  repositories: (q: RepoQuery = {}) => request<Repository[]>(`/v1/repos${toQuery(q)}`),
  repository: (name: string) => request<Repository>(`/v1/repos/${enc(name)}`),
  repositoryStats: (name: string) => request<RepositoryStats>(`/v1/repos/${enc(name)}/stats`),
  readme: (name: string) => request<Readme>(`/v1/repos/${enc(name)}/readme`),
  releases: (name: string) => request<Release[]>(`/v1/repos/${enc(name)}/releases`),
  languages: (name: string) => request<Languages>(`/v1/repos/${enc(name)}/languages`),
};
