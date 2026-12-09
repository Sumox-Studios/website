import { languageColor } from "@/lib/languages";
import { cn } from "@/lib/utils";

export function LanguageDot({ language, className }: { language: string | null; className?: string }) {
  if (!language) return null;
  return (
    <span className={cn("inline-flex items-center gap-1.5", className)}>
      <span
        className="size-2.5 rounded-full ring-1 ring-black/10 dark:ring-white/10"
        style={{ backgroundColor: languageColor(language) }}
        aria-hidden="true"
      />
      {language}
    </span>
  );
}
