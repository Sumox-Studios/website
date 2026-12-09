// Types mirroring the Sumox Studios public API (see /v1/openapi.json).

export interface Pagination {
  page: number;
  per_page: number;
  total: number;
  total_pages: number;
}

export interface Meta {
  api_version: string;
  cached?: boolean;
  pagination?: Pagination;
}

export interface FieldError {
  field: string;
  message: string;
}

export interface ApiErrorBody {
  code: string;
  message: string;
  details?: FieldError[];
}

export interface ApiSuccess<T> {
  success: true;
  data: T;
  meta: Meta;
}

export interface ApiFailure {
  success: false;
  error: ApiErrorBody;
  meta: Meta;
}

export type ApiEnvelope<T> = ApiSuccess<T> | ApiFailure;

export interface Organization {
  login: string;
  name: string;
  description: string | null;
  github_url: string;
  avatar_url: string;
  website: string | null;
  location: string | null;
  email: string | null;
  twitter_username: string | null;
  is_verified: boolean;
  public_repos: number;
  followers: number | null;
  created_at: string;
  updated_at: string | null;
}

export interface LanguageShare {
  name: string;
  repositories: number;
  percentage: number;
}

export interface RepositorySummary {
  name: string;
  description: string | null;
  html_url: string;
  language: string | null;
  stars: number;
  forks: number;
  updated_at: string;
  pushed_at: string | null;
}

export interface OrganizationStats {
  public_repos: number;
  source_repos: number;
  forked_repos: number;
  archived_repos: number;
  total_stars: number;
  total_forks: number;
  total_watchers: number;
  total_open_issues: number;
  languages: LanguageShare[];
  topics: Record<string, number>;
  most_starred: RepositorySummary | null;
  recently_updated: RepositorySummary[];
  last_pushed_at: string | null;
}

export interface License {
  key: string | null;
  name: string | null;
  spdx_id: string | null;
}

export interface Repository {
  id: number;
  name: string;
  full_name: string;
  description: string | null;
  html_url: string;
  homepage: string | null;
  language: string | null;
  topics: string[];
  stars: number;
  forks: number;
  watchers: number;
  open_issues: number;
  size_kb: number;
  default_branch: string;
  license: License | null;
  fork: boolean;
  archived: boolean;
  is_template: boolean;
  owner_login: string;
  owner_avatar_url: string;
  created_at: string;
  updated_at: string;
  pushed_at: string | null;
}

export interface RepositoryStats {
  name: string;
  stars: number;
  forks: number;
  watchers: number;
  open_issues: number;
  size_kb: number;
  language_count: number;
  primary_language: string | null;
  release_count: number;
  latest_release: string | null;
  created_at: string;
  updated_at: string;
  pushed_at: string | null;
}

export interface Readme {
  name: string;
  path: string;
  encoding: string;
  content: string;
  size: number;
  html_url: string | null;
  download_url: string | null;
  raw_base_url: string;
}

export interface ReleaseAsset {
  name: string;
  size: number;
  download_count: number;
  content_type: string;
  download_url: string;
}

export interface Release {
  id: number;
  tag_name: string;
  name: string;
  body: string | null;
  html_url: string;
  prerelease: boolean;
  created_at: string;
  published_at: string | null;
  assets: ReleaseAsset[];
}

export interface Language {
  name: string;
  bytes: number;
  percentage: number;
}

export interface Languages {
  total_bytes: number;
  languages: Language[];
}

export interface ContactAccepted {
  id: string;
  received_at: string;
}
