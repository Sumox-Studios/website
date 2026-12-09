import type { Metadata } from "next";
import Link from "next/link";
import { ArrowLeftIcon } from "lucide-react";

import { SwaggerReference } from "@/components/api/swagger-reference";
import { Container } from "@/components/layout/container";
import { siteConfig } from "@/lib/site";

export const metadata: Metadata = {
  title: "API reference",
  description: "Interactive OpenAPI 3.1 reference for the Sumox Studios public API.",
  alternates: { canonical: "/docs/api/reference" },
};

export default function ApiReferencePage() {
  return (
    <Container className="py-14 md:py-20">
      <Link
        href="/docs/api"
        className="mb-6 inline-flex items-center gap-1.5 text-sm text-muted-foreground transition-colors hover:text-foreground"
      >
        <ArrowLeftIcon className="size-4" aria-hidden="true" /> API documentation
      </Link>
      <h1 className="text-4xl font-semibold tracking-tight">API reference</h1>
      <p className="mt-3 max-w-2xl text-muted-foreground">
        Generated from the live OpenAPI 3.1 specification at{" "}
        <a
          href={`${siteConfig.apiUrl}/v1/openapi.json`}
          className="font-mono text-foreground underline-offset-4 hover:underline"
          target="_blank"
          rel="noopener noreferrer"
        >
          /v1/openapi.json
        </a>
        . Use “Try it out” to call the API directly.
      </p>
      <div className="mt-10">
        <SwaggerReference specUrl={`${siteConfig.apiUrl}/v1/openapi.json`} />
      </div>
    </Container>
  );
}
