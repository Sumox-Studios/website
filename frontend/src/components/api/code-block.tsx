import { cn } from "@/lib/utils";
import { CopyButton } from "@/components/api/copy-button";

export function CodeBlock({
  code,
  language,
  title,
  className,
  copy = true,
}: {
  code: string;
  language?: string;
  title?: string;
  className?: string;
  copy?: boolean;
}) {
  return (
    <div className={cn("overflow-hidden rounded-xl border bg-muted/40 dark:bg-black/30", className)}>
      {(title || language || copy) && (
        <div className="flex items-center justify-between border-b px-4 py-2">
          <span className="font-mono text-xs text-muted-foreground">{title ?? language}</span>
          {copy && <CopyButton value={code} label="Copy code" />}
        </div>
      )}
      <pre className="overflow-x-auto p-4 font-mono text-[13px] leading-relaxed">
        <code>{code}</code>
      </pre>
    </div>
  );
}
