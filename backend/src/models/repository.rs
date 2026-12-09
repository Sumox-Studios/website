use std::collections::BTreeMap;
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::errors::{AppError, FieldError};

static NAME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z0-9](?:[A-Za-z0-9._-]{0,99})$").expect("valid regex"));

/// Validates GitHub organization or repository names. Rejects path traversal and
/// anything that is not a plain name so user input never alters upstream URLs.
pub fn is_valid_github_name(name: &str) -> bool {
    NAME_RE.is_match(name) && name != "." && name != ".." && !name.contains("..")
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GithubLicense {
    pub key: Option<String>,
    pub name: Option<String>,
    pub spdx_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GithubOwner {
    pub login: String,
    pub avatar_url: String,
    pub html_url: String,
}

/// Repository as returned by the GitHub REST API (only the fields we use).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GithubRepository {
    pub id: u64,
    pub name: String,
    pub full_name: String,
    pub private: bool,
    pub owner: GithubOwner,
    pub html_url: String,
    pub description: Option<String>,
    pub fork: bool,
    pub homepage: Option<String>,
    pub language: Option<String>,
    pub stargazers_count: u64,
    pub watchers_count: u64,
    pub forks_count: u64,
    pub open_issues_count: u64,
    pub size: u64,
    pub default_branch: String,
    #[serde(default)]
    pub topics: Vec<String>,
    pub archived: bool,
    #[serde(default)]
    pub is_template: bool,
    pub license: Option<GithubLicense>,
    pub visibility: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub pushed_at: Option<String>,
    pub subscribers_count: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct License {
    pub key: Option<String>,
    pub name: Option<String>,
    pub spdx_id: Option<String>,
}

/// Public repository representation returned by the API.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Repository {
    pub id: u64,
    pub name: String,
    pub full_name: String,
    pub description: Option<String>,
    pub html_url: String,
    pub homepage: Option<String>,
    pub language: Option<String>,
    pub topics: Vec<String>,
    pub stars: u64,
    pub forks: u64,
    pub watchers: u64,
    pub open_issues: u64,
    pub size_kb: u64,
    pub default_branch: String,
    pub license: Option<License>,
    pub fork: bool,
    pub archived: bool,
    pub is_template: bool,
    pub owner_login: String,
    pub owner_avatar_url: String,
    pub created_at: String,
    pub updated_at: String,
    pub pushed_at: Option<String>,
}

impl From<GithubRepository> for Repository {
    fn from(r: GithubRepository) -> Self {
        Self {
            id: r.id,
            name: r.name,
            full_name: r.full_name,
            description: r.description.filter(|d| !d.trim().is_empty()),
            html_url: r.html_url,
            homepage: r.homepage.filter(|h| !h.trim().is_empty()),
            language: r.language,
            topics: r.topics,
            stars: r.stargazers_count,
            forks: r.forks_count,
            watchers: r.subscribers_count.unwrap_or(r.watchers_count),
            open_issues: r.open_issues_count,
            size_kb: r.size,
            default_branch: r.default_branch,
            license: r.license.map(|l| License {
                key: l.key,
                name: l.name,
                spdx_id: l.spdx_id,
            }),
            fork: r.fork,
            archived: r.archived,
            is_template: r.is_template,
            owner_login: r.owner.login,
            owner_avatar_url: r.owner.avatar_url,
            created_at: r.created_at,
            updated_at: r.updated_at,
            pushed_at: r.pushed_at,
        }
    }
}

/// Compact representation used inside statistics responses.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RepositorySummary {
    pub name: String,
    pub description: Option<String>,
    pub html_url: String,
    pub language: Option<String>,
    pub stars: u64,
    pub forks: u64,
    pub updated_at: String,
    pub pushed_at: Option<String>,
}

impl From<&Repository> for RepositorySummary {
    fn from(r: &Repository) -> Self {
        Self {
            name: r.name.clone(),
            description: r.description.clone(),
            html_url: r.html_url.clone(),
            language: r.language.clone(),
            stars: r.stars,
            forks: r.forks,
            updated_at: r.updated_at.clone(),
            pushed_at: r.pushed_at.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RepositoryStats {
    pub name: String,
    pub stars: u64,
    pub forks: u64,
    pub watchers: u64,
    pub open_issues: u64,
    pub size_kb: u64,
    pub language_count: u32,
    pub primary_language: Option<String>,
    pub release_count: u32,
    pub latest_release: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub pushed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Readme {
    pub name: String,
    pub path: String,
    pub encoding: String,
    pub content: String,
    pub size: u64,
    pub html_url: Option<String>,
    pub download_url: Option<String>,
    /// Base URL for resolving relative links and images inside the README.
    pub raw_base_url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GithubReadme {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub content: String,
    pub encoding: String,
    pub html_url: Option<String>,
    pub download_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GithubReleaseAsset {
    pub name: String,
    pub size: u64,
    pub download_count: u64,
    pub content_type: String,
    pub browser_download_url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GithubRelease {
    pub id: u64,
    pub tag_name: String,
    pub name: Option<String>,
    pub body: Option<String>,
    pub html_url: String,
    pub draft: bool,
    pub prerelease: bool,
    pub created_at: String,
    pub published_at: Option<String>,
    #[serde(default)]
    pub assets: Vec<GithubReleaseAsset>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReleaseAsset {
    pub name: String,
    pub size: u64,
    pub download_count: u64,
    pub content_type: String,
    pub download_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Release {
    pub id: u64,
    pub tag_name: String,
    pub name: String,
    pub body: Option<String>,
    pub html_url: String,
    pub prerelease: bool,
    pub created_at: String,
    pub published_at: Option<String>,
    pub assets: Vec<ReleaseAsset>,
}

impl From<GithubRelease> for Release {
    fn from(r: GithubRelease) -> Self {
        Self {
            id: r.id,
            name: r
                .name
                .filter(|n| !n.trim().is_empty())
                .unwrap_or_else(|| r.tag_name.clone()),
            tag_name: r.tag_name,
            body: r.body.filter(|b| !b.trim().is_empty()),
            html_url: r.html_url,
            prerelease: r.prerelease,
            created_at: r.created_at,
            published_at: r.published_at,
            assets: r
                .assets
                .into_iter()
                .map(|a| ReleaseAsset {
                    name: a.name,
                    size: a.size,
                    download_count: a.download_count,
                    content_type: a.content_type,
                    download_url: a.browser_download_url,
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Language {
    pub name: String,
    pub bytes: u64,
    pub percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Languages {
    pub total_bytes: u64,
    pub languages: Vec<Language>,
}

impl Languages {
    pub fn from_map(map: BTreeMap<String, u64>) -> Self {
        let total: u64 = map.values().sum();
        let mut languages: Vec<Language> = map
            .into_iter()
            .map(|(name, bytes)| Language {
                percentage: if total == 0 {
                    0.0
                } else {
                    round1(bytes as f64 * 100.0 / total as f64)
                },
                name,
                bytes,
            })
            .collect();
        languages.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
        Self {
            total_bytes: total,
            languages,
        }
    }
}

pub fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

// ---------------------------------------------------------------------------
// Listing query
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SortField {
    Updated,
    Pushed,
    Created,
    Stars,
    Forks,
    Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Asc,
    Desc,
}

/// Raw query string for `GET /v1/repos`. Parsed leniently, then validated.
#[derive(Debug, Default, Deserialize)]
pub struct RepoListQueryRaw {
    pub page: Option<String>,
    pub per_page: Option<String>,
    pub sort: Option<String>,
    pub direction: Option<String>,
    pub language: Option<String>,
    pub search: Option<String>,
    pub include_forks: Option<String>,
    pub include_archived: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RepoListQuery {
    pub page: u32,
    pub per_page: u32,
    pub sort: SortField,
    pub direction: Direction,
    pub language: Option<String>,
    pub search: Option<String>,
    pub include_forks: bool,
    pub include_archived: bool,
}

pub const MAX_PER_PAGE: u32 = 100;
pub const DEFAULT_PER_PAGE: u32 = 12;

fn parse_bool_param(field: &str, raw: Option<&str>, default: bool) -> Result<bool, FieldError> {
    match raw.map(|s| s.trim().to_ascii_lowercase()) {
        None => Ok(default),
        Some(v) if v.is_empty() => Ok(default),
        Some(v) if v == "true" || v == "1" => Ok(true),
        Some(v) if v == "false" || v == "0" => Ok(false),
        Some(_) => Err(FieldError::new(field, "must be true or false")),
    }
}

impl RepoListQueryRaw {
    pub fn validate(self) -> Result<RepoListQuery, AppError> {
        let mut errors = Vec::new();

        let page = match self
            .page
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            None => 1,
            Some(p) => match p.parse::<u32>() {
                Ok(n) if (1..=10_000).contains(&n) => n,
                _ => {
                    errors.push(FieldError::new(
                        "page",
                        "must be an integer between 1 and 10000",
                    ));
                    1
                }
            },
        };

        let per_page = match self
            .per_page
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            None => DEFAULT_PER_PAGE,
            Some(p) => match p.parse::<u32>() {
                Ok(n) if (1..=MAX_PER_PAGE).contains(&n) => n,
                _ => {
                    errors.push(FieldError::new(
                        "per_page",
                        "must be an integer between 1 and 100",
                    ));
                    DEFAULT_PER_PAGE
                }
            },
        };

        let sort = match self
            .sort
            .as_deref()
            .map(|s| s.trim().to_ascii_lowercase())
            .as_deref()
        {
            None | Some("") | Some("updated") => SortField::Updated,
            Some("pushed") => SortField::Pushed,
            Some("created") => SortField::Created,
            Some("stars") => SortField::Stars,
            Some("forks") => SortField::Forks,
            Some("name") => SortField::Name,
            Some(_) => {
                errors.push(FieldError::new(
                    "sort",
                    "must be one of: updated, pushed, created, stars, forks, name",
                ));
                SortField::Updated
            }
        };

        let default_direction = if sort == SortField::Name {
            Direction::Asc
        } else {
            Direction::Desc
        };
        let direction = match self
            .direction
            .as_deref()
            .map(|s| s.trim().to_ascii_lowercase())
            .as_deref()
        {
            None | Some("") => default_direction,
            Some("asc") => Direction::Asc,
            Some("desc") => Direction::Desc,
            Some(_) => {
                errors.push(FieldError::new("direction", "must be asc or desc"));
                default_direction
            }
        };

        let language = self
            .language
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty());
        if language.as_ref().is_some_and(|l| l.chars().count() > 50) {
            errors.push(FieldError::new("language", "must be at most 50 characters"));
        }

        let search = self
            .search
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        if search.as_ref().is_some_and(|s| s.chars().count() > 100) {
            errors.push(FieldError::new("search", "must be at most 100 characters"));
        }

        let include_forks = parse_bool_param("include_forks", self.include_forks.as_deref(), true)
            .unwrap_or_else(|e| {
                errors.push(e);
                true
            });
        let include_archived =
            parse_bool_param("include_archived", self.include_archived.as_deref(), true)
                .unwrap_or_else(|e| {
                    errors.push(e);
                    true
                });

        if !errors.is_empty() {
            return Err(AppError::Validation(errors));
        }

        Ok(RepoListQuery {
            page,
            per_page,
            sort,
            direction,
            language,
            search,
            include_forks,
            include_archived,
        })
    }
}

/// Filters, sorts and paginates repositories. Returns the page and the total match count.
pub fn apply_query(repos: &[Repository], q: &RepoListQuery) -> (Vec<Repository>, u32) {
    let search = q.search.as_ref().map(|s| s.to_lowercase());
    let language = q.language.as_ref().map(|l| l.to_lowercase());

    let mut filtered: Vec<&Repository> = repos
        .iter()
        .filter(|r| q.include_forks || !r.fork)
        .filter(|r| q.include_archived || !r.archived)
        .filter(|r| match &language {
            None => true,
            Some(l) => r
                .language
                .as_ref()
                .is_some_and(|rl| rl.to_lowercase() == *l),
        })
        .filter(|r| match &search {
            None => true,
            Some(s) => {
                r.name.to_lowercase().contains(s)
                    || r.description
                        .as_ref()
                        .is_some_and(|d| d.to_lowercase().contains(s))
                    || r.topics.iter().any(|t| t.to_lowercase().contains(s))
            }
        })
        .collect();

    filtered.sort_by(|a, b| {
        let ord = match q.sort {
            SortField::Updated => a.updated_at.cmp(&b.updated_at),
            SortField::Pushed => a.pushed_at.cmp(&b.pushed_at),
            SortField::Created => a.created_at.cmp(&b.created_at),
            SortField::Stars => a.stars.cmp(&b.stars),
            SortField::Forks => a.forks.cmp(&b.forks),
            SortField::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        };
        let ord = match q.direction {
            Direction::Asc => ord,
            Direction::Desc => ord.reverse(),
        };
        ord.then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });

    let total = filtered.len() as u32;
    let start = ((q.page - 1) as usize).saturating_mul(q.per_page as usize);
    let page = filtered
        .into_iter()
        .skip(start)
        .take(q.per_page as usize)
        .cloned()
        .collect();
    (page, total)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo(name: &str, lang: Option<&str>, stars: u64, updated: &str) -> Repository {
        Repository {
            id: 1,
            name: name.into(),
            full_name: format!("Sumox-Studios/{name}"),
            description: Some(format!("{name} description")),
            html_url: format!("https://github.com/Sumox-Studios/{name}"),
            homepage: None,
            language: lang.map(Into::into),
            topics: vec!["tooling".into()],
            stars,
            forks: 0,
            watchers: 0,
            open_issues: 0,
            size_kb: 1,
            default_branch: "main".into(),
            license: None,
            fork: false,
            archived: false,
            is_template: false,
            owner_login: "Sumox-Studios".into(),
            owner_avatar_url: String::new(),
            created_at: "2026-01-01T00:00:00Z".into(),
            updated_at: updated.into(),
            pushed_at: None,
        }
    }

    #[test]
    fn validates_names() {
        assert!(is_valid_github_name("website"));
        assert!(is_valid_github_name("Sumox-Studios"));
        assert!(is_valid_github_name("my.repo_name-2"));
        assert!(!is_valid_github_name(".."));
        assert!(!is_valid_github_name("a/b"));
        assert!(!is_valid_github_name("a..b"));
        assert!(!is_valid_github_name(""));
        assert!(!is_valid_github_name(".hidden"));
        assert!(!is_valid_github_name("name%2F"));
        assert!(!is_valid_github_name(&"a".repeat(101)));
    }

    #[test]
    fn query_defaults() {
        let q = RepoListQueryRaw::default().validate().unwrap();
        assert_eq!(q.page, 1);
        assert_eq!(q.per_page, DEFAULT_PER_PAGE);
        assert_eq!(q.sort, SortField::Updated);
        assert_eq!(q.direction, Direction::Desc);
    }

    #[test]
    fn query_rejects_invalid_values() {
        let raw = RepoListQueryRaw {
            page: Some("0".into()),
            per_page: Some("500".into()),
            sort: Some("random".into()),
            direction: Some("up".into()),
            ..Default::default()
        };
        match raw.validate() {
            Err(AppError::Validation(errors)) => assert_eq!(errors.len(), 4),
            other => panic!("expected validation error, got {other:?}"),
        }
    }

    #[test]
    fn filters_sorts_and_paginates() {
        let repos = vec![
            repo("alpha", Some("Rust"), 5, "2026-03-01T00:00:00Z"),
            repo("beta", Some("TypeScript"), 10, "2026-02-01T00:00:00Z"),
            repo("gamma", Some("Rust"), 1, "2026-04-01T00:00:00Z"),
        ];
        let q = RepoListQueryRaw {
            sort: Some("stars".into()),
            ..Default::default()
        }
        .validate()
        .unwrap();
        let (page, total) = apply_query(&repos, &q);
        assert_eq!(total, 3);
        assert_eq!(page[0].name, "beta");

        let q = RepoListQueryRaw {
            language: Some("rust".into()),
            per_page: Some("1".into()),
            page: Some("2".into()),
            ..Default::default()
        }
        .validate()
        .unwrap();
        let (page, total) = apply_query(&repos, &q);
        assert_eq!(total, 2);
        assert_eq!(page.len(), 1);
        assert_eq!(page[0].name, "alpha");

        let q = RepoListQueryRaw {
            search: Some("GAM".into()),
            ..Default::default()
        }
        .validate()
        .unwrap();
        let (page, _) = apply_query(&repos, &q);
        assert_eq!(page.len(), 1);
        assert_eq!(page[0].name, "gamma");
    }

    #[test]
    fn language_percentages() {
        let mut map = BTreeMap::new();
        map.insert("Rust".to_string(), 750);
        map.insert("Shell".to_string(), 250);
        let langs = Languages::from_map(map);
        assert_eq!(langs.total_bytes, 1000);
        assert_eq!(langs.languages[0].name, "Rust");
        assert_eq!(langs.languages[0].percentage, 75.0);
    }
}
