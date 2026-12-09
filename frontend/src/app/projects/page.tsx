import { Suspense } from "react";
import type { Metadata } from "next";
import Link from "next/link";
import { SearchIcon } from "lucide-react";

import { DataUnavailable } from "@/components/github/data-unavailable";
import { GitHubMark } from "@/components/github/github-mark";
import { Container } from "@/components/layout/container";
import { Pagination } from "@/components/projects/pagination";
import { ProjectCard, ProjectGridSkeleton } from "@/components/projects/project-card";
import { ProjectFilters } from "@/components/projects/project-filters";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { api } from "@/lib/api";
import { siteConfig } from "@/lib/site";
import { formatNumber } from "@/lib/utils";

export const metadata: Metadata = {
  title: "Projects",
  description: "Explore the open-source projects of Sumox Studios, loaded live from GitHub.",
  alternates: { canonical: "/projects" },
  openGraph: { title: "Projects · Sumox Studios", url: "/projects" },
};

const PER_PAGE = 12;

type SearchParams = Record<string, string | string[] | undefined>;

function first(v: string | string[] | undefined): string | undefined {
  return Array.isArray(v) ? v[0] : v;
}

function normalize(sp: SearchParams) {
  const pageRaw = Number.parseInt(first(sp.page) ?? "1", 10);
  const sort = first(sp.sort);
  return {
    page: Number.isFinite(pageRaw) && pageRaw > 0 ? Math.min(pageRaw, 10_000) : 1,
    search: first(sp.search)?.slice(0, 100) || undefined,
    language: first(sp.language)?.slice(0, 50) || undefined,
    sort: sort && ["updated", "stars", "created", "name"].includes(sort) ? sort : "updated",
  };
}

async function FiltersLoader() {
  const stats = await api.organizationStats();
  const languages = stats.ok ? stats.data.languages.map((l) => l.name) : [];
  return <ProjectFilters languages={languages} />;
}

function FiltersSkeleton() {
  return (
    <div className="flex flex-col gap-3 md:flex-row">
      <Skeleton className="h-10 flex-1" />
      <div className="grid grid-cols-2 gap-3 md:flex">
        <Skeleton className="h-10 md:w-44" />
        <Skeleton className="h-10 md:w-44" />
      </div>
    </div>
  );
}

async function Results({ query }: { query: ReturnType<typeof normalize> }) {
  const res = await api.repositories({ ...query, per_page: PER_PAGE });
  if (!res.ok) {
    return <DataUnavailable title="Projects could not be loaded" message={res.message} />;
  }
  const pagination = res.meta.pagination;
  const total = pagination?.total ?? res.data.length;
  const filtered = Boolean(query.search || query.language);

  if (res.data.length === 0) {
    return (
      <div className="flex flex-col items-center rounded-xl border border-dashed px-6 py-16 text-center">
        <SearchIcon className="size-8 text-muted-foreground" aria-hidden="true" />
        <h2 className="mt-4 text-lg font-semibold">
          {filtered ? "No matching repositories" : query.page > 1 ? "This page is empty" : "No public repositories yet"}
        </h2>
        <p className="mt-2 max-w-sm text-sm text-muted-foreground">
          {filtered
            ? "Try a different search term or language."
            : "Check back soon or follow the organization on GitHub."}
        </p>
        {(filtered || query.page > 1) && (
          <Button asChild variant="outline" className="mt-6">
            <Link href="/projects">Show all projects</Link>
          </Button>
        )}
      </div>
    );
  }

  const params = new URLSearchParams();
  if (query.search) params.set("search", query.search);
  if (query.language) params.set("language", query.language);
  if (query.sort !== "updated") params.set("sort", query.sort);

  return (
    <>
      <p className="mb-4 text-sm text-muted-foreground" aria-live="polite">
        {formatNumber(total)} {total === 1 ? "repository" : "repositories"}
        {filtered && " found"}
      </p>
      <ul className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {res.data.map((repo) => (
          <li key={repo.id}>
            <ProjectCard repo={repo} />
          </li>
        ))}
      </ul>
      <Pagination page={pagination?.page ?? 1} totalPages={pagination?.total_pages ?? 1} params={params} />
    </>
  );
}

async function ProjectsContent({ searchParams }: { searchParams: Promise<SearchParams> }) {
  const query = normalize(await searchParams);
  return (
    <>
      <Suspense fallback={<FiltersSkeleton />}>
        <FiltersLoader />
      </Suspense>
      <div className="mt-8">
        <Suspense key={JSON.stringify(query)} fallback={<ProjectGridSkeleton count={6} />}>
          <Results query={query} />
        </Suspense>
      </div>
    </>
  );
}

export default function ProjectsPage({ searchParams }: PageProps<"/projects">) {
  return (
    <Container className="py-14 md:py-20">
      <div className="flex flex-col gap-6 md:flex-row md:items-end md:justify-between">
        <div>
          <p className="font-mono text-xs font-medium uppercase tracking-[0.14em] text-brand">Projects</p>
          <h1 className="mt-3 text-4xl font-semibold tracking-tight sm:text-5xl">Repository explorer</h1>
          <p className="mt-4 max-w-2xl text-lg text-muted-foreground">
            Every public repository in the {siteConfig.githubOrg} organization, live from GitHub.
          </p>
        </div>
        <Button asChild variant="outline">
          <a href={`${siteConfig.githubUrl}?tab=repositories`} target="_blank" rel="noopener noreferrer">
            <GitHubMark size={16} />
            View on GitHub
          </a>
        </Button>
      </div>
      <div className="mt-10">
        <Suspense
          fallback={
            <>
              <FiltersSkeleton />
              <div className="mt-8">
                <ProjectGridSkeleton count={6} />
              </div>
            </>
          }
        >
          <ProjectsContent searchParams={searchParams} />
        </Suspense>
      </div>
    </Container>
  );
}
