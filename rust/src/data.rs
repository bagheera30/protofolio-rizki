//! Cadangan isi portofolio, dipakai kalau database belum bisa dibaca (lihat content.rs).
//! Menu dan warna kategori selalu diambil dari sini.

pub struct Menu {
    pub name: &'static str,
    pub href: &'static str,
}

pub const MENUS: &[Menu] = &[
    Menu {
        name: "Home",
        href: "/",
    },
    Menu {
        name: "Projects",
        href: "/projek",
    },
    Menu {
        name: "Certificates",
        href: "/certificates",
    },
    Menu {
        name: "Journey",
        href: "/journey",
    },
    Menu {
        name: "Contact",
        href: "/contact",
    },
];

pub struct Project {
    pub title: &'static str,
    pub desc: &'static str,
    pub link: &'static str,
    pub stack: &'static [&'static str],
    pub github: &'static str,
}

pub const PROJECTS: &[Project] = &[
    Project {
        title: "Audit Trail Management System (ATMS)",
        desc: "Sistem berbasis web dengan REST API menggunakan Node.js & Express untuk mencatat log aktivitas pengguna dan integrasi dengan service lain seperti camunda dan minio.",
        link: "https://atms-project.vercel.app/login",
        stack: &["Node.js", "Express", "REST API"],
        github: "https://github.com/username/atms",
    },
    Project {
        title: "Wspend",
        desc: "Aplikasi web toko online dengan fitur katalog, keranjang belanja, dan sistem pembayaran.",
        link: "https://web-ecommers.vercel.app/",
        stack: &["Astro.js", "Tailwind", "Vercel"],
        github: "https://github.com/username/wspend",
    },
    Project {
        title: "Backend Pegawai Management",
        desc: "Membangun backend untuk management projek antara pegawai dengan manager.",
        link: "",
        stack: &["Express", "Neo4j", "Swagger"],
        github: "https://github.com/username/backend-pegawai",
    },
    Project {
        title: "Branch Delivery Service",
        desc: "Membangun backend yang digunakan teller untuk melayani nasabah.",
        link: "",
        stack: &["Java", "PostgreSQL"],
        github: "https://github.com/username/backend-pegawai",
    },
    Project {
        title: "Fraud Communication Platform",
        desc: "Membangun sebuah platform untuk verifikasi ke nasabah.",
        link: "",
        stack: &["Java", "Oracle SQL"],
        github: "",
    },
];

pub struct Certificate {
    pub title: &'static str,
    pub org: &'static str,
    pub year: &'static str,
    pub img: &'static str,
    pub id: &'static str,
    pub link: &'static str,
}

pub const CERTIFICATES: &[Certificate] = &[
    Certificate {
        title: "Computer Vision.",
        org: "kaggle",
        year: "2025",
        img: "/certif/Computer.webp",
        id: "Computer Vision-2025",
        link: "https://www.kaggle.com/learn/certification/muhammadrizkialfian/computer-vision",
    },
    Certificate {
        title: "Intermediate Machine Learning.",
        org: "kaggle",
        year: "2025",
        img: "/certif/Intermediate-Machine-Learning.webp",
        id: "Intermediate Machine Learning-2023",
        link: "https://www.kaggle.com/learn/certification/muhammadrizkialfian/intermediate-machine-learning",
    },
    Certificate {
        title: "Intro to Deep Learning.",
        org: "kaggle",
        year: "2025",
        img: "/certif/Introto-Deep.webp",
        id: "Intro to Deep Learning-2025",
        link: "https://www.kaggle.com/learn/certification/muhammadrizkialfian/intro-to-deep-learning",
    },
    Certificate {
        title: "Basic javascript",
        org: "hacker Rank",
        year: "2023",
        img: "/certif/javascript.webp",
        id: "FBOBA98E555C",
        link: "https://www.hackerrank.com/certificates/fb08a98e555c",
    },
    Certificate {
        title: "Linux command line: From zero to Hero",
        org: "udemy",
        year: "2025",
        img: "/certif/linux.webp",
        id: "UC-bac82a54-3421-44b3-b197-60be603cd0a6",
        link: "https://www.ude.my/UC-bac82a54-3421-44b3-b197-60be603cd0a6",
    },
];

pub struct Journey {
    pub category: &'static str,
    pub period: &'static str,
    pub title: &'static str,
    pub company: &'static str,
    pub description: &'static str,
    pub technologies: &'static [&'static str],
}

pub const JOURNEYS: &[Journey] = &[
    Journey {
        category: "Education",
        period: "2021",
        title: "Started Software Engineering",
        company: "Telkom University",
        description: "Started my journey in Software Engineering, learning programming fundamentals, databases, networking, and software development principles.",
        technologies: &["Programming", "Database", "Software Development"],
    },
    Journey {
        category: "Organization",
        period: "2023",
        title: "Building Leadership Skills",
        company: "HIMA RPL & PERMISI TEL-U",
        description: "Led external relations and human resource initiatives while managing events, partnerships, and student communities.",
        technologies: &["Leadership", "Public Speaking", "Project Management"],
    },
    Journey {
        category: "Internship",
        period: "2024",
        title: "Digital Transformation Project",
        company: "PT Sugity Creatives",
        description: "Worked closely with engineers to transform manual business processes into digital systems through requirement analysis and system design.",
        technologies: &["BPMN", "UML", "ERD", "System Analysis"],
    },
    Journey {
        category: "Internship",
        period: "2025",
        title: "Backend Engineering Experience",
        company: "PT Gunung Amal Solution International",
        description: "Designed scalable REST APIs, implemented authentication systems, and optimized Neo4j graph databases for business applications.",
        technologies: &["Node.js", "Express", "Neo4j", "JWT", "OAuth"],
    },
    Journey {
        category: "Internship",
        period: "2026",
        title: "Backend Developer",
        company: "Bank Muamalat Indonesia",
        description: "Developing secure banking services, transaction processing systems, and scalable backend architectures for teller applications.",
        technologies: &["Java", "PostgreSQL", "REST API"],
    },
    Journey {
        category: "ODP",
        period: "2026",
        title: "Backend Developer",
        company: "Bank Mandiri",
        description: "Developing secure banking services, transaction processing systems, and scalable backend architectures for teller applications.",
        technologies: &["Java", "Oracle SQL", "REST API"],
    },
];

/// (nama, kelas ikon Devicon)
pub const TECH_STACK: &[(&str, &str)] = &[
    ("Node.js", "devicon-nodejs-plain"),
    ("Express.js", "devicon-express-original"),
    ("Vue.js", "devicon-vuejs-plain"),
    ("TypeScript", "devicon-typescript-plain"),
    ("TailwindCSS", "devicon-tailwindcss-plain"),
    ("MySQL", "devicon-mysql-plain"),
    ("Docker", "devicon-docker-plain"),
    ("Git", "devicon-git-plain"),
    ("Ubuntu", "devicon-ubuntu-plain"),
    ("Java", "devicon-java-plain"),
];

/// (nama, nilai 0-100)
pub const SKILLS: &[(&str, f64)] = &[
    ("Frontend", 85.0),
    ("Backend", 90.0),
    ("Database", 75.0),
    ("DevOps", 45.0),
];

/// (warna, ikon) untuk kategori journey
pub fn category_style(category: &str) -> (&'static str, &'static str) {
    match category {
        "Education" => ("bg-blue-500/10 text-blue-400 border-blue-500/20", "🎓"),
        "Organization" => ("bg-purple-500/10 text-purple-400 border-purple-500/20", "🤝"),
        "Internship" => ("bg-amber-500/10 text-amber-400 border-amber-500/20", "💼"),
        "Project" => ("bg-cyan-500/10 text-cyan-400 border-cyan-500/20", "🚀"),
        "Career" | "ODP" => ("bg-emerald-500/10 text-emerald-400 border-emerald-500/20", "🏆"),
        _ => ("", ""),
    }
}

pub fn logo(tech: &str) -> Option<&'static str> {
    Some(match tech {
        "Node.js" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/nodejs/nodejs-original.svg",
        "Programming" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/vscode/vscode-original.svg",
        "Software Development" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/jira/jira-original.svg",
        "System Analysis" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/jira/jira-original.svg",
        "Express" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/express/express-original.svg",
        "Java" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/java/java-original.svg",
        "PostgreSQL" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/postgresql/postgresql-original.svg",
        "Oracle SQL" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/oracle/oracle-original.svg",
        "Neo4j" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/neo4j/neo4j-original.svg",
        "Swagger" => "https://static1.smartbear.co/swagger/media/assets/images/swagger_logo.svg",
        "REST API" => "https://uxwing.com/wp-content/themes/uxwing/download/web-app-development/rest-api-icon.png",
        "Vue.js" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/vuejs/vuejs-original.svg",
        "TypeScript" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/typescript/typescript-original.svg",
        "JavaScript" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/javascript/javascript-original.svg",
        "Tailwind" => "https://upload.wikimedia.org/wikipedia/commons/d/d5/Tailwind_CSS_Logo.svg",
        "Astro.js" => "https://astro.build/assets/press/astro-icon-light.svg",
        "Vercel" => "https://assets.vercel.com/image/upload/front/favicon/vercel/180x180.png",
        "JWT" => "https://jwt.io/img/pic_logo.svg",
        "OAuth" => "https://upload.wikimedia.org/wikipedia/commons/d/d2/Oauth_logo.svg",
        "OAuth2" => "https://upload.wikimedia.org/wikipedia/commons/d/d2/Oauth_logo.svg",
        "Database" => "https://cdn.jsdelivr.net/gh/devicons/devicon/icons/mysql/mysql-original.svg",
        "Database Design" => "https://cdn-icons-png.flaticon.com/512/4248/4248443.png",
        "System Design" => "https://cdn-icons-png.flaticon.com/512/2166/2166823.png",
        "Backend Architecture" => "https://cdn-icons-png.flaticon.com/512/2721/2721297.png",
        "Layered Architecture" => "https://cdn-icons-png.flaticon.com/512/2103/2103633.png",
        "BPMN" => "https://cdn-icons-png.flaticon.com/512/2772/2772165.png",
        "UML" => "https://cdn-icons-png.flaticon.com/512/6295/6295417.png",
        "ERD" => "https://cdn-icons-png.flaticon.com/512/2772/2772128.png",
        "Requirement Analysis" => "https://cdn-icons-png.flaticon.com/512/4248/4248443.png",
        "Leadership" => "https://cdn-icons-png.flaticon.com/512/3135/3135715.png",
        "Communication" => "https://cdn-icons-png.flaticon.com/512/3050/3050525.png",
        "Partnership" => "https://cdn-icons-png.flaticon.com/512/1534/1534959.png",
        "Recruitment" => "https://cdn-icons-png.flaticon.com/512/4140/4140048.png",
        "Human Resource" => "https://cdn-icons-png.flaticon.com/512/1995/1995574.png",
        "Project Management" => "https://cdn-icons-png.flaticon.com/512/906/906334.png",
        "Public Speaking" => "https://cdn-icons-png.flaticon.com/512/1995/1995579.png",
        "Event Management" => "https://cdn-icons-png.flaticon.com/512/3652/3652191.png",
        _ => return None,
    })
}