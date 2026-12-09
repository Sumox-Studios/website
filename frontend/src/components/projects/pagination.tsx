import Link from "next/link";
import { ChevronLeftIcon, ChevronRightIcon } from "lucide-react";

import { cn } from "@/lib/utils";

function pageHref(base: URLSearchParams, page: number) {
  const params = new URLSearchParams(base);
  if (page <= 1) params.delete("page");
  else params.set("page", String(page));
  const qs = params.toString();
  return qs ? `/projects?${qs}` : "/projects";
}

function pageNumbers(current: number, total: number): (number | "…")[] {
  if (total <= 7) return Array.from({ length: total }, (_, i) => i + 1);
  const pages: (number | "…")[] = [1];
  const start = Math.max(2, current - 1);
  const end = Math.min(total - 1, current + 1);
  if (start > 2) pages.push("…");
  for (let p = start; p <= end; p++) pages.push(p);
  if (end < total - 1) pages.push("…");
  pages.push(total);
  return pages;
}

const itemClass =
  "inline-flex h-9 min-w-9 items-center justify-center gap-1 rounded-md border px-3 text-sm font-medium transition-colors hover:bg-accent";

export function Pagination({
  page,
  totalPages,
  params,
}: {
  page: number;
  totalPages: number;
  params: URLSearchParams;
}) {
  if (totalPages <= 1) return null;
  return (
    <nav aria-label="Pagination" className="mt-10 flex flex-wrap items-center justify-center gap-2">
      {page > 1 ? (
        <Link href={pageHref(params, page - 1)} className={itemClass} rel="prev">
          <ChevronLeftIcon className="size-4" aria-hidden="true" /> Previous
        </Link>
      ) : (
        <span className={cn(itemClass, "pointer-events-none opacity-40")} aria-disabled="true">
          <ChevronLeftIcon className="size-4" aria-hidden="true" /> Previous
        </span>
      )}
      {pageNumbers(page, totalPages).map((p, i) =>
        p === "…" ? (
          <span key={`gap-${i}`} className="px-1 text-muted-foreground">
            …
          </span>
        ) : (
          <Link
            key={p}
            href={pageHref(params, p)}
            aria-current={p === page ? "page" : undefined}
            className={cn(itemClass, p === page && "border-foreground/30 bg-accent")}
          >
            {p}
          </Link>
        ),
      )}
      {page < totalPages ? (
        <Link href={pageHref(params, page + 1)} className={itemClass} rel="next">
          Next <ChevronRightIcon className="size-4" aria-hidden="true" />
        </Link>
      ) : (
        <span className={cn(itemClass, "pointer-events-none opacity-40")} aria-disabled="true">
          Next <ChevronRightIcon className="size-4" aria-hidden="true" />
        </span>
      )}
    </nav>
  );
}
