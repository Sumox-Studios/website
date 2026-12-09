//! GitHub REST API client. Only public data of the configured organization is ever
//! requested; responses are cached and served stale when GitHub is unavailable.

use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicI64, AtomicU64, Ordering},
        Arc,
    },
    time::Duration,
};

use base64::Engine;
use reqwest::{header, StatusCode};
use serde::{de::DeserializeOwned, Serialize};

use crate::{
    errors::{AppError, AppResult},
    models::{
        organization::{GithubOrganization, LanguageShare, Organization, OrganizationStats},
        repository::{
            is_valid_github_name, round1, GithubReadme, GithubRelease, GithubRepository, Languages,
            Readme, Release, Repository, RepositoryStats, RepositorySummary,
        },
    },
    services::cache::Cache,
};

const USER_AGENT: &str = concat!("sumox-api/", env!("CARGO_PKG_VERSION"));
const MAX_REPO_PAGES: u32 = 10;
const MAX_README_BYTES: u64 = 1_000_000;

#[derive(Debug, Clone, Serialize)]
pub struct RateLimitSnapshot {
    pub limit: Option<u64>,
    pub remaining: Option<u64>,
    pub reset_at: Option<i64>,
}

#[derive(Default)]
struct RateLimitState {
    limit: AtomicU64,
    remaining: AtomicU64,
    reset: AtomicI64,
    known: std::sync::atomic::AtomicBool,
}

#[derive(Clone)]
pub struct GithubService {
    http: reqwest::Client,
    base_url: String,
    org: String,
    token: Option<String>,
    cache: Cache,
    rate: Arc<RateLimitState>,
}

/// Result of a cached lookup: the value and whether it came from the cache.
pub struct Fetched<T> {
    pub value: T,
    pub cached: bool,
}

enum UpstreamError {
    RateLimited,
    Unavailable,
    Other(String),
}

impl From<UpstreamError> for AppError {
    fn from(e: UpstreamError) -> Self {
        match e {
            UpstreamError::RateLimited => AppError::UpstreamRateLimited,
            UpstreamError::Unavailable => AppError::UpstreamUnavailable,
            UpstreamError::Other(msg) => AppError::Internal(msg),
        }
    }
}

impl GithubService {
    pub fn new(
        base_url: String,
        org: String,
        token: Option<String>,
        timeout: Duration,
        cache: Cache,
    ) -> Result<Self, reqwest::Error> {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(timeout)
            .connect_timeout(Duration::from_secs(5))
            .pool_idle_timeout(Duration::from_secs(90))
            .build()?;
        Ok(Self {
            http,
            base_url,
            org,
            token,
            cache,
            rate: Arc::new(RateLimitState::default()),
        })
    }

    pub fn org_login(&self) -> &str {
        &self.org
    }

    pub fn is_authenticated(&self) -> bool {
        self.token.is_some()
    }

    pub fn cache(&self) -> &Cache {
        &self.cache
    }

    pub fn rate_limit(&self) -> RateLimitSnapshot {
        if !self.rate.known.load(Ordering::Relaxed) {
            return RateLimitSnapshot {
                limit: None,
                remaining: None,
                reset_at: None,
            };
        }
        RateLimitSnapshot {
            limit: Some(self.rate.limit.load(Ordering::Relaxed)),
            remaining: Some(self.rate.remaining.load(Ordering::Relaxed)),
            reset_at: Some(self.rate.reset.load(Ordering::Relaxed)),
        }
    }

    fn record_rate_limit(&self, headers: &header::HeaderMap) {
        let get = |name: &str| -> Option<i64> {
            headers
                .get(name)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse::<i64>().ok())
        };
        if let (Some(limit), Some(remaining), Some(reset)) = (
            get("x-ratelimit-limit"),
            get("x-ratelimit-remaining"),
            get("x-ratelimit-reset"),
        ) {
            self.rate
                .limit
                .store(limit.max(0) as u64, Ordering::Relaxed);
            self.rate
                .remaining
                .store(remaining.max(0) as u64, Ordering::Relaxed);
            self.rate.reset.store(reset, Ordering::Relaxed);
            self.rate.known.store(true, Ordering::Relaxed);
        }
    }

    /// True when the last known GitHub quota is exhausted and not yet reset.
    fn quota_exhausted(&self) -> bool {
        self.rate.known.load(Ordering::Relaxed)
            && self.rate.remaining.load(Ordering::Relaxed) == 0
            && self.rate.reset.load(Ordering::Relaxed) > chrono::Utc::now().timestamp()
    }

    /// Performs a GET request. `Ok(None)` means the resource does not exist.
    async fn get_json<T: DeserializeOwned>(&self, path: &str) -> Result<Option<T>, UpstreamError> {
        if self.quota_exhausted() {
            return Err(UpstreamError::RateLimited);
        }
        let url = format!("{}{}", self.base_url, path);
        let mut req = self
            .http
            .get(&url)
            .header(header::ACCEPT, "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(token) = &self.token {
            req = req.bearer_auth(token);
        }
        let res = req.send().await.map_err(|err| {
            tracing::warn!(error = %err, path, "github request failed");
            UpstreamError::Unavailable
        })?;
        self.record_rate_limit(res.headers());

        let status = res.status();
        if status.is_success() {
            return res.json::<T>().await.map(Some).map_err(|err| {
                UpstreamError::Other(format!("github response decode failed for {path}: {err}"))
            });
        }
        match status {
            StatusCode::NOT_FOUND
            | StatusCode::GONE
            | StatusCode::UNAVAILABLE_FOR_LEGAL_REASONS => Ok(None),
            StatusCode::TOO_MANY_REQUESTS => Err(UpstreamError::RateLimited),
            StatusCode::FORBIDDEN => {
                let exhausted = res
                    .headers()
                    .get("x-ratelimit-remaining")
                    .and_then(|v| v.to_str().ok())
                    == Some("0")
                    || res.headers().contains_key(header::RETRY_AFTER);
                if exhausted {
                    Err(UpstreamError::RateLimited)
                } else {
                    // Forbidden resources are treated as non-existent for public consumers.
                    Ok(None)
                }
            }
            s if s.is_server_error() => Err(UpstreamError::Unavailable),
            s => Err(UpstreamError::Other(format!(
                "github returned {s} for {path}"
            ))),
        }
    }

    /// Cache-aside lookup with stale fallback. Missing resources are cached as `None`
    /// so repeated lookups for unknown names do not consume GitHub quota.
    async fn cached<T, F, Fut>(&self, key: &str, fetch: F) -> AppResult<Fetched<Option<T>>>
    where
        T: Serialize + DeserializeOwned + Clone,
        F: FnOnce() -> Fut,
        Fut: std::future::Future<Output = Result<Option<T>, UpstreamError>>,
    {
        let hit = self.cache.get::<Option<T>>(key).await;
        if let Some(h) = &hit {
            if h.fresh {
                return Ok(Fetched {
                    value: h.value.clone(),
                    cached: true,
                });
            }
        }
        match fetch().await {
            Ok(value) => {
                self.cache.set(key, &value).await;
                Ok(Fetched {
                    value,
                    cached: false,
                })
            }
            Err(err) => match hit {
                Some(stale) => {
                    tracing::info!(key, "serving stale cache entry");
                    Ok(Fetched {
                        value: stale.value,
                        cached: true,
                    })
                }
                None => Err(err.into()),
            },
        }
    }

    fn validate_name(name: &str) -> AppResult<()> {
        if is_valid_github_name(name) {
            Ok(())
        } else {
            Err(AppError::NotFound("Repository not found".into()))
        }
    }

    pub async fn organization(&self) -> AppResult<Fetched<Organization>> {
        let path = format!("/orgs/{}", self.org);
        let f = self
            .cached("org", || async {
                Ok(self
                    .get_json::<GithubOrganization>(&path)
                    .await?
                    .map(Organization::from))
            })
            .await?;
        match f.value {
            Some(value) => Ok(Fetched {
                value,
                cached: f.cached,
            }),
            None => Err(AppError::NotFound("Organization not found".into())),
        }
    }

    /// All public repositories of the organization.
    pub async fn repositories(&self) -> AppResult<Fetched<Vec<Repository>>> {
        let f = self
            .cached("repos", || async {
                let mut all = Vec::new();
                for page in 1..=MAX_REPO_PAGES {
                    let path = format!(
                        "/orgs/{}/repos?type=public&per_page=100&page={page}&sort=updated",
                        self.org
                    );
                    let Some(batch) = self.get_json::<Vec<GithubRepository>>(&path).await? else {
                        return Ok(None);
                    };
                    let len = batch.len();
                    all.extend(
                        batch
                            .into_iter()
                            .filter(|r| {
                                !r.private
                                    && r.visibility.as_deref().unwrap_or("public") == "public"
                            })
                            .map(Repository::from),
                    );
                    if len < 100 {
                        break;
                    }
                }
                Ok(Some(all))
            })
            .await?;
        Ok(Fetched {
            value: f.value.unwrap_or_default(),
            cached: f.cached,
        })
    }

    pub async fn repository(&self, name: &str) -> AppResult<Fetched<Repository>> {
        Self::validate_name(name)?;
        let key = format!("repo:{}", name.to_lowercase());
        let path = format!("/repos/{}/{}", self.org, name);
        let org = self.org.to_lowercase();
        let f = self
            .cached(&key, || async {
                let repo = self.get_json::<GithubRepository>(&path).await?;
                Ok(repo
                    .filter(|r| {
                        !r.private
                            && r.visibility.as_deref().unwrap_or("public") == "public"
                            && r.owner.login.to_lowercase() == org
                    })
                    .map(Repository::from))
            })
            .await?;
        match f.value {
            Some(value) => Ok(Fetched {
                value,
                cached: f.cached,
            }),
            None => Err(AppError::NotFound("Repository not found".into())),
        }
    }

    pub async fn readme(&self, name: &str) -> AppResult<Fetched<Readme>> {
        let repo = self.repository(name).await?;
        let canonical = repo.value.name.clone();
        let key = format!("readme:{}", canonical.to_lowercase());
        let path = format!("/repos/{}/{}/readme", self.org, canonical);
        let org = self.org.clone();
        let default_branch = repo.value.default_branch.clone();
        let f = self
            .cached(&key, || async {
                let Some(raw) = self.get_json::<GithubReadme>(&path).await? else {
                    return Ok(None);
                };
                if raw.size > MAX_README_BYTES || raw.encoding != "base64" {
                    return Ok(None);
                }
                let cleaned: String = raw.content.chars().filter(|c| !c.is_whitespace()).collect();
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(cleaned)
                    .map_err(|e| UpstreamError::Other(format!("readme decode: {e}")))?;
                let content = String::from_utf8_lossy(&bytes).into_owned();
                let dir = raw
                    .path
                    .rsplit_once('/')
                    .map(|(d, _)| format!("{d}/"))
                    .unwrap_or_default();
                let raw_base_url = format!(
                    "https://raw.githubusercontent.com/{org}/{canonical}/{default_branch}/{dir}"
                );
                Ok(Some(Readme {
                    name: raw.name,
                    path: raw.path,
                    encoding: "utf-8".into(),
                    content,
                    size: raw.size,
                    html_url: raw.html_url,
                    download_url: raw.download_url,
                    raw_base_url,
                }))
            })
            .await?;
        match f.value {
            Some(value) => Ok(Fetched {
                value,
                cached: f.cached,
            }),
            None => Err(AppError::NotFound("README not found".into())),
        }
    }

    pub async fn releases(&self, name: &str) -> AppResult<Fetched<Vec<Release>>> {
        let repo = self.repository(name).await?;
        let canonical = repo.value.name;
        let key = format!("releases:{}", canonical.to_lowercase());
        let path = format!("/repos/{}/{}/releases?per_page=30", self.org, canonical);
        let f = self
            .cached(&key, || async {
                Ok(self
                    .get_json::<Vec<GithubRelease>>(&path)
                    .await?
                    .map(|list| {
                        list.into_iter()
                            .filter(|r| !r.draft)
                            .map(Release::from)
                            .collect::<Vec<_>>()
                    }))
            })
            .await?;
        Ok(Fetched {
            value: f.value.unwrap_or_default(),
            cached: f.cached,
        })
    }

    pub async fn languages(&self, name: &str) -> AppResult<Fetched<Languages>> {
        let repo = self.repository(name).await?;
        let canonical = repo.value.name;
        let key = format!("languages:{}", canonical.to_lowercase());
        let path = format!("/repos/{}/{}/languages", self.org, canonical);
        let f = self
            .cached(&key, || async {
                Ok(self
                    .get_json::<BTreeMap<String, u64>>(&path)
                    .await?
                    .map(Languages::from_map))
            })
            .await?;
        Ok(Fetched {
            value: f
                .value
                .unwrap_or_else(|| Languages::from_map(BTreeMap::new())),
            cached: f.cached,
        })
    }

    pub async fn repository_stats(&self, name: &str) -> AppResult<Fetched<RepositoryStats>> {
        let repo = self.repository(name).await?;
        let canonical = repo.value.name.clone();
        let (languages, releases) =
            tokio::try_join!(self.languages(&canonical), self.releases(&canonical))?;
        let r = repo.value;
        let latest = releases
            .value
            .iter()
            .find(|rel| !rel.prerelease)
            .or(releases.value.first());
        Ok(Fetched {
            cached: repo.cached && languages.cached && releases.cached,
            value: RepositoryStats {
                name: r.name,
                stars: r.stars,
                forks: r.forks,
                watchers: r.watchers,
                open_issues: r.open_issues,
                size_kb: r.size_kb,
                language_count: languages.value.languages.len() as u32,
                primary_language: r.language,
                release_count: releases.value.len() as u32,
                latest_release: latest.map(|rel| rel.tag_name.clone()),
                created_at: r.created_at,
                updated_at: r.updated_at,
                pushed_at: r.pushed_at,
            },
        })
    }

    pub async fn organization_stats(&self) -> AppResult<Fetched<OrganizationStats>> {
        let repos = self.repositories().await?;
        Ok(Fetched {
            cached: repos.cached,
            value: compute_org_stats(&repos.value),
        })
    }
}

pub fn compute_org_stats(repos: &[Repository]) -> OrganizationStats {
    let mut languages: BTreeMap<String, u32> = BTreeMap::new();
    let mut topics: BTreeMap<String, u32> = BTreeMap::new();
    for r in repos {
        if let Some(l) = &r.language {
            *languages.entry(l.clone()).or_default() += 1;
        }
        for t in &r.topics {
            *topics.entry(t.clone()).or_default() += 1;
        }
    }
    let with_language: u32 = languages.values().sum();
    let mut language_shares: Vec<LanguageShare> = languages
        .into_iter()
        .map(|(name, count)| LanguageShare {
            percentage: if with_language == 0 {
                0.0
            } else {
                round1(count as f64 * 100.0 / with_language as f64)
            },
            name,
            repositories: count,
        })
        .collect();
    language_shares.sort_by(|a, b| {
        b.repositories
            .cmp(&a.repositories)
            .then_with(|| a.name.cmp(&b.name))
    });

    let mut by_update: Vec<&Repository> = repos.iter().collect();
    by_update.sort_by(|a, b| {
        b.pushed_at
            .as_deref()
            .unwrap_or(&b.updated_at)
            .cmp(a.pushed_at.as_deref().unwrap_or(&a.updated_at))
    });

    let most_starred = repos
        .iter()
        .filter(|r| r.stars > 0)
        .max_by(|a, b| a.stars.cmp(&b.stars).then_with(|| b.name.cmp(&a.name)))
        .map(RepositorySummary::from);

    OrganizationStats {
        public_repos: repos.len() as u32,
        source_repos: repos.iter().filter(|r| !r.fork).count() as u32,
        forked_repos: repos.iter().filter(|r| r.fork).count() as u32,
        archived_repos: repos.iter().filter(|r| r.archived).count() as u32,
        total_stars: repos.iter().map(|r| r.stars).sum(),
        total_forks: repos.iter().map(|r| r.forks).sum(),
        total_watchers: repos.iter().map(|r| r.watchers).sum(),
        total_open_issues: repos.iter().map(|r| r.open_issues).sum(),
        languages: language_shares,
        topics,
        most_starred,
        last_pushed_at: by_update
            .first()
            .map(|r| r.pushed_at.clone().unwrap_or_else(|| r.updated_at.clone())),
        recently_updated: by_update
            .into_iter()
            .take(5)
            .map(RepositorySummary::from)
            .collect(),
    }
}
