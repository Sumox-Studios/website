import ReactMarkdown, { defaultUrlTransform } from "react-markdown";
import rehypeRaw from "rehype-raw";
import rehypeSanitize from "rehype-sanitize";
import remarkGfm from "remark-gfm";

function isAbsolute(url: string) {
  return /^(?:[a-z][a-z0-9+.-]*:|\/\/|#)/i.test(url);
}

/**
 * Renders a repository README. Raw HTML is allowed but sanitized (GitHub's schema),
 * and relative links/images are resolved against the repository on GitHub.
 */
export function Readme({
  content,
  rawBaseUrl,
  htmlUrl,
}: {
  content: string;
  rawBaseUrl: string;
  htmlUrl: string | null;
}) {
  // Directory of the README on github.com, for resolving relative links to files.
  const blobBase = htmlUrl ? htmlUrl.replace(/[^/]*$/, "") : rawBaseUrl;

  const resolve = (url: string, kind: "link" | "image") => {
    if (!url || isAbsolute(url)) return url;
    const base = kind === "image" ? rawBaseUrl : blobBase;
    try {
      return new URL(url.replace(/^\//, ""), url.startsWith("/") ? new URL("../", base).href : base).href;
    } catch {
      return url;
    }
  };

  return (
    <div className="prose prose-neutral max-w-none dark:prose-invert prose-headings:scroll-mt-24 prose-headings:font-semibold prose-headings:tracking-tight prose-a:text-brand prose-a:no-underline hover:prose-a:underline prose-code:before:content-none prose-code:after:content-none prose-code:rounded prose-code:bg-muted prose-code:px-1.5 prose-code:py-0.5 prose-code:font-normal prose-pre:border prose-pre:bg-muted/50 prose-pre:text-foreground prose-img:inline-block prose-img:rounded-md">
      <ReactMarkdown
        remarkPlugins={[remarkGfm]}
        rehypePlugins={[rehypeRaw, rehypeSanitize]}
        urlTransform={(url, key) => defaultUrlTransform(resolve(url, key === "src" ? "image" : "link"))}
        components={{
          // eslint-disable-next-line @typescript-eslint/no-unused-vars -- `node` must not be spread onto the DOM element.
          a: ({ node, href, children, ...props }) => {
            const external = href ? /^https?:\/\//.test(href) : false;
            return (
              <a href={href} {...props} {...(external ? { target: "_blank", rel: "noopener noreferrer nofollow" } : {})}>
                {children}
              </a>
            );
          },
          // eslint-disable-next-line @typescript-eslint/no-unused-vars -- `node` must not be spread onto the DOM element.
          img: ({ node, src, alt, ...props }) => (
            // eslint-disable-next-line @next/next/no-img-element -- README images come from arbitrary hosts.
            <img src={typeof src === "string" ? src : undefined} alt={alt ?? ""} loading="lazy" decoding="async" {...props} />
          ),
        }}
      >
        {content}
      </ReactMarkdown>
    </div>
  );
}
