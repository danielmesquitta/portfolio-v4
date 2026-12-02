//! Site facts that do not change with the language: links, images, counts, and
//! technology names. Translated text lives in `locales/`.

/// The public address of the site, for canonical and Open Graph links.
pub(crate) const SITE_URL: &str = "https://danielmesquitta.com";

pub(crate) const EMAIL: &str = "danielmesquitta123@gmail.com";
pub(crate) const MAILTO: &str = "mailto:danielmesquitta123@gmail.com";
pub(crate) const GITHUB_URL: &str = "https://github.com/danielmesquitta";
pub(crate) const LINKEDIN_URL: &str = "https://www.linkedin.com/in/danielmesquitta/";
pub(crate) const LINKEDIN_POSTS_URL: &str =
    "https://www.linkedin.com/in/danielmesquitta/recent-activity/all/";
/// LinkedIn's search for posts. The Writing section adds the words to look
/// for and [`LINKEDIN_MEMBER_ID`].
pub(crate) const LINKEDIN_SEARCH_URL: &str = "https://www.linkedin.com/search/results/content/";
/// LinkedIn's own id for Daniel's profile. The post search sends it so the
/// results hold only his posts. LinkedIn shows it in the address of a search
/// with the "From member" filter set.
pub(crate) const LINKEDIN_MEMBER_ID: &str = "ACoAAC8LPFIBVgunf77t7edV6htZvpGL11bjvE8";
pub(crate) const RESUME_URL: &str = "https://raw.githubusercontent.com/danielmesquitta/danielmesquitta/main/docs/Daniel%20Mesquita%20-%20Resume.pdf";

/// The image that link previews show.
pub(crate) const SHARE_IMAGE: &str = "/images/about-photo.webp";

/// The technologies in the "Stack" tile.
pub(crate) const STACK: &[&str] = &[
    "Go",
    "Python",
    "TypeScript",
    "Node.js",
    "Postgres",
    "Redis",
    "BigQuery",
    "AWS",
    "Google Cloud",
    "Kubernetes",
    "Docker",
    "Terraform",
    "Grafana",
];

/// The badges of each work card. Flow Lab has none yet: the design has no
/// confirmed list, so the card shows no badges until one is added here.
pub(crate) const REDDIT_STACK: &[&str] = &["Go", "Python", "Grafana", "Feature flags"];
pub(crate) const SWORD_STACK: &[&str] = &["Cloud Functions", "Pub/Sub", "gRPC", "REST"];
pub(crate) const MOSS_STACK: &[&str] = &["Postgres", "New Relic", "Sentry", "OpenTelemetry"];
pub(crate) const FLOWLAB_STACK: &[&str] = &[];

/// A company in the Work section: its name and the page its card opens.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Company {
    pub(crate) name: &'static str,
    pub(crate) url: &'static str,
}

pub(crate) const REDDIT: Company = Company {
    name: "Reddit",
    url: "https://www.reddit.com/",
};
pub(crate) const SWORD: Company = Company {
    name: "Sword Health",
    url: "https://sword.com/",
};
/// The company's own site (moss.earth) does not answer, so the card opens its
/// LinkedIn page.
pub(crate) const MOSS: Company = Company {
    name: "Moss Earth",
    url: "https://www.linkedin.com/company/moss-earth/home/",
};
pub(crate) const FLOWLAB: Company = Company {
    name: "Flow Lab",
    url: "https://www.flowlabtech.com.br/",
};

/// A badge on a course row: a technology name, or a word that needs translation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tag {
    Tech(&'static str),
    RelationalDatabases,
    Microservices,
}

/// One course in the Education section.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Course {
    pub(crate) school: &'static str,
    pub(crate) logo: &'static str,
    /// Course names stay in their original English.
    pub(crate) title: &'static str,
    pub(crate) year: u16,
    pub(crate) month: u8,
    pub(crate) certificate: &'static str,
    pub(crate) tags: &'static [Tag],
}

pub(crate) const COURSES: &[Course] = &[
    Course {
        school: "Three Dots Labs",
        logo: "/images/logo-threedots.webp",
        title: "Go Event-Driven v2.0",
        year: 2026,
        month: 3,
        certificate: "https://threedots.tech/cert/fGkigwgo",
        tags: &[
            Tag::Tech("Go"),
            Tag::Tech("Apache Kafka"),
            Tag::Tech("Amazon SNS"),
            Tag::Tech("Amazon SQS"),
            Tag::Tech("Redis"),
            Tag::Tech("PostgreSQL"),
        ],
    },
    Course {
        school: "Rocketseat",
        logo: "/images/logo-rocketseat.webp",
        title: "DevOps",
        year: 2025,
        month: 12,
        certificate: "https://app.rocketseat.com.br/certificates/e1d1624e-f520-499f-b5d4-94ba7e04ba79",
        tags: &[
            Tag::Tech("Kubernetes"),
            Tag::Tech("AWS"),
            Tag::Tech("Docker"),
            Tag::Tech("CI/CD"),
            Tag::Tech("DevOps"),
        ],
    },
    Course {
        school: "Rocketseat",
        logo: "/images/logo-rocketseat.webp",
        title: "Go",
        year: 2025,
        month: 11,
        certificate: "https://app.rocketseat.com.br/certificates/ab4faac7-7ead-4be7-b05b-32ff21b8b074",
        tags: &[Tag::Tech("Go"), Tag::Tech("AWS"), Tag::Tech("Docker")],
    },
    Course {
        school: "Udemy",
        logo: "/images/logo-udemy.webp",
        title: "SQL and PostgreSQL: The Complete Developer's Guide",
        year: 2025,
        month: 1,
        certificate: "https://ude.my/UC-17b0c359-f79e-4ed9-99c6-a8abeccca2f1",
        tags: &[
            Tag::Tech("SQL"),
            Tag::Tech("PostgreSQL"),
            Tag::RelationalDatabases,
        ],
    },
    Course {
        school: "Udemy",
        logo: "/images/logo-udemy.webp",
        title: "Microservices with Node JS and React",
        year: 2024,
        month: 12,
        certificate: "https://ude.my/UC-6bdf2b01-8dcb-46fb-b4f7-db57947caa4f",
        tags: &[Tag::Microservices, Tag::Tech("Node.js"), Tag::Tech("React")],
    },
];

/// One LinkedIn post in the Writing section. Titles stay in English, the
/// language the posts are written in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Post {
    pub(crate) title: &'static str,
    pub(crate) url: &'static str,
    pub(crate) cover: &'static str,
    pub(crate) likes: u32,
    pub(crate) comments: u32,
    pub(crate) year: u16,
    pub(crate) month: u8,
}

/// The posts, most liked first.
pub(crate) const POSTS: &[Post] = &[
    Post {
        title: "How I structure my Golang projects",
        url: "https://www.linkedin.com/posts/danielmesquitta_how-i-structure-my-golang-projects-activity-7322590524886925314-tdnD",
        cover: "/images/post-project-structure.webp",
        likes: 1_420,
        comments: 83,
        year: 2025,
        month: 4,
    },
    Post {
        title: "Dependency Injection with Google Wire",
        url: "https://www.linkedin.com/posts/danielmesquitta_dependency-injection-with-google-wire-activity-7266782741013168129--frG",
        cover: "/images/post-google-wire.webp",
        likes: 366,
        comments: 29,
        year: 2024,
        month: 11,
    },
    Post {
        title: "Top 7 Go features",
        url: "https://www.linkedin.com/posts/danielmesquitta_top-7-go-features-activity-7517917866864709632-MvCp",
        cover: "/images/post-go-features.webp",
        likes: 343,
        comments: 12,
        year: 2026,
        month: 10,
    },
    Post {
        title: "Microservices and Events Made Easy for Go Developers",
        url: "https://www.linkedin.com/posts/danielmesquitta_microservices-and-events-made-easy-for-go-activity-7330200634379472897-P5dS",
        cover: "/images/post-events.webp",
        likes: 320,
        comments: 13,
        year: 2025,
        month: 5,
    },
    Post {
        title: "DB Migrations Without Breaking Prod",
        url: "https://www.linkedin.com/posts/danielmesquitta_db-migrations-without-breaking-prod-activity-7522991480316264448-kN4k",
        cover: "/images/post-db-migrations.webp",
        likes: 303,
        comments: 16,
        year: 2026,
        month: 11,
    },
    Post {
        title: "Circuit Breakers for Go devs",
        url: "https://www.linkedin.com/posts/danielmesquitta_circuit-breakers-for-go-devs-activity-7510307389657645057-y491",
        cover: "/images/post-circuit-breakers.webp",
        likes: 189,
        comments: 8,
        year: 2026,
        month: 9,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Every external link must be a full `https://` or `mailto:` address.
    #[test]
    fn links_are_absolute() {
        let mut links = vec![
            SITE_URL,
            MAILTO,
            GITHUB_URL,
            LINKEDIN_URL,
            LINKEDIN_POSTS_URL,
            LINKEDIN_SEARCH_URL,
            RESUME_URL,
        ];
        links.extend([REDDIT, SWORD, MOSS, FLOWLAB].map(|c| c.url));
        links.extend(COURSES.iter().map(|c| c.certificate));
        links.extend(POSTS.iter().map(|p| p.url));
        for link in links {
            assert!(
                link.starts_with("https://") || link.starts_with("mailto:"),
                "not an absolute link: {link}"
            );
        }
    }

    /// Every image path must point at a file in public/.
    #[test]
    fn images_exist() {
        let mut paths = vec![SHARE_IMAGE];
        paths.extend(COURSES.iter().map(|c| c.logo));
        paths.extend(POSTS.iter().map(|p| p.cover));
        for path in paths {
            let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("public")
                .join(path.trim_start_matches('/'));
            assert!(file.is_file(), "missing image: {}", file.display());
        }
    }

    #[test]
    fn months_are_valid() {
        for (month, what) in COURSES
            .iter()
            .map(|c| (c.month, c.title))
            .chain(POSTS.iter().map(|p| (p.month, p.title)))
        {
            assert!((1..=12).contains(&month), "bad month for {what}");
        }
    }
}
