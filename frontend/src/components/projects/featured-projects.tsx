import { DataUnavailable } from "@/components/github/data-unavailable";
import { FadeIn } from "@/components/motion/fade-in";
import { ProjectCard } from "@/components/projects/project-card";
import { api } from "@/lib/api";

export async function FeaturedProjects() {
  const repos = await api.repositories({ sort: "stars", per_page: 6 });
  if (!repos.ok) return <DataUnavailable message={repos.message} />;
  if (repos.data.length === 0) {
    return (
      <div className="rounded-xl border border-dashed p-10 text-center text-muted-foreground">
        No public repositories have been published yet.
      </div>
    );
  }
  return (
    <ul className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
      {repos.data.map((repo, i) => (
        <FadeIn as="li" key={repo.id} delay={i * 0.05}>
          <ProjectCard repo={repo} />
        </FadeIn>
      ))}
    </ul>
  );
}
