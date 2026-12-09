import Link from "next/link";
import { cacheLife } from "next/cache";

import { GitHubMark } from "@/components/github/github-mark";
import { Container } from "@/components/layout/container";
import { Logo } from "@/components/layout/logo";
import { siteConfig } from "@/lib/site";

async function CurrentYear() {
  "use cache";
  cacheLife("days");
  return <>{new Date().getUTCFullYear()}</>;
}

const columns = [
  {
    title: "Studio",
    links: [
      { href: "/", label: "Home" },
      { href: "/projects", label: "Projects" },
      { href: "/about", label: "About" },
      { href: "/contact", label: "Contact" },
    ],
  },
  {
    title: "Developers",
    links: [
      { href: "/docs/api", label: "API documentation" },
      { href: "/docs/api/reference", label: "API reference" },
      { href: "/docs/api#playground", label: "API playground" },
      { href: `${siteConfig.apiUrl}/v1/openapi.json`, label: "OpenAPI spec", external: true },
    ],
  },
] as const;

export function Footer() {
  return (
    <footer className="mt-24 border-t">
      <Container className="grid gap-10 py-14 md:grid-cols-[1.4fr_1fr_1fr_1fr]">
        <div className="max-w-xs">
          <Logo />
          <p className="mt-4 text-sm text-muted-foreground">{siteConfig.description}</p>
        </div>
        {columns.map((col) => (
          <div key={col.title}>
            <h3 className="text-sm font-semibold">{col.title}</h3>
            <ul className="mt-4 space-y-2.5">
              {col.links.map((link) => (
                <li key={link.href}>
                  {"external" in link && link.external ? (
                    <a
                      href={link.href}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="text-sm text-muted-foreground transition-colors hover:text-foreground"
                    >
                      {link.label}
                    </a>
                  ) : (
                    <Link href={link.href} className="text-sm text-muted-foreground transition-colors hover:text-foreground">
                      {link.label}
                    </Link>
                  )}
                </li>
              ))}
            </ul>
          </div>
        ))}
        <div>
          <h3 className="text-sm font-semibold">Open source</h3>
          <a
            href={siteConfig.githubUrl}
            target="_blank"
            rel="noopener noreferrer"
            className="mt-4 inline-flex items-center gap-2 rounded-md border px-3 py-2 text-sm font-medium transition-colors hover:bg-accent"
          >
            <GitHubMark size={16} />
            {siteConfig.githubOrg}
          </a>
          <p className="mt-3 text-xs text-muted-foreground">
            GitHub and the Invertocat logo are trademarks of GitHub, Inc.
          </p>
        </div>
      </Container>
      <div className="border-t">
        <Container className="flex flex-col items-start justify-between gap-2 py-6 text-xs text-muted-foreground sm:flex-row sm:items-center">
          <p>
            © <CurrentYear /> Sumox Studios. All rights reserved.
          </p>
          <p className="font-mono">sumox.net</p>
        </Container>
      </div>
    </footer>
  );
}
