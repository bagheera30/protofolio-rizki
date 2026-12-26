//! Isi portofolio dari PostgreSQL (DATABASE_URL), diperbarui tiap menit di latar belakang.
//! Selama database belum pernah terbaca, yang tampil adalah cadangan di data.rs.
use std::{
    collections::HashMap,
    env,
    sync::{Arc, RwLock},
    time::Duration,
};

use tokio::time::{sleep, timeout};
use tokio_postgres::NoTls;

use crate::data;

const REFRESH: Duration = Duration::from_secs(60);
const LIMIT: Duration = Duration::from_secs(5);

type Error = Box<dyn std::error::Error + Send + Sync>;

pub struct Project {
    pub title: String,
    pub desc: String,
    pub link: String,
    pub github: String,
    pub stack: Vec<String>,
}

pub struct Certificate {
    pub title: String,
    pub org: String,
    pub year: String,
    pub img: String,
    pub id: String,
    pub link: String,
}

pub struct Journey {
    pub category: String,
    pub period: String,
    pub title: String,
    pub company: String,
    pub description: String,
    pub technologies: Vec<String>,
}

pub struct Content {
    pub projects: Vec<Project>,
    pub certificates: Vec<Certificate>,
    pub journeys: Vec<Journey>,
    pub tech_stack: Vec<(String, String)>,
    pub skills: Vec<(String, f64)>,
    logos: HashMap<String, String>,
}

impl Content {
    /// Logo dari database, atau dari data.rs kalau tidak ada di sana.
    pub fn logo(&self, tech: &str) -> Option<&str> {
        self.logos.get(tech).map(String::as_str).or_else(|| data::logo(tech))
    }

    fn backup() -> Self {
        let list = |items: &[&str]| items.iter().map(|s| s.to_string()).collect();
        Self {
            projects: data::PROJECTS
                .iter()
                .map(|p| Project {
                    title: p.title.into(),
                    desc: p.desc.into(),
                    link: p.link.into(),
                    github: p.github.into(),
                    stack: list(p.stack),
                })
                .collect(),
            certificates: data::CERTIFICATES
                .iter()
                .map(|c| Certificate {
                    title: c.title.into(),
                    org: c.org.into(),
                    year: c.year.into(),
                    img: c.img.into(),
                    id: c.id.into(),
                    link: c.link.into(),
                })
                .collect(),
            journeys: data::JOURNEYS
                .iter()
                .map(|j| Journey {
                    category: j.category.into(),
                    period: j.period.into(),
                    title: j.title.into(),
                    company: j.company.into(),
                    description: j.description.into(),
                    technologies: list(j.technologies),
                })
                .collect(),
            tech_stack: data::TECH_STACK.iter().map(|&(n, i)| (n.into(), i.into())).collect(),
            skills: data::SKILLS.iter().map(|&(n, v)| (n.into(), v)).collect(),
            logos: HashMap::new(),
        }
    }

    async fn load(url: &str) -> Result<Self, Error> {
        let (db, connection) = tokio_postgres::connect(url, NoTls).await?;
        // Koneksi berjalan sendiri dan tertutup begitu `db` selesai dipakai.
        tokio::spawn(connection);

        let projects = db
            .query(
                "SELECT title, description, COALESCE(link, ''), COALESCE(github, ''), stack
                 FROM projects ORDER BY sort_order, id",
                &[],
            )
            .await?;
        let certificates = db
            .query(
                "SELECT title, org, year::text, img, certificate_id, link
                 FROM certificates ORDER BY sort_order, id",
                &[],
            )
            .await?;
        let journeys = db
            .query(
                "SELECT category, period, title, company, description, technologies
                 FROM journeys ORDER BY sort_order, id",
                &[],
            )
            .await?;
        let tech_stack =
            db.query("SELECT name, icon FROM tech_stack ORDER BY sort_order, name", &[]).await?;
        let skills =
            db.query("SELECT name, score::float8 FROM skills ORDER BY sort_order, name", &[]).await?;
        let logos = db.query("SELECT name, url FROM tech_logos", &[]).await?;

        Ok(Self {
            projects: projects
                .iter()
                .map(|r| {
                    Ok(Project {
                        title: r.try_get(0)?,
                        desc: r.try_get(1)?,
                        link: r.try_get(2)?,
                        github: r.try_get(3)?,
                        stack: r.try_get(4)?,
                    })
                })
                .collect::<Result<_, tokio_postgres::Error>>()?,
            certificates: certificates
                .iter()
                .map(|r| {
                    Ok(Certificate {
                        title: r.try_get(0)?,
                        org: r.try_get(1)?,
                        year: r.try_get(2)?,
                        img: r.try_get(3)?,
                        id: r.try_get(4)?,
                        link: r.try_get(5)?,
                    })
                })
                .collect::<Result<_, tokio_postgres::Error>>()?,
            journeys: journeys
                .iter()
                .map(|r| {
                    Ok(Journey {
                        category: r.try_get(0)?,
                        period: r.try_get(1)?,
                        title: r.try_get(2)?,
                        company: r.try_get(3)?,
                        description: r.try_get(4)?,
                        technologies: r.try_get(5)?,
                    })
                })
                .collect::<Result<_, tokio_postgres::Error>>()?,
            tech_stack: tech_stack
                .iter()
                .map(|r| Ok((r.try_get(0)?, r.try_get(1)?)))
                .collect::<Result<_, tokio_postgres::Error>>()?,
            skills: skills
                .iter()
                .map(|r| Ok((r.try_get(0)?, r.try_get(1)?)))
                .collect::<Result<_, tokio_postgres::Error>>()?,
            logos: logos
                .iter()
                .map(|r| Ok((r.try_get(0)?, r.try_get(1)?)))
                .collect::<Result<_, tokio_postgres::Error>>()?,
        })
    }
}

pub struct Store(RwLock<Arc<Content>>);

impl Store {
    /// Membaca database sekali, lalu terus memperbaruinya di latar belakang.
    pub async fn start() -> Arc<Self> {
        let store = Arc::new(Self(RwLock::new(Arc::new(Content::backup()))));
        let url = env::var("DATABASE_URL").unwrap_or_default().trim().to_string();
        if url.is_empty() {
            println!("DATABASE_URL kosong, memakai data.rs");
            return store;
        }
        if store.refresh(&url).await {
            println!("Database terhubung");
        }
        let background = store.clone();
        tokio::spawn(async move {
            loop {
                sleep(REFRESH).await;
                background.refresh(&url).await;
            }
        });
        store
    }

    pub fn get(&self) -> Arc<Content> {
        self.0.read().unwrap().clone()
    }

    /// Kalau gagal, isi terakhir yang berhasil dibaca tetap dipakai.
    async fn refresh(&self, url: &str) -> bool {
        let error = match timeout(LIMIT, Content::load(url)).await {
            Ok(Ok(content)) => {
                *self.0.write().unwrap() = Arc::new(content);
                return true;
            }
            Ok(Err(e)) => match e.source() {
                Some(cause) => format!("{e}: {cause}"),
                None => e.to_string(),
            },
            Err(_) => "tidak ada jawaban dalam 5 detik".into(),
        };
        eprintln!("Database error: {error}");
        false
    }
}
