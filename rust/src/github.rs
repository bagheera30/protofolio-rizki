//! Daftar repo GitHub, disimpan sementara karena API tanpa token dibatasi 60 request per jam.
use std::{sync::Arc, time::Duration};

use serde::Deserialize;
use tokio::{sync::Mutex, time::Instant};

const URL: &str = "https://api.github.com/users/bagheera30/repos?per_page=100&sort=updated";
const PER_PAGE: usize = 9;

#[derive(Clone, Deserialize)]
pub struct Repo {
    pub name: String,
    pub description: Option<String>,
    pub language: Option<String>,
    pub stargazers_count: u32,
    pub forks_count: u32,
    pub updated_at: String,
    pub html_url: String,
}

impl Repo {
    /// "2026-12-24T..." menjadi "Dec 2026".
    pub fn updated(&self) -> String {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let mut parts = self.updated_at.split('-');
        let year = parts.next().unwrap_or_default();
        let month = parts.next().and_then(|m| m.parse::<usize>().ok()).unwrap_or(0);
        match month.checked_sub(1).and_then(|m| MONTHS.get(m)) {
            Some(name) => format!("{name} {year}"),
            None => year.to_string(),
        }
    }
}

pub struct RepoPage {
    pub query: String,
    pub items: Vec<Repo>,
    pub page: usize,
    pub pages: usize,
    pub failed: bool,
}

pub fn paginate(repos: Option<Arc<Vec<Repo>>>, query: String, page: usize) -> RepoPage {
    let needle = query.trim().to_lowercase();
    let found: Vec<&Repo> = repos
        .iter()
        .flat_map(|list| list.iter())
        .filter(|r| r.name.to_lowercase().contains(&needle))
        .collect();
    let pages = found.len().div_ceil(PER_PAGE).max(1);
    let page = page.clamp(1, pages);
    RepoPage {
        items: found.into_iter().skip((page - 1) * PER_PAGE).take(PER_PAGE).cloned().collect(),
        failed: repos.is_none(),
        query,
        page,
        pages,
    }
}

#[derive(Default)]
struct Cache {
    repos: Option<Arc<Vec<Repo>>>,
    next_fetch: Option<Instant>,
}

#[derive(Default)]
pub struct GitHub {
    client: reqwest::Client,
    cache: Mutex<Cache>,
}

impl GitHub {
    /// `None` hanya kalau GitHub belum pernah berhasil dihubungi.
    pub async fn repos(&self) -> Option<Arc<Vec<Repo>>> {
        let mut cache = self.cache.lock().await;
        if cache.next_fetch.is_none_or(|t| Instant::now() >= t) {
            let wait = match self.fetch().await {
                Ok(repos) => {
                    cache.repos = Some(Arc::new(repos));
                    600
                }
                Err(e) => {
                    eprintln!("GitHub error: {e}");
                    60
                }
            };
            cache.next_fetch = Some(Instant::now() + Duration::from_secs(wait));
        }
        cache.repos.clone()
    }

        async fn fetch(&self) -> reqwest::Result<Vec<Repo>> {
        let mut request = self
            .client
            .get(URL)
            .header("User-Agent", "portfolio-server")
            .timeout(Duration::from_secs(8));
        // Dengan token, batasnya naik dari 60 menjadi 5000 request per jam.
        let token = std::env::var("GITHUB_TOKEN").unwrap_or_default();
        if !token.trim().is_empty() {
            request = request.bearer_auth(token.trim());
        }
        let mut repos: Vec<Repo> = request
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        repos.sort_by_key(|r| std::cmp::Reverse(r.stargazers_count));
        Ok(repos)
    }
}
