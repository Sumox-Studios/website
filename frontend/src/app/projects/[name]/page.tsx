import { Suspense } from "react";
import type { Metadata } from "next";
import Image from "next/image";
import Link from "next/link";
import { notFound } from "next/navigation";
import {
  ArchiveIcon,
  BookIcon,
  EyeIcon,
  GitBranchIcon,
  IssueOpenedIcon,
  LawIcon,
  LinkExternalIcon,
  RepoForkedIcon,
  RepoIcon,
  StarIcon,
  TagIcon,
} from "@primer/octicons-react";
import { ArrowLeftIcon, CalendarIcon, HistoryIcon } from "lucide-react";

import { DataUnavailable } from "@/components/github/data-unavailable";
import { GitHubMark } from "@/components/github/github-mark";
import { Container } from "@/components/layout/container";
import { Readme } from "@/components/projects/readme";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { api } from "@/lib/api";
import { languageColor } from "@/lib/languages";
import { siteConfig } from "@/lib/site";
import { formatBytes, formatDate, formatKilobytes, formatNumber } from "@/lib/utils";
import type { Repository } from "@/types/api";

export async function generateMetadata({ params }: PageProps<"/projects/[name]">): Promise<Metadata> {
  const { name } = await params;
  const repo = await api.repository(name);
  if (!repo.ok) {
    return { title: repo.status === 404 ? "Project not found" : name, robots: { index: false } };
  }
  const description = repo.data.description ?? `${repo.data.name}, an open-source project by Sumox Studios.`;
  const path = `/projects/${encodeURIComponent(repo.data.name)}`;
  return {
    title: repo.data.name,
    description,
    alternates: { canonical: path },
    openGraph: { title: `${repo.data.name} · Sumox Studios`, description, url: path },
    twitter: { title: `${repo.data.name} · Sumox Studios`, description },
  };
}

function Stat({ icon, label, value }: { icon: React.ReactNode; label: string; value: string }) {
  return (
    <div className="rounded-xl border bg-card px-4 py-3">
      <dt className="flex items-center gap-1.5 text-xs text-muted-foreground">
        {icon}
        {label}
      </dt>
      <dd className="mt-1 text-xl font-semibold tabular-nums">{value}</dd>
    </div>
  );
}

async function ReadmeSection({ name }: { name: string }) {
  const readme = await api.readme(name);
  if (!readme.ok) {
    if (readme.status === 404) {
      return (
        <div className="flex flex-col items-center px-6 py-14 text-center text-muted-foreground">
          <BookIcon size={24} aria-hidden="true" />
          <p className="mt-3 text-sm">This repository does not have a README yet.</p>
        </div>
      );
    }
    return (
      <div className="p-6">
        <DataUnavailable title="README could not be loaded" message={readme.message} />
      </div>
    );
  }
  return (
    <div className="px-6 py-8 sm:px-8">
      <Readme content={readme.data.content} rawBaseUrl={readme.data.raw_base_url} htmlUrl={readme.data.html_url} />
    </div>
  );
}

function ReadmeSkeleton() {
  return (
    <div className="space-y-3 px-6 py-8 sm:px-8" aria-busy="true" aria-label="Loading README">
      <Skeleton className="h-7 w-1/3" />
      <Skeleton className="h-4 w-full" />
      <Skeleton className="h-4 w-5/6" />
      <Skeleton className="h-4 w-4/6" />
      <Skeleton className="mt-6 h-32 w-full" />
    </div>
  );
}

async function LanguagesSection({ name }: { name: string }) {
  const res = await api.languages(name);
  if (!res.ok) return <p className="text-sm text-muted-foreground">Language data unavailable.</p>;
  const langs = res.data.languages;
  if (langs.length === 0) return <p className="text-sm text-muted-foreground">No languages detected.</p>;
  return (
    <div>
      <div className="flex h-2 w-full gap-0.5 overflow-hidden rounded-full" role="img" aria-label="Language breakdown">
        {langs.map((l) => (
          <span
            key={l.name}
            style={{ width: `${Math.max(l.percentage, 1)}%`, backgroundColor: languageColor(l.name) }}
            title={`${l.name} ${l.percentage}%`}
          />
        ))}
      </div>
      <ul className="mt-3 space-y-1.5 text-sm">
        {langs.slice(0, 8).map((l) => (
          <li key={l.name} className="flex items-center justify-between gap-2">
            <span className="flex items-center gap-2">
              <span className="size-2.5 rounded-full" style={{ backgroundColor: languageColor(l.name) }} aria-hidden="true" />
              {l.name}
            </span>
            <span className="text-xs tabular-nums text-muted-foreground" title={formatBytes(l.bytes)}>
              {l.percentage}%
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}

async function ReleaseSection({ name }: { name: string }) {
  const res = await api.releases(name);
  if (!res.ok) return <p className="text-sm text-muted-foreground">Release data unavailable.</p>;
  const latest = res.data.find((r) => !r.prerelease) ?? res.data[0];
  if (!latest) return <p className="text-sm text-muted-foreground">No releases published.</p>;
  return (
    <div>
      <a
        href={latest.html_url}
        target="_blank"
        rel="noopener noreferrer"
        className="group flex items-start gap-2 rounded-md transition-colors"
      >
        <TagIcon size={16} className="mt-0.5 text-success" aria-hidden="true" />
        <span>
          <span className="flex flex-wrap items-center gap-2 font-medium group-hover:underline">
            {latest.name}
            <Badge variant="outline">{latest.prerelease ? "Pre-release" : "Latest"}</Badge>
          </span>
          <span className="mt-0.5 block font-mono text-xs text-muted-foreground">
            {latest.tag_name} · {formatDate(latest.published_at ?? latest.created_at)}
          </span>
        </span>
      </a>
      {res.data.length > 1 && (
        <p className="mt-3 text-xs text-muted-foreground">
          {res.data.length} releases published
        </p>
      )}
    </div>
  );
}

function SidebarCard({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="rounded-xl border bg-card p-5">
      <h2 className="mb-4 text-sm font-semibold">{title}</h2>
      {children}
    </section>
  );
}

function RepoView({ repo }: { repo: Repository }) {
  const jsonLd = {
    "@context": "https://schema.org",
    "@type": "SoftwareSourceCode",
    name: repo.name,
    description: repo.description ?? undefined,
    codeRepository: repo.html_url,
    programmingLanguage: repo.language ?? undefined,
    license: repo.license?.spdx_id ? `https://spdx.org/licenses/${repo.license.spdx_id}` : undefined,
    dateCreated: repo.created_at,
    dateModified: repo.pushed_at ?? repo.updated_at,
    author: { "@type": "Organization", name: siteConfig.name, url: siteConfig.url },
  };

  return (
    <>
      <script type="application/ld+json" dangerouslySetInnerHTML={{ __html: JSON.stringify(jsonLd) }} />
      <header className="flex flex-col gap-6 md:flex-row md:items-start md:justify-between">
        <div className="flex items-start gap-4">
          <Image
            src={repo.owner_avatar_url}
            alt={`${repo.owner_login} avatar`}
            width={56}
            height={56}
            className="size-14 rounded-xl border bg-muted"
          />
          <div className="min-w-0">
            <p className="flex items-center gap-1.5 font-mono text-sm text-muted-foreground">
              <RepoIcon size={14} aria-hidden="true" />
              {repo.owner_login} /
            </p>
            <h1 className="mt-1 break-words text-3xl font-semibold tracking-tight sm:text-4xl">{repo.name}</h1>
            <p className="mt-3 max-w-2xl text-muted-foreground">
              {repo.description ?? "No description provided."}
            </p>
            <div className="mt-4 flex flex-wrap gap-1.5">
              {repo.fork && <Badge variant="outline"><RepoForkedIcon size={12} /> Fork</Badge>}
              {repo.archived && <Badge variant="outline"><ArchiveIcon size={12} /> Archived</Badge>}
              {repo.is_template && <Badge variant="outline">Template</Badge>}
              {repo.topics.map((t) => (
                <Badge key={t} variant="topic">{t}</Badge>
              ))}
            </div>
          </div>
        </div>
        <div className="flex shrink-0 flex-wrap gap-2">
          {repo.homepage && (
            <Button asChild variant="outline">
              <a href={repo.homepage} target="_blank" rel="noopener noreferrer">
                <LinkExternalIcon size={16} />
                Website
              </a>
            </Button>
          )}
          <Button asChild>
            <a href={repo.html_url} target="_blank" rel="noopener noreferrer">
              <GitHubMark size={16} inverse />
              View on GitHub
            </a>
          </Button>
        </div>
      </header>

      <dl className="mt-8 grid grid-cols-2 gap-3 sm:grid-cols-4">
        <Stat icon={<StarIcon size={14} />} label="Stars" value={formatNumber(repo.stars)} />
        <Stat icon={<RepoForkedIcon size={14} />} label="Forks" value={formatNumber(repo.forks)} />
        <Stat icon={<IssueOpenedIcon size={14} />} label="Open issues" value={formatNumber(repo.open_issues)} />
        <Stat icon={<EyeIcon size={14} />} label="Watchers" value={formatNumber(repo.watchers)} />
      </dl>

      <div className="mt-8 grid gap-6 lg:grid-cols-[1fr_300px]">
        <section className="min-w-0 overflow-hidden rounded-xl border bg-card" aria-label="README">
          <div className="flex items-center gap-2 border-b px-6 py-3 text-sm font-medium">
            <BookIcon size={16} aria-hidden="true" />
            README
          </div>
          <Suspense fallback={<ReadmeSkeleton />}>
            <ReadmeSection name={repo.name} />
          </Suspense>
        </section>

        <aside className="space-y-4">
          <SidebarCard title="About">
            <dl className="space-y-3 text-sm">
              {repo.language && (
                <div className="flex items-center justify-between gap-2">
                  <dt className="text-muted-foreground">Language</dt>
                  <dd className="flex items-center gap-1.5">
                    <span className="size-2.5 rounded-full" style={{ backgroundColor: languageColor(repo.language) }} aria-hidden="true" />
                    {repo.language}
                  </dd>
                </div>
              )}
              <div className="flex items-center justify-between gap-2">
                <dt className="flex items-center gap-1.5 text-muted-foreground"><GitBranchIcon size={14} /> Branch</dt>
                <dd className="font-mono text-xs">{repo.default_branch}</dd>
              </div>
              {repo.license?.name && (
                <div className="flex items-center justify-between gap-2">
                  <dt className="flex items-center gap-1.5 text-muted-foreground"><LawIcon size={14} /> License</dt>
                  <dd className="text-right">{repo.license.spdx_id && repo.license.spdx_id !== "NOASSERTION" ? repo.license.spdx_id : repo.license.name}</dd>
                </div>
              )}
              <div className="flex items-center justify-between gap-2">
                <dt className="flex items-center gap-1.5 text-muted-foreground"><CalendarIcon className="size-3.5" /> Created</dt>
                <dd>{formatDate(repo.created_at)}</dd>
              </div>
              <div className="flex items-center justify-between gap-2">
                <dt className="flex items-center gap-1.5 text-muted-foreground"><HistoryIcon className="size-3.5" /> Updated</dt>
                <dd>{formatDate(repo.pushed_at ?? repo.updated_at)}</dd>
              </div>
              <div className="flex items-center justify-between gap-2">
                <dt className="text-muted-foreground">Size</dt>
                <dd>{formatKilobytes(repo.size_kb)}</dd>
              </div>
            </dl>
          </SidebarCard>
          <SidebarCard title="Latest release">
            <Suspense fallback={<Skeleton className="h-10 w-full" />}>
              <ReleaseSection name={repo.name} />
            </Suspense>
          </SidebarCard>
          <SidebarCard title="Languages">
            <Suspense fallback={<Skeleton className="h-16 w-full" />}>
              <LanguagesSection name={repo.name} />
            </Suspense>
          </SidebarCard>
          <a
            href={repo.html_url}
            target="_blank"
            rel="noopener noreferrer"
            className="flex items-center gap-3 rounded-xl border bg-card p-4 text-sm transition-colors hover:bg-accent"
          >
            <GitHubMark size={24} />
            <span>
              <span className="block font-medium">{repo.full_name}</span>
              <span className="text-xs text-muted-foreground">Source code on GitHub</span>
            </span>
          </a>
        </aside>
      </div>
    </>
  );
}

async function RepoDetail({ params }: { params: PageProps<"/projects/[name]">["params"] }) {
  const { name } = await params;
  const repo = await api.repository(name);
  if (!repo.ok) {
    if (repo.status === 404) notFound();
    return <DataUnavailable title="This project could not be loaded" message={repo.message} />;
  }
  return <RepoView repo={repo.data} />;
}

function DetailSkeleton() {
  return (
    <div aria-busy="true" aria-label="Loading project">
      <div className="flex items-start gap-4">
        <Skeleton className="size-14 rounded-xl" />
        <div className="flex-1 space-y-3">
          <Skeleton className="h-4 w-32" />
          <Skeleton className="h-9 w-64" />
          <Skeleton className="h-4 w-full max-w-xl" />
        </div>
      </div>
      <div className="mt-8 grid grid-cols-2 gap-3 sm:grid-cols-4">
        {Array.from({ length: 4 }, (_, i) => (
          <Skeleton key={i} className="h-[74px] rounded-xl" />
        ))}
      </div>
      <div className="mt-8 grid gap-6 lg:grid-cols-[1fr_300px]">
        <Skeleton className="h-96 rounded-xl" />
        <div className="space-y-4">
          <Skeleton className="h-56 rounded-xl" />
          <Skeleton className="h-24 rounded-xl" />
        </div>
      </div>
    </div>
  );
}

export default function ProjectPage({ params }: PageProps<"/projects/[name]">) {
  return (
    <Container className="py-10 md:py-14">
      <Link
        href="/projects"
        className="mb-8 inline-flex items-center gap-1.5 text-sm text-muted-foreground transition-colors hover:text-foreground"
      >
        <ArrowLeftIcon className="size-4" aria-hidden="true" />
        All projects
      </Link>
      <Suspense fallback={<DetailSkeleton />}>
        <RepoDetail params={params} />
      </Suspense>
    </Container>
  );
}
