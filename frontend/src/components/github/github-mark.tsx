import { MarkGithubIcon } from "@primer/octicons-react";

import { cn } from "@/lib/utils";

/**
 * The official GitHub Invertocat mark from GitHub's Primer Octicons.
 * Rendered only in the approved solid black (light theme) or white (dark theme),
 * with its original proportions.
 */
export function GitHubMark({
  size = 16,
  className,
  label,
  inverse = false,
}: {
  size?: number;
  className?: string;
  label?: string;
  /** Use on inverted surfaces (e.g. primary buttons): white in light theme, black in dark. */
  inverse?: boolean;
}) {
  return (
    <MarkGithubIcon
      size={size}
      className={cn("shrink-0", inverse ? "text-github-mark-inverse" : "text-github-mark", className)}
      fill="currentColor"
      aria-label={label}
      aria-hidden={label ? undefined : true}
    />
  );
}
