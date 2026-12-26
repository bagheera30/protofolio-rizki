//! Menu dan warna kategori. Isi portofolio lainnya ada di PostgreSQL (lihat content.rs).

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
