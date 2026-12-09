import Link from "next/link";
import { CodeIcon, GitCommitIcon, RepoForkedIcon, RepoIcon, StarIcon } from "@primer/octicons-react";

import { DataUnavailable } from "@/components/github/data-unavailable";
import { LanguageDot } from "@/components/github/language-dot";
import { Skeleton } from "@/components/ui/skeleton";
import { api } from "@/lib/api";
import { languageColor } from "@/lib/languages";
import { formatDate, formatNumber } from "@/lib/utils";
import type { LanguageShare } from "@/types/api";

function StatTile({ icon, label, value }: { icon: React.ReactNode; label: string; value: string }) {
  return (
    <div className="rounded-xl border bg-card p-5">
      <div className="flex items-center gap-2 text-sm text-muted-foreground">
        {icon}
        {label}
      </div>
      <p className="mt-3 text-3xl font-semibold tabular-nums tracking-tight">{value}</p>
    </div>
  );
}

export function LanguageBar({ languages }: { languages: LanguageShare[] }) {
  if (languages.length === 0) {
    return <p className="text-sm text-muted-foreground">No languages detected yet.</p>;
  }
  return (
    <div>
      <div className="flex h-2.5 w-full gap-0.5 overflow-hidden rounded-full" role="img" aria-label="Language distribution">
        {languages.map((l) => (
          <span
            key={l.name}
            className="h-full first:rounded-l-full last:rounded-r-full"
            style={{ width: `${Math.max(l.percentage, 1.5)}%`, backgroundColor: languageColor(l.name) }}
            title={`${l.name} ${l.percentage}%`}
          />
        ))}
      </div>
      <ul className="mt-4 flex flex-wrap gap-x-5 gap-y-2 text-sm">
        {languages.map((l) => (
          <li key={l.name} className="flex items-center gap-1.5">
            <LanguageDot language={l.name} />
            <span className="text-muted-foreground tabular-nums">{l.percentage}%</span>
          </li>
        ))}
      </ul>
    </div>
  );
}

export async function GitHubStats() {
  const stats = await api.organizationStats();
  if (!stats.ok) return <DataUnavailable message={stats.message} />;
  const s = stats.data;

  return (
    <div className="grid gap-4 lg:grid-cols-[1.5fr_1fr]">
      <div className="grid gap-4">
        <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
          <StatTile icon={<RepoIcon size={16} />} label="Public repos" value={formatNumber(s.public_repos)} />
          <StatTile icon={<StarIcon size={16} />} label="Total stars" value={formatNumber(s.total_stars)} />
          <StatTile icon={<RepoForkedIcon size={16} />} label="Total forks" value={formatNumber(s.total_forks)} />
          <StatTile icon={<CodeIcon size={16} />} label="Languages" value={formatNumber(s.languages.length)} />
        </div>
        <div className="rounded-xl border bg-card p-5">
          <h3 className="text-sm font-medium">Primary languages across public repositories</h3>
          <div className="mt-4">
            <LanguageBar languages={s.languages} />
          </div>
        </div>
      </div>

      <div className="rounded-xl border bg-card p-5">
        <h3 className="flex items-center gap-2 text-sm font-medium">
          <GitCommitIcon size={16} aria-hidden="true" />
          Latest repository updates
        </h3>
        {s.recently_updated.length === 0 ? (
          <p className="mt-4 text-sm text-muted-foreground">No public activity yet.</p>
        ) : (
          <ol className="mt-4 space-y-1">
            {s.recently_updated.map((r) => (
              <li key={r.name}>
                <Link
                  href={`/projects/${encodeURIComponent(r.name)}`}
                  className="-mx-2 flex items-center justify-between gap-3 rounded-md px-2 py-2 transition-colors hover:bg-accent"
                >
                  <span className="min-w-0">
                    <span className="block truncate text-sm font-medium">{r.name}</span>
                    <span className="text-xs text-muted-foreground">
                      <LanguageDot language={r.language} />
                    </span>
                  </span>
                  <time className="shrink-0 text-xs text-muted-foreground" dateTime={r.pushed_at ?? r.updated_at}>
                    {formatDate(r.pushed_at ?? r.updated_at)}
                  </time>
                </Link>
              </li>
            ))}
          </ol>
        )}
      </div>
    </div>
  );
}

export function GitHubStatsSkeleton() {
  return (
    <div className="grid gap-4 lg:grid-cols-[1.5fr_1fr]" aria-busy="true" aria-label="Loading statistics">
      <div className="grid gap-4">
        <div className="grid grid-cols-2 gap-4 md:grid-cols-4">
          {Array.from({ length: 4 }, (_, i) => (
            <div key={i} className="rounded-xl border bg-card p-5">
              <Skeleton className="h-4 w-24" />
              <Skeleton className="mt-4 h-8 w-14" />
            </div>
          ))}
        </div>
        <div className="rounded-xl border bg-card p-5">
          <Skeleton className="h-4 w-64" />
          <Skeleton className="mt-5 h-2.5 w-full rounded-full" />
        </div>
      </div>
      <div className="space-y-3 rounded-xl border bg-card p-5">
        <Skeleton className="h-4 w-44" />
        {Array.from({ length: 5 }, (_, i) => (
          <Skeleton key={i} className="h-9 w-full" />
        ))}
      </div>
    </div>
  );
}

/** Live list of languages used across the organization (for the technology section). */
export async function LiveLanguages() {
  const stats = await api.organizationStats();
  if (!stats.ok) {
    return <p className="text-sm text-muted-foreground">Language data is temporarily unavailable.</p>;
  }
  if (stats.data.languages.length === 0) {
    return <p className="text-sm text-muted-foreground">No languages detected in public repositories yet.</p>;
  }
  return (
    <ul className="flex flex-wrap gap-2">
      {stats.data.languages.map((l) => (
        <li key={l.name} className="rounded-full border bg-card px-3 py-1.5 text-sm">
          <LanguageDot language={l.name} />
          <span className="ml-2 text-xs text-muted-foreground">
            {l.repositories} {l.repositories === 1 ? "repo" : "repos"}
          </span>
        </li>
      ))}
    </ul>
  );
}
