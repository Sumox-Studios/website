import { cn } from "@/lib/utils";

export function MethodBadge({ method, className }: { method: string; className?: string }) {
  return (
    <span
      className={cn(
        "inline-flex h-5 min-w-12 items-center justify-center rounded px-1.5 font-mono text-[11px] font-semibold",
        method === "GET"
          ? "bg-emerald-500/12 text-emerald-700 dark:text-emerald-400"
          : "bg-sky-500/12 text-sky-700 dark:text-sky-400",
        className,
      )}
    >
      {method}
    </span>
  );
}
