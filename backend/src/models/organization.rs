use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::repository::RepositorySummary;

/// Organization as returned by the GitHub REST API (only the fields we use).
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GithubOrganization {
    pub login: String,
    pub id: u64,
    pub name: Option<String>,
    pub description: Option<String>,
    pub avatar_url: String,
    pub html_url: String,
    pub blog: Option<String>,
    pub location: Option<String>,
    pub email: Option<String>,
    pub twitter_username: Option<String>,
    pub is_verified: Option<bool>,
    pub public_repos: u32,
    pub followers: Option<u32>,
    pub created_at: String,
    pub updated_at: Option<String>,
}

/// Public organization information exposed by `GET /v1/org`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Organization {
    pub login: String,
    pub name: String,
    pub description: Option<String>,
    pub github_url: String,
    pub avatar_url: String,
    pub website: Option<String>,
    pub location: Option<String>,
    pub email: Option<String>,
    pub twitter_username: Option<String>,
    pub is_verified: bool,
    pub public_repos: u32,
    pub followers: Option<u32>,
    pub created_at: String,
    pub updated_at: Option<String>,
}

impl From<GithubOrganization> for Organization {
    fn from(o: GithubOrganization) -> Self {
        let name = o
            .name
            .clone()
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| o.login.clone());
        Self {
            name,
            login: o.login,
            description: o.description.filter(|d| !d.trim().is_empty()),
            github_url: o.html_url,
            avatar_url: o.avatar_url,
            website: o.blog.filter(|b| !b.trim().is_empty()),
            location: o.location.filter(|l| !l.trim().is_empty()),
            email: o.email.filter(|e| !e.trim().is_empty()),
            twitter_username: o.twitter_username,
            is_verified: o.is_verified.unwrap_or(false),
            public_repos: o.public_repos,
            followers: o.followers,
            created_at: o.created_at,
            updated_at: o.updated_at,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LanguageShare {
    pub name: String,
    /// Number of public repositories whose primary language is this language.
    pub repositories: u32,
    /// Share of public repositories, 0–100, rounded to one decimal.
    pub percentage: f64,
}

/// Aggregated statistics exposed by `GET /v1/org/stats`. Every number is derived
/// directly from the public repositories returned by GitHub.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizationStats {
    pub public_repos: u32,
    pub source_repos: u32,
    pub forked_repos: u32,
    pub archived_repos: u32,
    pub total_stars: u64,
    pub total_forks: u64,
    pub total_watchers: u64,
    pub total_open_issues: u64,
    pub languages: Vec<LanguageShare>,
    pub topics: BTreeMap<String, u32>,
    pub most_starred: Option<RepositorySummary>,
    pub recently_updated: Vec<RepositorySummary>,
    pub last_pushed_at: Option<String>,
}
