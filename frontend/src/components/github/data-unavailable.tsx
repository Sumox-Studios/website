import { AlertCircleIcon } from "lucide-react";

import { cn } from "@/lib/utils";

/** Shown when live GitHub data cannot be loaded. Never replaced by made-up data. */
export function DataUnavailable({
  title = "Live GitHub data is temporarily unavailable",
  message,
  className,
}: {
  title?: string;
  message?: string;
  className?: string;
}) {
  return (
    <div
      role="status"
      className={cn(
        "flex items-start gap-3 rounded-xl border border-dashed bg-muted/40 p-5 text-sm text-muted-foreground",
        className,
      )}
    >
      <AlertCircleIcon className="mt-0.5 size-4 shrink-0" aria-hidden="true" />
      <div>
        <p className="font-medium text-foreground">{title}</p>
        <p className="mt-1">{message ?? "Please try again in a moment."}</p>
      </div>
    </div>
  );
}
