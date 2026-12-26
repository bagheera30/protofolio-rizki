mod content;
mod data;
mod github;
mod radar;

use std::{env, sync::Arc};

use askama::Template;
use axum::{
    Form, Router,
    extract::{DefaultBodyLimit, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
};
use lettre::{
    Address, AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor, message::Mailbox,
    transport::smtp::authentication::Credentials,
};
use serde::Deserialize;
use tower_http::services::{ServeDir, ServeFile};

use content::{Content, Store};
use github::{GitHub, RepoPage};
use radar::Radar;

#[derive(Template)]
#[template(path = "home.html")]
struct HomePage {
    profile: String,
    cv: String,
    email: String,
    radar: Radar,
    content: Arc<Content>,
}

#[derive(Template)]
#[template(path = "projects.html")]
struct ProjectsPage {
    repos: Option<RepoPage>,
    content: Arc<Content>,
}

#[derive(Template)]
#[template(path = "certificates.html")]
struct CertificatesPage {
    content: Arc<Content>,
}

#[derive(Template)]
#[template(path = "journey.html")]
struct JourneyPage {
    content: Arc<Content>,
}

#[derive(Template)]
#[template(path = "contact.html")]
struct ContactPage {
    form: Contact,
    email: String,
    error: Option<&'static str>,
    sent: bool,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Contact {
    email: String,
    message: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Params {
    tab: String,
    q: String,
    page: usize,
    sent: Option<String>,
}

struct App {
    github: GitHub,
    store: Arc<Store>,
}

fn render(page: impl Template) -> Response {
    match page.render() {
        Ok(html) => Html(html).into_response(),
        Err(e) => {
            eprintln!("Template error: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// Setelan opsional; bagian halaman yang memakainya disembunyikan kalau kosong.
fn setting(name: &str) -> String {
    env::var(name).unwrap_or_default().trim().to_string()
}

async fn home(State(app): State<Arc<App>>) -> Response {
    let content = app.store.get();
    // Nama VITE_* dipertahankan supaya .env yang sudah ada tetap bisa dipakai.
    render(HomePage {
        profile: setting("VITE_URL_PROFILE"),
        cv: setting("VITE_URL_DOWNLOAD_CV"),
        email: setting("CONTACT_EMAIL"),
        radar: radar::radar(&content.skills),
        content,
    })
}

async fn projects(State(app): State<Arc<App>>, Query(params): Query<Params>) -> Response {
    let repos = match params.tab.as_str() {
        "repos" => Some(github::paginate(app.github.repos().await, params.q, params.page)),
        _ => None,
    };
    render(ProjectsPage { repos, content: app.store.get() })
}

async fn certificates(State(app): State<Arc<App>>) -> Response {
    render(CertificatesPage { content: app.store.get() })
}

async fn journey(State(app): State<Arc<App>>) -> Response {
    render(JourneyPage { content: app.store.get() })
}

fn contact_page(form: Contact, error: Option<&'static str>, sent: bool) -> Response {
    render(ContactPage { form, email: setting("CONTACT_EMAIL"), error, sent })
}

async fn contact(Query(params): Query<Params>) -> Response {
    contact_page(Contact::default(), None, params.sent.is_some())
}

async fn send_contact(Form(form): Form<Contact>) -> Response {
    let (status, text) = if form.email.trim().is_empty() || form.message.trim().is_empty() {
        (StatusCode::BAD_REQUEST, "Please fill in all fields.")
    } else if let Ok(sender) = form.email.trim().parse::<Address>() {
        match deliver(sender, &form.message).await {
            // Redirect supaya refresh tidak mengirim ulang pesan.
            Ok(()) => return Redirect::to("/contact?sent=1").into_response(),
            Err(e) => {
                eprintln!("Email error: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Failed to send message. Please try again later.")
            }
        }
    } else {
        (StatusCode::BAD_REQUEST, "Invalid email address.")
    };
    (status, contact_page(form, Some(text), false)).into_response()
}

async fn deliver(
    sender: Address,
    message: &str,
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

// Jalankan dari root projek: folder public/ dan rust/static/ dibaca relatif dari sana.
#[tokio::main]
async fn main() -> std::io::Result<()> {
    let state = Arc::new(App { github: GitHub::default(), store: Store::start().await });
    let app = Router::new()
        .route("/", get(home))
        .route("/projek", get(projects))
        .route("/certificates", get(certificates))
        .route("/journey", get(journey))
        .route("/contact", get(contact).post(send_contact))
        .layer(DefaultBodyLimit::max(100 * 1024))
        .route_service("/logo.svg", ServeFile::new("public/logo.svg"))
        .nest_service("/certif", ServeDir::new("public/certif"))
        .nest_service("/static", ServeDir::new("rust/static"))
        .fallback(async || Redirect::to("/"))
        .with_state(state);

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
    use github::{Repo, paginate};

    #[tokio::test]
    async fn rejects_bad_input_before_sending() {
        for (email, message) in [("", "hi"), ("visitor", "hi"), ("visitor\r\nBcc: other", "hi")] {
            let form = Contact { email: email.into(), message: message.into() };
            assert_eq!(send_contact(Form(form)).await.status(), StatusCode::BAD_REQUEST);
        }
    }

    #[test]
    fn searches_and_clamps_pages() {
        let repo = |i: usize| Repo {
            name: format!("Repo-{i}"),
            description: None,
            language: None,
            stargazers_count: 0,
            forks_count: 0,
            updated_at: "2026-12-24T00:00:00Z".into(),
            html_url: String::new(),
        };
        let all = Some(Arc::new((0..20).map(repo).collect::<Vec<_>>()));
        let last = paginate(all.clone(), String::new(), 99);
        assert_eq!((last.page, last.pages, last.items.len()), (3, 3, 2));
        let one = paginate(all, "repo-7".into(), 3);
        assert_eq!((one.page, one.items.len()), (1, 1));
        assert_eq!(one.items[0].updated(), "Dec 2026");
        assert!(paginate(None, String::new(), 1).failed);
    }
}
