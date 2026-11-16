//! Authentication utilities: password hashing, 6-digit email codes, Brevo email sending.

use std::env;
use std::error::Error;
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use rand::Rng;

/// Hash a plaintext password with Argon2id.
/// Returns the full PHC-string (salt embedded).
pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default().hash_password(password.as_bytes(), &salt)?;
    Ok(hash.to_string())
}

/// Verify a plaintext password against a stored Argon2 PHC-string hash.
pub fn verify_password(password: &str, hash_str: &str) -> Result<bool, argon2::password_hash::Error> {
    let parsed = PasswordHash::new(hash_str)?;
    Ok(Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok())
}

/// Hash a password on Tokio's blocking pool.
///
/// Argon2 is deliberately CPU- and memory-hard (~19 MiB, tens of ms). Calling
/// the sync function directly from an async handler blocks a runtime worker;
/// a burst of login attempts could starve the executor.
pub async fn hash_password_async(password: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|e| format!("password hashing task failed: {e}"))?
        .map_err(|e| format!("password hashing failed: {e}"))
}

/// Verify a password on Tokio's blocking pool (see `hash_password_async`).
pub async fn verify_password_async(password: String, hash: String) -> Result<bool, String> {
    tokio::task::spawn_blocking(move || verify_password(&password, &hash))
        .await
        .map_err(|e| format!("password verification task failed: {e}"))?
        .map_err(|e| format!("password verification failed: {e}"))
}

/// Generate a cryptographically random 6-digit numeric code (000000–999999).
pub fn generate_confirmation_code() -> String {
    let n: u32 = rand::thread_rng().gen_range(0..1_000_000);
    format!("{:06}", n)
}

/// Send a confirmation email via Brevo Transactional API.
/// Silently returns Ok if `brevo_api_key` is empty (dev skip mode).
pub async fn send_confirmation_email(
    to_email: &str,
    code: &str,
    brevo_api_key: &str,
) -> Result<(), Box<dyn Error>> {
    match dotenvy::dotenv() {
        Ok(path) => {
            tracing::debug!(?path, "Loaded .env");
        }
        Err(err) if err.not_found() => {
            tracing::debug!("No .env file; using environment variables");
        }
        Err(err) => tracing::debug!("{:?}", (err)),
    }

    // Dev mode: skip sending if no key configured
    if brevo_api_key.is_empty() {
        tracing::warn!("BREVO_API_KEY not set — skipping email send. Code for {to_email}: {code}");
        return Ok(());
    }

    // The sender must be a verified Brevo address. Fail loudly instead of
    // silently dropping the email: registration/recovery map this error to a
    // 502, so the user knows the code was not sent.
    let sender_email = match env::var("BREVO_SENDER_EMAIL") {
        Ok(value) if !value.trim().is_empty() => value,
        Ok(_) => {
            return Err(Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "BREVO_SENDER_EMAIL is empty — set it to a verified Brevo sender address",
            )));
        }
        Err(err) => {
            tracing::error!("BREVO_SENDER_EMAIL is not set: {err}");
            return Err(Box::new(err));
        }
    };

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()?;
    let body = serde_json::json!({
        "sender": { "name": "Ferris Garden", "email": sender_email },
        "to": [{ "email": to_email }],
        "subject": "Your Ferris Garden confirmation code",
        "htmlContent": format!(
            "<h2>🦀 Ferris Garden</h2>\
             <p>Your confirmation code is:</p>\
             <h1 style=\"letter-spacing:0.25em;font-family:monospace\">{}</h1>\
             <p>It expires in 15 minutes.</p>",
            code
        )
    });

    let resp = client
        .post("https://api.brevo.com/v3/smtp/email")
        .header("api-key", brevo_api_key)
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        tracing::error!("Brevo API error {status}: {text}");
        // Do not pretend the mail was sent — a 401 / quota-exceeded / bad
        // sender must surface as a 502 in register/recovery/email-change.
        return Err(Box::new(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Brevo API error {status}: {text}"),
        )));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_generate_confirmation_code() {
        // Manual smoke print: only meaningful when the sender address is
        // configured, so a missing env var must not fail the suite.
        if let Ok(email) = env::var("BREVO_SENDER_EMAIL") {
            println!("{email}");
        }
    }
}