use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::errors::FieldError;

static EMAIL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[A-Za-z0-9.!#$%&'*+/=?^_`{|}~-]+@[A-Za-z0-9](?:[A-Za-z0-9-]{0,61}[A-Za-z0-9])?(?:\.[A-Za-z0-9](?:[A-Za-z0-9-]{0,61}[A-Za-z0-9])?)+$")
        .expect("valid regex")
});

static URL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)https?://|www\.").expect("valid regex"));

pub const NAME_MAX: usize = 100;
pub const EMAIL_MAX: usize = 254;
pub const SUBJECT_MAX: usize = 150;
pub const MESSAGE_MIN: usize = 20;
pub const MESSAGE_MAX: usize = 5000;
/// Submissions faster than this after the form was rendered are treated as bots.
pub const MIN_FILL_MS: i64 = 3_000;
pub const MAX_LINKS: usize = 3;

#[derive(Debug, Clone, Deserialize, Default)]
pub struct ContactRequest {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub message: String,
    /// Honeypot field. Real users never see or fill it.
    #[serde(default)]
    pub website: Option<String>,
    /// Unix epoch milliseconds when the form was rendered.
    #[serde(default)]
    pub started_at: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ValidContact {
    pub name: String,
    pub email: String,
    pub subject: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ContactAccepted {
    pub id: Uuid,
    pub received_at: String,
}

/// Outcome of spam heuristics. Spam is acknowledged but silently discarded so bots
/// get no signal about which check they failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpamVerdict {
    Clean,
    Spam(&'static str),
}

fn collapse(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn has_control_chars(s: &str, allow_newlines: bool) -> bool {
    s.chars()
        .any(|c| c.is_control() && !(allow_newlines && (c == '\n' || c == '\r' || c == '\t')))
}

impl ContactRequest {
    pub fn validate(&self) -> Result<ValidContact, Vec<FieldError>> {
        let mut errors = Vec::new();

        let name = collapse(&self.name);
        if name.is_empty() {
            errors.push(FieldError::new("name", "Name is required"));
        } else if name.chars().count() > NAME_MAX {
            errors.push(FieldError::new(
                "name",
                "Name must be at most 100 characters",
            ));
        } else if has_control_chars(&self.name, false) {
            errors.push(FieldError::new("name", "Name contains invalid characters"));
        }

        let email = self.email.trim().to_string();
        if email.is_empty() {
            errors.push(FieldError::new("email", "Email is required"));
        } else if email.len() > EMAIL_MAX || !EMAIL_RE.is_match(&email) {
            errors.push(FieldError::new("email", "Enter a valid email address"));
        }

        let subject = collapse(&self.subject);
        if subject.chars().count() < 3 {
            errors.push(FieldError::new(
                "subject",
                "Subject must be at least 3 characters",
            ));
        } else if subject.chars().count() > SUBJECT_MAX {
            errors.push(FieldError::new(
                "subject",
                "Subject must be at most 150 characters",
            ));
        } else if has_control_chars(&self.subject, false) {
            errors.push(FieldError::new(
                "subject",
                "Subject contains invalid characters",
            ));
        }

        let message = self.message.trim().replace("\r\n", "\n");
        let len = message.chars().count();
        if len < MESSAGE_MIN {
            errors.push(FieldError::new(
                "message",
                "Message must be at least 20 characters",
            ));
        } else if len > MESSAGE_MAX {
            errors.push(FieldError::new(
                "message",
                "Message must be at most 5000 characters",
            ));
        } else if has_control_chars(&message, true) {
            errors.push(FieldError::new(
                "message",
                "Message contains invalid characters",
            ));
        }

        if errors.is_empty() {
            Ok(ValidContact {
                name,
                email,
                subject,
                message,
            })
        } else {
            Err(errors)
        }
    }

    pub fn spam_verdict(&self, now_ms: i64) -> SpamVerdict {
        if self
            .website
            .as_deref()
            .is_some_and(|w| !w.trim().is_empty())
        {
            return SpamVerdict::Spam("honeypot");
        }
        if let Some(started) = self.started_at {
            if now_ms - started < MIN_FILL_MS {
                return SpamVerdict::Spam("too_fast");
            }
        }
        if URL_RE.find_iter(&self.message).count() > MAX_LINKS {
            return SpamVerdict::Spam("too_many_links");
        }
        SpamVerdict::Clean
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid() -> ContactRequest {
        ContactRequest {
            name: "Ada Lovelace".into(),
            email: "ada@example.com".into(),
            subject: "Project inquiry".into(),
            message: "Hello, I would like to talk about a project.".into(),
            website: None,
            started_at: Some(0),
        }
    }

    #[test]
    fn accepts_valid_submission() {
        let v = valid().validate().unwrap();
        assert_eq!(v.name, "Ada Lovelace");
        assert_eq!(valid().spam_verdict(10_000), SpamVerdict::Clean);
    }

    #[test]
    fn rejects_invalid_fields() {
        let req = ContactRequest {
            name: " ".into(),
            email: "not-an-email".into(),
            subject: "x".into(),
            message: "short".into(),
            ..Default::default()
        };
        let errors = req.validate().unwrap_err();
        let fields: Vec<_> = errors.iter().map(|e| e.field.as_str()).collect();
        assert_eq!(fields, vec!["name", "email", "subject", "message"]);
    }

    #[test]
    fn detects_spam() {
        let mut req = valid();
        req.website = Some("http://spam".into());
        assert_eq!(req.spam_verdict(10_000), SpamVerdict::Spam("honeypot"));

        let mut req = valid();
        req.started_at = Some(9_000);
        assert_eq!(req.spam_verdict(10_000), SpamVerdict::Spam("too_fast"));

        let mut req = valid();
        req.message = "http://a http://b http://c http://d plus some more text".into();
        assert_eq!(
            req.spam_verdict(10_000),
            SpamVerdict::Spam("too_many_links")
        );
    }

    #[test]
    fn rejects_header_injection_in_subject() {
        let mut req = valid();
        req.subject = "Hello\u{0007}there".into();
        assert!(req.validate().is_err());
    }
}
