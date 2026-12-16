export const siteConfig = {
  name: "Sumox Studios",
  title: "Sumox Studios",
  description:
    "Sumox Studios is an independent development studio building software, tools, and digital experiences.",
  url: (process.env.NEXT_PUBLIC_SITE_URL ?? "https://www.sumox.net").replace(/\/$/, ""),
  apiUrl: (process.env.NEXT_PUBLIC_API_URL ?? "https://api.sumox.net").replace(/\/$/, ""),
  githubOrg: process.env.NEXT_PUBLIC_GITHUB_ORG ?? "Sumox-Studios",
  get githubUrl() {
    return `https://github.com/${this.githubOrg}`;
  },
} as const;

export const navItems = [
  { href: "/", label: "Home" },
  { href: "/projects", label: "Projects" },
  { href: "/about", label: "About" },
  { href: "/docs/api", label: "API" },
  { href: "/contact", label: "Contact" },
] as const;
