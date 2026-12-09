import Image from "next/image";
import Link from "next/link";
import { RepoIcon } from "@primer/octicons-react";
import { ArrowUpRightIcon } from "lucide-react";

import { DataUnavailable } from "@/components/github/data-unavailable";
import { GitHubMark } from "@/components/github/github-mark";
import { LanguageDot } from "@/components/github/language-dot";
import { ForkCount, StarCount } from "@/components/github/repo-meta";
import { Skeleton } from "@/components/ui/skeleton";
import { api } from "@/lib/api";
import { siteConfig } from "@/lib/site";
import { formatDate, formatNumber } from "@/lib/utils";

function CardFrame({ children }: { children: React.ReactNode }) {
  return (
    <div className="relative overflow-hidden rounded-2xl border bg-card shadow-xl shadow-black/5 dark:shadow-black/40">
      <div className="flex items-center justify-between border-b bg-muted/40 px-5 py-3">
        <a
          href={siteConfig.githubUrl}
          target="_blank"
          rel="noopener noreferrer"
          className="inline-flex items-center gap-2 font-mono text-xs text-muted-foreground transition-colors hover:text-foreground"
        >
          <GitHubMark size={18} label="GitHub" />
          github.com/{siteConfig.githubOrg}
        </a>
        <span className="inline-flex items-center gap-1.5 font-mono text-[11px] text-muted-foreground">
          <span className="relative flex size-1.5">
            <span className="absolute inline-flex size-full animate-ping rounded-full bg-success opacity-60" />
            <span className="relative inline-flex size-1.5 rounded-full bg-success" />
          </span>
          live
        </span>
      </div>
      {children}
    </div>
  );
}

/** Hero visual: the real Sumox-Studios GitHub organization with live repository data. */
export async function OrgCard() {
  const [org, repos] = await Promise.all([
    api.organization(),
    api.repositories({ sort: "pushed", per_page: 4 }),
  ]);

  if (!org.ok) {
    return (
      <CardFrame>
        <div className="p-5">
          <DataUnavailable message={org.message} />
        </div>
      </CardFrame>
    );
  }
  const o = org.data;
  const list = repos.ok ? repos.data : [];
  const total = repos.ok ? repos.meta.pagination?.total ?? o.public_repos : o.public_repos;

  return (
    <CardFrame>
      <div className="flex items-center gap-4 px-5 py-5">
        <Image
          src={o.avatar_url}
          alt={`${o.name} avatar`}
          width={64}
          height={64}
          className="size-14 rounded-xl border bg-muted sm:size-16"
          priority
        />
        <div className="min-w-0">
          <p className="truncate text-lg font-semibold tracking-tight">{o.name}</p>
          <p className="truncate text-sm text-muted-foreground">
            @{o.login} · {formatNumber(total)} public {total === 1 ? "repository" : "repositories"}
          </p>
          {o.description && <p className="mt-1 line-clamp-1 text-sm text-muted-foreground">{o.description}</p>}
        </div>
      </div>

      <div className="border-t">
        <p className="px-5 pb-1 pt-4 font-mono text-[11px] uppercase tracking-[0.14em] text-muted-foreground">
          Recently pushed
        </p>
        {list.length === 0 ? (
          <p className="px-5 pb-5 pt-2 text-sm text-muted-foreground">
            {repos.ok ? "No public repositories yet." : "Repository data is temporarily unavailable."}
          </p>
        ) : (
          <ul className="divide-y">
            {list.map((repo) => (
              <li key={repo.id}>
                <Link
                  href={`/projects/${encodeURIComponent(repo.name)}`}
                  className="flex items-center gap-3 px-5 py-3 transition-colors hover:bg-accent/60"
                >
                  <RepoIcon size={16} className="shrink-0 text-muted-foreground" aria-hidden="true" />
                  <span className="min-w-0 flex-1">
                    <span className="block truncate text-sm font-medium">{repo.name}</span>
                    <span className="mt-0.5 flex items-center gap-3 text-xs text-muted-foreground">
                      <LanguageDot language={repo.language} />
                      <StarCount count={repo.stars} />
                      <ForkCount count={repo.forks} />
                    </span>
                  </span>
                  <span className="hidden shrink-0 text-xs text-muted-foreground sm:block">
                    {formatDate(repo.pushed_at ?? repo.updated_at)}
                  </span>
                </Link>
              </li>
            ))}
          </ul>
        )}
      </div>

      <a
        href={o.github_url}
        target="_blank"
        rel="noopener noreferrer"
        className="flex items-center justify-between border-t bg-muted/30 px-5 py-3 text-sm font-medium transition-colors hover:bg-accent"
      >
        <span className="inline-flex items-center gap-2">
          <GitHubMark size={16} />
          View organization on GitHub
        </span>
        <ArrowUpRightIcon className="size-4" aria-hidden="true" />
      </a>
    </CardFrame>
  );
}

export function OrgCardSkeleton() {
  return (
    <CardFrame>
      <div className="flex items-center gap-4 px-5 py-5" aria-busy="true" aria-label="Loading GitHub organization">
        <Skeleton className="size-16 rounded-xl" />
        <div className="flex-1 space-y-2">
          <Skeleton className="h-5 w-40" />
          <Skeleton className="h-3.5 w-56" />
        </div>
      </div>
      <div className="space-y-4 border-t px-5 py-5">
        {Array.from({ length: 4 }, (_, i) => (
          <div key={i} className="flex items-center gap-3">
            <Skeleton className="size-4 rounded-sm" />
            <div className="flex-1 space-y-1.5">
              <Skeleton className="h-3.5 w-32" />
              <Skeleton className="h-3 w-44" />
            </div>
          </div>
        ))}
      </div>
    </CardFrame>
  );
}
