use std::env;

use axum::{Json, Router, extract::DefaultBodyLimit, http::StatusCode, routing::post};
use lettre::{
    Address, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
    message::Mailbox, transport::smtp::authentication::Credentials,
};
use serde::Deserialize;
use serde_json::{Value, json};
use tower_http::services::{ServeDir, ServeFile};

#[derive(Default, Deserialize)]
#[serde(default)]
struct Contact {
    email: String,
    message: String,
}

type Reply = (StatusCode, Json<Value>);

fn error(status: StatusCode, text: &str) -> Reply {
    (status, Json(json!({ "error": text })))
}

async fn send_email(Json(contact): Json<Contact>) -> Reply {
    if contact.email.trim().is_empty() || contact.message.trim().is_empty() {
        return error(StatusCode::BAD_REQUEST, "Please fill in all fields.");
    }
    let Ok(sender) = contact.email.trim().parse::<Address>() else {
        return error(StatusCode::BAD_REQUEST, "Invalid email address.");
    };
    match deliver(sender, contact.message).await {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({ "success": true, "message": "Email sent successfully!" })),
        ),
        Err(e) => {
            eprintln!("Email error: {e}");
            error(StatusCode::INTERNAL_SERVER_ERROR, "Failed to send email.")
        }
    }
}

async fn deliver(
    sender: Address,
    message: String,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let user = env::var("EMAIL_USER")?;
    let owner = Mailbox::new(None, user.parse()?);
    // Teks polos, jadi isi pesan tidak bisa menyisipkan HTML.
    let mail = Message::builder()
        .from(owner.clone())
        .to(owner)
        .reply_to(Mailbox::new(None, sender.clone()))
        .subject("New Message from Portfolio Contact Form")
        .body(format!("From: {sender}\n\n{message}"))?;
    AsyncSmtpTransport::<Tokio1Executor>::starttls_relay("smtp.gmail.com")?
        .credentials(Credentials::new(user, env::var("EMAIL_PASS")?))
        .build()
        .send(mail)
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Router::new()
        .route("/api/send-email", post(send_email))
        .route(
            "/api/{*path}",
            axum::routing::any(|| async { error(StatusCode::NOT_FOUND, "Not found") }),
        )
        .layer(DefaultBodyLimit::max(100 * 1024))
        .fallback_service(ServeDir::new("dist").fallback(ServeFile::new("dist/index.html")));

    let port = env::var("PORT").unwrap_or_else(|_| "3000".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}")).await?;
    axum::serve(listener, app)
        // SIGINT; Dockerfile memakai STOPSIGNAL SIGINT agar pod berhenti cepat.
        .with_graceful_shutdown(async {
            tokio::signal::ctrl_c().await.expect("signal handler");
        })
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn rejects_bad_input_before_sending() {
        for (email, message) in [("", "hi"), ("a@b.co", " "), ("a@b.co\r\nBcc: x@y.z", "hi")] {
            let contact = Contact { email: email.into(), message: message.into() };
            assert_eq!(send_email(Json(contact)).await.0, StatusCode::BAD_REQUEST);
        }
    }
}
