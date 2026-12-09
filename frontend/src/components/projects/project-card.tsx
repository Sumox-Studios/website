import Link from "next/link";
import { ArchiveIcon, LinkExternalIcon, RepoForkedIcon, RepoIcon } from "@primer/octicons-react";

import { GitHubMark } from "@/components/github/github-mark";
import { LanguageDot } from "@/components/github/language-dot";
import { ForkCount, StarCount } from "@/components/github/repo-meta";
import { Badge } from "@/components/ui/badge";
import { Skeleton } from "@/components/ui/skeleton";
import { cn, formatDate } from "@/lib/utils";
import type { Repository } from "@/types/api";

export function ProjectCard({ repo, className }: { repo: Repository; className?: string }) {
  return (
    <article
      className={cn(
        "group relative flex h-full flex-col rounded-xl border bg-card p-5 shadow-xs transition-[border-color,box-shadow,transform] duration-200 hover:-translate-y-0.5 hover:border-foreground/20 hover:shadow-md",
        className,
      )}
    >
      <div className="flex items-start justify-between gap-3">
        <div className="flex min-w-0 items-center gap-2">
          {repo.fork ? (
            <RepoForkedIcon size={16} className="shrink-0 text-muted-foreground" aria-label="Fork" />
          ) : (
            <RepoIcon size={16} className="shrink-0 text-muted-foreground" aria-label="Repository" />
          )}
          <h3 className="truncate font-semibold tracking-tight">
            <Link
              href={`/projects/${encodeURIComponent(repo.name)}`}
              className="outline-none after:absolute after:inset-0 after:rounded-xl focus-visible:after:ring-[3px] focus-visible:after:ring-ring/50"
            >
              {repo.name}
            </Link>
          </h3>
        </div>
        <a
          href={repo.html_url}
          target="_blank"
          rel="noopener noreferrer"
          className="relative z-10 -m-1 rounded-md p-1 opacity-70 transition-opacity hover:opacity-100 focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50"
          aria-label={`View ${repo.name} on GitHub`}
          title="View on GitHub"
        >
          <GitHubMark size={16} />
        </a>
      </div>

      <p className="mt-3 line-clamp-2 min-h-10 text-sm text-muted-foreground">
        {repo.description ?? <span className="italic">No description provided.</span>}
      </p>

      {(repo.topics.length > 0 || repo.archived) && (
        <div className="mt-4 flex flex-wrap gap-1.5">
          {repo.archived && (
            <Badge variant="outline" className="gap-1">
              <ArchiveIcon size={12} aria-hidden="true" /> Archived
            </Badge>
          )}
          {repo.topics.slice(0, 4).map((topic) => (
            <Badge key={topic} variant="topic">
              {topic}
            </Badge>
          ))}
          {repo.topics.length > 4 && <Badge variant="outline">+{repo.topics.length - 4}</Badge>}
        </div>
      )}

      <div className="mt-auto flex flex-wrap items-center gap-x-4 gap-y-2 pt-5 text-xs text-muted-foreground">
        <LanguageDot language={repo.language} />
        <StarCount count={repo.stars} />
        <ForkCount count={repo.forks} />
        <span className="ml-auto">Updated {formatDate(repo.pushed_at ?? repo.updated_at)}</span>
        {repo.homepage && (
          <a
            href={repo.homepage}
            target="_blank"
            rel="noopener noreferrer"
            className="relative z-10 inline-flex items-center gap-1 hover:text-foreground"
            aria-label={`${repo.name} website`}
          >
            <LinkExternalIcon size={12} aria-hidden="true" />
          </a>
        )}
      </div>
    </article>
  );
}

export function ProjectCardSkeleton() {
  return (
    <div className="flex h-full flex-col rounded-xl border bg-card p-5">
      <div className="flex items-center gap-2">
        <Skeleton className="size-4 rounded-sm" />
        <Skeleton className="h-4 w-36" />
      </div>
      <Skeleton className="mt-4 h-3.5 w-full" />
      <Skeleton className="mt-2 h-3.5 w-2/3" />
      <div className="mt-4 flex gap-1.5">
        <Skeleton className="h-5 w-14 rounded-full" />
        <Skeleton className="h-5 w-16 rounded-full" />
      </div>
      <div className="mt-6 flex gap-4">
        <Skeleton className="h-3 w-16" />
        <Skeleton className="h-3 w-8" />
        <Skeleton className="h-3 w-8" />
      </div>
    </div>
  );
}

export function ProjectGridSkeleton({ count = 6 }: { count?: number }) {
  return (
    <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3" aria-busy="true" aria-label="Loading projects">
      {Array.from({ length: count }, (_, i) => (
        <ProjectCardSkeleton key={i} />
      ))}
    </div>
  );
}
