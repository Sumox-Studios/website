import type { MetadataRoute } from "next";

import { api } from "@/lib/api";
import { siteConfig } from "@/lib/site";

export default async function sitemap(): Promise<MetadataRoute.Sitemap> {
  const base = siteConfig.url;
  const pages: MetadataRoute.Sitemap = [
    { url: `${base}/`, changeFrequency: "weekly", priority: 1 },
    { url: `${base}/projects`, changeFrequency: "daily", priority: 0.9 },
    { url: `${base}/about`, changeFrequency: "monthly", priority: 0.7 },
    { url: `${base}/docs/api`, changeFrequency: "weekly", priority: 0.8 },
    { url: `${base}/docs/api/reference`, changeFrequency: "weekly", priority: 0.6 },
    { url: `${base}/contact`, changeFrequency: "yearly", priority: 0.5 },
  ];
  const repos = await api.repositories({ per_page: 100, sort: "updated" });
  if (repos.ok) {
    for (const repo of repos.data) {
      pages.push({
        url: `${base}/projects/${encodeURIComponent(repo.name)}`,
        lastModified: repo.pushed_at ?? repo.updated_at,
        changeFrequency: "weekly",
        priority: 0.6,
      });
    }
  }
  return pages;
}
