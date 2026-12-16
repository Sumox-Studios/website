import { NextResponse, type NextRequest } from "next/server";

/**
 * Canonical-host redirect. When NEXT_PUBLIC_SITE_URL uses a `www.` host (for
 * example https://www.sumox.net), requests to the bare domain (sumox.net) are
 * permanently redirected there, keeping the path and query string. Requests for
 * any other host (www, localhost, internal service names, health checks) pass through.
 */
const siteUrl = new URL(process.env.NEXT_PUBLIC_SITE_URL ?? "https://www.sumox.net");
const canonicalHost = siteUrl.hostname.toLowerCase();
const apexHost = canonicalHost.startsWith("www.") ? canonicalHost.slice(4) : null;

function requestHost(request: NextRequest): string {
  const raw = request.headers.get("x-forwarded-host") ?? request.headers.get("host") ?? "";
  // Use the first value if a proxy chain sent several, and drop any port.
  return raw.split(",")[0].trim().toLowerCase().replace(/:\d+$/, "");
}

export function proxy(request: NextRequest) {
  if (apexHost && requestHost(request) === apexHost) {
    const target = new URL(request.nextUrl.pathname + request.nextUrl.search, siteUrl.origin);
    return NextResponse.redirect(target, 308);
  }
  return NextResponse.next();
}
