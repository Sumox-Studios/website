import Link from "next/link";

import { cn } from "@/lib/utils";

/** The Sumox Studios monogram. */
export function SumoxMark({ className, title = "Sumox Studios" }: { className?: string; title?: string }) {
  return (
    <svg viewBox="0 0 32 32" className={cn("size-7", className)} role="img" aria-label={title}>
      <rect width="32" height="32" rx="8" fill="#14161A" className="dark:fill-[#1D2026]" />
      <path
        d="M21.5 10.25h-8.25a2.875 2.875 0 0 0 0 5.75h5.5a2.875 2.875 0 0 1 0 5.75H10.5"
        fill="none"
        stroke="#F2762E"
        strokeWidth="3.1"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}

export function Logo({ className }: { className?: string }) {
  return (
    <Link
      href="/"
      className={cn("group inline-flex items-center gap-2.5 rounded-md outline-none focus-visible:ring-[3px] focus-visible:ring-ring/50", className)}
      aria-label="Sumox Studios home"
    >
      <SumoxMark className="transition-transform duration-300 group-hover:-rotate-6" title="" />
      <span className="text-[0.95rem] font-semibold tracking-tight">
        Sumox <span className="text-muted-foreground">Studios</span>
      </span>
    </Link>
  );
}
