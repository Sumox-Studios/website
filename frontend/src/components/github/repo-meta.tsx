import { RepoForkedIcon, StarIcon } from "@primer/octicons-react";

import { formatNumber } from "@/lib/utils";

export function StarCount({ count }: { count: number }) {
  return (
    <span className="inline-flex items-center gap-1" title={`${formatNumber(count)} stars`}>
      <StarIcon size={14} aria-hidden="true" />
      <span className="tabular-nums">{formatNumber(count, { compact: true })}</span>
      <span className="sr-only">stars</span>
    </span>
  );
}

export function ForkCount({ count }: { count: number }) {
  return (
    <span className="inline-flex items-center gap-1" title={`${formatNumber(count)} forks`}>
      <RepoForkedIcon size={14} aria-hidden="true" />
      <span className="tabular-nums">{formatNumber(count, { compact: true })}</span>
      <span className="sr-only">forks</span>
    </span>
  );
}
