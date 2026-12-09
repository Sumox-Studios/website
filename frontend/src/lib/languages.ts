// Language colors as published by GitHub Linguist (github-linguist/linguist, languages.yml).
const COLORS: Record<string, string> = {
  Astro: "#ff5a03",
  C: "#555555",
  "C#": "#178600",
  "C++": "#f34b7d",
  CSS: "#663399",
  Dart: "#00B4AB",
  Dockerfile: "#384d54",
  Elixir: "#6e4a7e",
  Go: "#00ADD8",
  GDScript: "#355570",
  HCL: "#844FBA",
  HTML: "#e34c26",
  Java: "#b07219",
  JavaScript: "#f1e05a",
  Kotlin: "#A97BFF",
  Lua: "#000080",
  Makefile: "#427819",
  MDX: "#fcb32c",
  Nix: "#7e7eff",
  PHP: "#4F5D95",
  PLpgSQL: "#336790",
  PowerShell: "#012456",
  Python: "#3572A5",
  Ruby: "#701516",
  Rust: "#dea584",
  SCSS: "#c6538c",
  Shell: "#89e051",
  Svelte: "#ff3e00",
  Swift: "#F05138",
  TSQL: "#e38c00",
  TypeScript: "#3178c6",
  Vue: "#41b883",
  Zig: "#ec915c",
};

export function languageColor(language: string | null | undefined): string {
  if (!language) return "#8b949e";
  return COLORS[language] ?? "#8b949e";
}
