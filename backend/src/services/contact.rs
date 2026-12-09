use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppResult,
    models::contact::{ContactAccepted, ValidContact},
};

pub async fn store_submission(
    db: &PgPool,
    contact: &ValidContact,
    ip_hash: &str,
    user_agent: Option<&str>,
) -> AppResult<ContactAccepted> {
    let id = Uuid::new_v4();
    let received_at = Utc::now();
    sqlx::query(
        "INSERT INTO contact_submissions (id, name, email, subject, message, ip_hash, user_agent, created_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(id)
    .bind(&contact.name)
    .bind(&contact.email)
    .bind(&contact.subject)
    .bind(&contact.message)
    .bind(ip_hash)
    .bind(user_agent.map(|ua| ua.chars().take(512).collect::<String>()))
    .bind(received_at)
    .execute(db)
    .await?;
    Ok(ContactAccepted {
        id,
        received_at: received_at.to_rfc3339(),
    })
}
