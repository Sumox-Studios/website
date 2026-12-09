import { Suspense } from "react";
import type { Metadata } from "next";
import Link from "next/link";
import { CodeIcon, GitPullRequestIcon, ShieldCheckIcon, ZapIcon } from "@primer/octicons-react";
import { ArrowRightIcon } from "lucide-react";

import { OrgCard, OrgCardSkeleton } from "@/components/github/org-card";
import { LiveLanguages } from "@/components/github/stats-section";
import { Container } from "@/components/layout/container";
import { SectionHeading } from "@/components/layout/section-heading";
import { FadeIn } from "@/components/motion/fade-in";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";

export const metadata: Metadata = {
  title: "About",
  description:
    "Sumox Studios is an independent development studio building software, tools, and digital experiences.",
  alternates: { canonical: "/about" },
  openGraph: { title: "About · Sumox Studios", url: "/about" },
};

const principles = [
  {
    icon: <CodeIcon size={20} />,
    title: "Build in the open",
    body: "Our work lives in public repositories on GitHub. Anyone can read the code, follow its history and learn from it.",
  },
  {
    icon: <ShieldCheckIcon size={20} />,
    title: "Dependable by default",
    body: "Typed interfaces, automated checks and careful error handling come first, not as an afterthought.",
  },
  {
    icon: <ZapIcon size={20} />,
    title: "Performance matters",
    body: "We choose tools such as Rust and server-rendered React so that what we ship is fast for the people using it.",
  },
  {
    icon: <GitPullRequestIcon size={20} />,
    title: "Small, steady improvements",
    body: "We prefer focused changes that are easy to review and easy to reason about over large rewrites.",
  },
];

const technologies = [
  { group: "Frontend", items: ["Next.js", "React", "TypeScript", "Tailwind CSS"] },
  { group: "Backend", items: ["Rust", "Axum", "Tokio", "SQLx"] },
  { group: "Data", items: ["PostgreSQL", "Redis"] },
  { group: "Operations", items: ["Docker", "Docker Compose", "Dokploy"] },
];

export default function AboutPage() {
  return (
    <>
      <Container className="py-14 md:py-20">
        <div className="grid items-start gap-12 lg:grid-cols-[1.2fr_1fr]">
          <FadeIn>
            <p className="font-mono text-xs font-medium uppercase tracking-[0.14em] text-brand">About</p>
            <h1 className="mt-3 text-balance text-4xl font-semibold tracking-tight sm:text-5xl">
              An independent studio building software, tools and digital experiences.
            </h1>
            <div className="mt-6 space-y-4 text-lg text-muted-foreground">
              <p>
                Sumox Studios is an independent development studio. We design, build and maintain software, from
                developer tools to complete products, and publish our work through the Sumox-Studios organization on
                GitHub.
              </p>
              <p>
                This website is itself one of our projects: a Next.js frontend backed by a public Rust API. Its source
                code is available on GitHub.
              </p>
            </div>
          </FadeIn>
          <FadeIn delay={0.1}>
            <Suspense fallback={<OrgCardSkeleton />}>
              <OrgCard />
            </Suspense>
          </FadeIn>
        </div>
      </Container>

      <section className="border-t bg-muted/20 py-20" aria-labelledby="mission-heading">
        <Container className="grid gap-10 md:grid-cols-[1fr_1.4fr]">
          <SectionHeading eyebrow="Mission" title={<span id="mission-heading">Why we build</span>} />
          <div className="space-y-4 text-muted-foreground">
            <p className="text-lg text-foreground">
              Our mission is to create software that is useful, reliable and pleasant to use, and to share as much of it
              as we can.
            </p>
            <p>
              We believe good software comes from clear thinking, honest engineering and attention to detail. Every
              project we take on is an opportunity to build something that lasts.
            </p>
          </div>
        </Container>
      </section>

      <section className="border-t py-20" aria-labelledby="philosophy-heading">
        <Container>
          <SectionHeading
            eyebrow="Philosophy"
            title={<span id="philosophy-heading">How we develop software</span>}
            description="The principles that guide our engineering decisions."
          />
          <ul className="mt-10 grid gap-4 sm:grid-cols-2">
            {principles.map((p, i) => (
              <FadeIn as="li" key={p.title} delay={i * 0.05}>
                <div className="h-full rounded-xl border bg-card p-6">
                  <span className="inline-flex size-10 items-center justify-center rounded-lg bg-brand-soft text-brand">
                    {p.icon}
                  </span>
                  <h3 className="mt-4 font-semibold">{p.title}</h3>
                  <p className="mt-2 text-sm text-muted-foreground">{p.body}</p>
                </div>
              </FadeIn>
            ))}
          </ul>
        </Container>
      </section>

      <section className="border-t bg-muted/20 py-20" aria-labelledby="tech-heading">
        <Container>
          <SectionHeading
            eyebrow="Technologies"
            title={<span id="tech-heading">Technologies we use</span>}
            description="The stack behind this platform, plus the languages found in our public repositories."
          />
          <div className="mt-10 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            {technologies.map((t) => (
              <div key={t.group} className="rounded-xl border bg-card p-5">
                <h3 className="text-sm font-semibold">{t.group}</h3>
                <ul className="mt-3 space-y-1.5 text-sm text-muted-foreground">
                  {t.items.map((item) => (
                    <li key={item}>{item}</li>
                  ))}
                </ul>
              </div>
            ))}
          </div>
          <div className="mt-8">
            <h3 className="mb-3 text-sm font-medium">Languages on GitHub</h3>
            <Suspense fallback={<Skeleton className="h-9 w-full max-w-md" />}>
              <LiveLanguages />
            </Suspense>
          </div>
        </Container>
      </section>

      <section className="py-20">
        <Container className="flex flex-col items-start justify-between gap-6 rounded-2xl border bg-card p-8 md:flex-row md:items-center md:p-10">
          <div>
            <h2 className="text-2xl font-semibold tracking-tight">Have a question or an idea?</h2>
            <p className="mt-2 text-muted-foreground">Send us a message and we will reply as soon as we can.</p>
          </div>
          <Button asChild size="lg" variant="brand">
            <Link href="/contact">
              Get in touch <ArrowRightIcon aria-hidden="true" />
            </Link>
          </Button>
        </Container>
      </section>
    </>
  );
}
