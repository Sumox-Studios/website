import { Suspense } from "react";
import type { Metadata } from "next";
import Link from "next/link";
import { CodeIcon, RepoIcon } from "@primer/octicons-react";
import { ArrowRightIcon, BookOpenIcon } from "lucide-react";

import { CodeBlock } from "@/components/api/code-block";
import { GitHubMark } from "@/components/github/github-mark";
import { OrgCard, OrgCardSkeleton } from "@/components/github/org-card";
import { GitHubStats, GitHubStatsSkeleton, LiveLanguages } from "@/components/github/stats-section";
import { Container } from "@/components/layout/container";
import { SectionHeading } from "@/components/layout/section-heading";
import { FadeIn } from "@/components/motion/fade-in";
import { FeaturedProjects } from "@/components/projects/featured-projects";
import { ProjectGridSkeleton } from "@/components/projects/project-card";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { siteConfig } from "@/lib/site";

export const metadata: Metadata = {
  alternates: { canonical: "/" },
};

const platformStack = [
  { name: "Next.js", detail: "App Router, React Server Components" },
  { name: "React", detail: "UI library" },
  { name: "TypeScript", detail: "Type-safe frontend" },
  { name: "Tailwind CSS", detail: "Design system" },
  { name: "Rust", detail: "Backend language" },
  { name: "Axum & Tokio", detail: "Async HTTP API" },
  { name: "PostgreSQL", detail: "Persistent storage" },
  { name: "Redis", detail: "Caching & rate limits" },
  { name: "Docker", detail: "Containerized deployment" },
];

function Hero() {
  return (
    <section className="relative overflow-hidden">
      <div className="bg-grid pointer-events-none absolute inset-0 opacity-60" aria-hidden="true" />
      <Container className="relative grid items-center gap-12 pb-20 pt-16 md:pt-24 lg:grid-cols-[1.1fr_1fr] lg:gap-16 lg:pb-28">
        <FadeIn>
          <a
            href={siteConfig.githubUrl}
            target="_blank"
            rel="noopener noreferrer"
            className="inline-flex items-center gap-2 rounded-full border bg-card px-3 py-1 text-xs font-medium text-muted-foreground transition-colors hover:text-foreground"
          >
            <GitHubMark size={14} />
            Building in the open on GitHub
            <ArrowRightIcon className="size-3" aria-hidden="true" />
          </a>
          <h1 className="mt-6 text-balance text-4xl font-semibold leading-[1.05] tracking-tight sm:text-5xl lg:text-6xl">
            Building the next generation of software.
          </h1>
          <p className="mt-6 max-w-xl text-pretty text-lg text-muted-foreground">
            Sumox Studios is an independent development studio creating software, tools, and digital experiences.
          </p>
          <div className="mt-8 flex flex-col gap-3 sm:flex-row">
            <Button asChild size="lg" variant="brand">
              <Link href="/projects">
                Explore Projects
                <ArrowRightIcon aria-hidden="true" />
              </Link>
            </Button>
            <Button asChild size="lg" variant="outline">
              <a href={siteConfig.githubUrl} target="_blank" rel="noopener noreferrer">
                <GitHubMark size={18} />
                GitHub Organization
              </a>
            </Button>
          </div>
        </FadeIn>
        <FadeIn delay={0.12}>
          <Suspense fallback={<OrgCardSkeleton />}>
            <OrgCard />
          </Suspense>
        </FadeIn>
      </Container>
    </section>
  );
}

export default function HomePage() {
  return (
    <>
      <Hero />

      <section className="border-t py-20 md:py-24" aria-labelledby="featured-heading">
        <Container>
          <SectionHeading
            eyebrow="Projects"
            title={<span id="featured-heading">Featured projects</span>}
            description="Public repositories from the Sumox-Studios organization, loaded live from GitHub."
          >
            <Button asChild variant="outline">
              <Link href="/projects">
                <RepoIcon size={16} />
                All projects
              </Link>
            </Button>
          </SectionHeading>
          <div className="mt-10">
            <Suspense fallback={<ProjectGridSkeleton count={6} />}>
              <FeaturedProjects />
            </Suspense>
          </div>
        </Container>
      </section>

      <section className="border-t bg-muted/20 py-20 md:py-24" aria-labelledby="stats-heading">
        <Container>
          <SectionHeading
            eyebrow="Open source"
            title={<span id="stats-heading">GitHub at a glance</span>}
            description="Verified statistics computed from our public repositories. Nothing here is estimated."
          />
          <div className="mt-10">
            <Suspense fallback={<GitHubStatsSkeleton />}>
              <GitHubStats />
            </Suspense>
          </div>
        </Container>
      </section>

      <section className="border-t py-20 md:py-24" aria-labelledby="stack-heading">
        <Container className="grid gap-12 lg:grid-cols-2">
          <div>
            <SectionHeading
              eyebrow="Technology"
              title={<span id="stack-heading">The tools we build with</span>}
              description="Languages detected across our public repositories, and the stack that powers this platform."
            />
            <div className="mt-8">
              <h3 className="mb-3 flex items-center gap-2 text-sm font-medium">
                <CodeIcon size={16} aria-hidden="true" /> Languages on GitHub
              </h3>
              <Suspense fallback={<Skeleton className="h-9 w-full max-w-md" />}>
                <LiveLanguages />
              </Suspense>
            </div>
          </div>
          <div>
            <h3 className="mb-3 text-sm font-medium lg:mt-28">This platform is built with</h3>
            <ul className="grid gap-2 sm:grid-cols-2">
              {platformStack.map((t) => (
                <li key={t.name} className="rounded-lg border bg-card px-4 py-3">
                  <p className="text-sm font-medium">{t.name}</p>
                  <p className="text-xs text-muted-foreground">{t.detail}</p>
                </li>
              ))}
            </ul>
          </div>
        </Container>
      </section>

      <section className="border-t bg-muted/20 py-20 md:py-24" aria-labelledby="about-heading">
        <Container className="grid gap-10 md:grid-cols-[1fr_1.2fr] md:items-center">
          <SectionHeading
            eyebrow="About"
            title={<span id="about-heading">An independent studio, focused on craft</span>}
          />
          <div className="space-y-4 text-muted-foreground">
            <p>
              Sumox Studios designs and builds software, developer tools and digital experiences. We work in the
              open, publish our code on GitHub and care about the details that make software dependable.
            </p>
            <Button asChild variant="link" className="px-0">
              <Link href="/about">
                Learn more about the studio <ArrowRightIcon aria-hidden="true" />
              </Link>
            </Button>
          </div>
        </Container>
      </section>

      <section className="border-t py-20 md:py-24" aria-labelledby="api-heading">
        <Container className="grid items-center gap-12 lg:grid-cols-2">
          <div>
            <SectionHeading
              eyebrow="Developers"
              title={<span id="api-heading">A free, public API</span>}
              description="Everything on this site is powered by the Sumox Studios API. It is open to every developer: no sign-up and no API key required."
            />
            <ul className="mt-6 space-y-2 text-sm text-muted-foreground">
              <li>• JSON responses with a consistent envelope</li>
              <li>• Organization, repository, README, release and language data</li>
              <li>• OpenAPI 3.1 specification and an interactive playground</li>
            </ul>
            <div className="mt-8 flex flex-col gap-3 sm:flex-row">
              <Button asChild>
                <Link href="/docs/api">
                  <BookOpenIcon aria-hidden="true" />
                  Read the docs
                </Link>
              </Button>
              <Button asChild variant="outline">
                <Link href="/docs/api#playground">Try the playground</Link>
              </Button>
            </div>
          </div>
          <FadeIn>
            <CodeBlock
              title="Request"
              code={`curl ${siteConfig.apiUrl}/v1/org`}
              className="mb-3"
            />
            <CodeBlock
              title="Response"
              copy={false}
              code={`{
  "success": true,
  "data": {
    "name": "Sumox Studios",
    "github_url": "https://github.com/${siteConfig.githubOrg}",
    ...
  },
  "meta": { "api_version": "v1", "cached": false }
}`}
            />
          </FadeIn>
        </Container>
      </section>

      <section className="py-10">
        <Container>
          <div className="relative overflow-hidden rounded-2xl border bg-card px-6 py-14 text-center sm:px-12">
            <div className="bg-grid pointer-events-none absolute inset-0 opacity-50" aria-hidden="true" />
            <div className="relative">
              <GitHubMark size={48} className="mx-auto" />
              <h2 className="mt-6 text-balance text-3xl font-semibold tracking-tight sm:text-4xl">
                Explore our work on GitHub
              </h2>
              <p className="mx-auto mt-4 max-w-xl text-muted-foreground">
                Browse the source, open an issue or send a pull request. Everything we publish lives in the{" "}
                <span className="font-mono text-foreground">{siteConfig.githubOrg}</span> organization.
              </p>
              <div className="mt-8 flex flex-col items-center justify-center gap-3 sm:flex-row">
                <Button asChild size="lg">
                  <a href={siteConfig.githubUrl} target="_blank" rel="noopener noreferrer">
                    <GitHubMark size={18} inverse />
                    Visit {siteConfig.githubOrg}
                  </a>
                </Button>
                <Button asChild size="lg" variant="outline">
                  <a
                    href={`${siteConfig.githubUrl}?tab=repositories`}
                    target="_blank"
                    rel="noopener noreferrer"
                  >
                    <RepoIcon size={16} />
                    Browse repositories
                  </a>
                </Button>
              </div>
            </div>
          </div>
        </Container>
      </section>
    </>
  );
}
