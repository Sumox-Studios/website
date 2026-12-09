"use client";

import { useEffect, useRef, useState } from "react";
import "swagger-ui-dist/swagger-ui.css";

import { Skeleton } from "@/components/ui/skeleton";

/** Interactive OpenAPI reference rendered with the prebuilt Swagger UI bundle. */
export function SwaggerReference({ specUrl }: { specUrl: string }) {
  const ref = useRef<HTMLDivElement>(null);
  const [state, setState] = useState<"loading" | "ready" | "error">("loading");

  useEffect(() => {
    let cancelled = false;
    import("swagger-ui-dist/swagger-ui-bundle.js")
      .then((mod) => {
        if (cancelled || !ref.current) return;
        const SwaggerUIBundle = mod.default;
        SwaggerUIBundle({
          domNode: ref.current,
          url: specUrl,
          docExpansion: "list",
          deepLinking: true,
          tryItOutEnabled: true,
          defaultModelsExpandDepth: 0,
          onComplete: () => !cancelled && setState("ready"),
        });
      })
      .catch(() => !cancelled && setState("error"));
    return () => {
      cancelled = true;
    };
  }, [specUrl]);

  return (
    <div className="overflow-hidden rounded-xl border bg-white p-2 text-black">
      {state === "loading" && <Skeleton className="h-[600px] w-full rounded-lg bg-neutral-100" />}
      {state === "error" && (
        <p className="p-6 text-sm">
          The interactive reference could not be loaded. The specification is available at{" "}
          <a className="underline" href={specUrl}>
            {specUrl}
          </a>
          .
        </p>
      )}
      <div ref={ref} />
    </div>
  );
}
