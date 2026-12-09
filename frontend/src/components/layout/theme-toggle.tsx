"use client";

import { MoonIcon, SunIcon } from "lucide-react";
import { useTheme } from "next-themes";

import { Button } from "@/components/ui/button";

export function ThemeToggle() {
  const { resolvedTheme, setTheme } = useTheme();
  const next = resolvedTheme === "dark" ? "light" : "dark";
  return (
    <Button
      variant="ghost"
      size="icon"
      onClick={() => setTheme(next)}
      aria-label="Toggle color theme"
      title="Toggle color theme"
    >
      <SunIcon className="hidden size-[1.1rem] dark:block" />
      <MoonIcon className="size-[1.1rem] dark:hidden" />
    </Button>
  );
}
