import type { Metadata } from "next";
import Link from "next/link";
import { BookOpenIcon } from "lucide-react";

import { ContactForm } from "@/components/contact/contact-form";
import { GitHubMark } from "@/components/github/github-mark";
import { Container } from "@/components/layout/container";
import { siteConfig } from "@/lib/site";

export const metadata: Metadata = {
  title: "Contact",
  description: "Get in touch with Sumox Studios.",
  alternates: { canonical: "/contact" },
  openGraph: { title: "Contact · Sumox Studios", url: "/contact" },
};

export default function ContactPage() {
  return (
    <Container className="py-14 md:py-20">
      <div className="grid gap-12 lg:grid-cols-[1fr_1.4fr]">
        <div>
          <p className="font-mono text-xs font-medium uppercase tracking-[0.14em] text-brand">Contact</p>
          <h1 className="mt-3 text-4xl font-semibold tracking-tight sm:text-5xl">Get in touch</h1>
          <p className="mt-4 text-lg text-muted-foreground">
            Questions, ideas or feedback about our projects? Send us a message and we will get back to you.
          </p>
          <div className="mt-10 space-y-3">
            <a
              href={`${siteConfig.githubUrl}`}
              target="_blank"
              rel="noopener noreferrer"
              className="flex items-start gap-3 rounded-xl border bg-card p-4 transition-colors hover:bg-accent"
            >
              <GitHubMark size={20} className="mt-0.5" />
              <span>
                <span className="block text-sm font-medium">Found a bug?</span>
                <span className="text-sm text-muted-foreground">
                  Open an issue in the relevant repository on GitHub.
                </span>
              </span>
            </a>
            <Link
              href="/docs/api"
              className="flex items-start gap-3 rounded-xl border bg-card p-4 transition-colors hover:bg-accent"
            >
              <BookOpenIcon className="mt-0.5 size-5" aria-hidden="true" />
              <span>
                <span className="block text-sm font-medium">Building with the API?</span>
                <span className="text-sm text-muted-foreground">Start with the developer documentation.</span>
              </span>
            </Link>
          </div>
        </div>
        <ContactForm />
      </div>
    </Container>
  );
}
