#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PageId {
    Home,
    Focus,
    Toolbox,
    Activity,
    Portfolio,
}

impl PageId {
    pub const ALL: [PageId; 5] = [
        PageId::Home,
        PageId::Focus,
        PageId::Toolbox,
        PageId::Activity,
        PageId::Portfolio,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            PageId::Home => "home",
            PageId::Focus => "focus",
            PageId::Toolbox => "toolbox",
            PageId::Activity => "activity",
            PageId::Portfolio => "portfolio",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PageId::Home => "Home",
            PageId::Focus => "Focus",
            PageId::Toolbox => "Toolbox",
            PageId::Activity => "Activity",
            PageId::Portfolio => "Portfolio",
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&p| p == self).unwrap_or(0)
    }
}

pub struct Chip {
    pub label: &'static str,
    pub tone: &'static str,
}

pub struct SocialLink {
    pub id: &'static str,
    pub label: &'static str,
    pub sub: &'static str,
    pub url: &'static str,
    pub icon: &'static str,
}

pub struct FocusPillar {
    pub num: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub tone: &'static str,
}

pub struct ToolItem {
    pub label: &'static str,
    pub icon: &'static str,
}

pub struct ToolGroup {
    pub title: &'static str,
    pub items: &'static [ToolItem],
}

pub struct ContributionDay {
    pub day: u8,
    pub count: u8,
    pub today: bool,
}

pub struct SpreadPanel {
    pub src: &'static str,
    pub alt: &'static str,
    pub style: &'static str,
    pub rotate: f32,
    pub depth: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct PortfolioProject {
    pub num: &'static str,
    pub title: &'static str,
    pub short_stack: &'static str,
    pub tagline: &'static str,
    pub summary: &'static str,
    pub stack: &'static [&'static str],
    pub preview_img: &'static str,
    pub repo_url: &'static str,
    pub demo_url: Option<&'static str>,
    pub year: &'static str,
}

pub const PORTFOLIO_PROJECTS: &[PortfolioProject] = &[PortfolioProject {
    num: "01",
    title: "SUWS-slide",
    short_stack: "Rust · Leptos 0.8",
    tagline: "Chromeless slide decks, SVG charts & Web Audio engine.",
    summary: "Chromeless slide decks, analytics dashboards, 16 native SVG charts, and real-device Web Audio visualizers in Rust/WASM.",
    stack: &["Rust", "Leptos 0.8", "Tailwind v4", "WASM", "Web Audio"],
    preview_img: "/images/portfolio/suws-slide-icon.svg",
    repo_url: "https://github.com/susenayw/SUWS-slide",
    demo_url: Some("/demos/suws-slide.html"),
    year: "2026",
}];

pub const NAME: &str = "SUWS";
pub const ALL_ASA_PANEL_COUNT: usize = 50;

pub fn asa_panel_src(idx_1_based: usize) -> String {
    format!("/images/panels/panel_{idx_1_based:02}.webp")
}
pub const HANDLE: &str = "@susenayw";
pub const ROLE: &str = "Product & Systems Engineer";
pub const BIO: &str = "Everything is urgent until I ignore it for an hour.";
pub const AVATAR: &str = "/images/avatar.webp";
pub const EMAIL: &str = "anesus666@gmail.com";
pub const DISCORD_ID: &str = "691693077383086093";
pub const LASTFM_USER: &str = "joealabama";
pub const SPOTIFY_URL: &str =
    "https://open.spotify.com/user/yt1s3bdvz1by5jw5ye71qyyl8?si=5ef6e52103c54fbd";

pub const STATS_CONTRIBUTIONS: u32 = 196;
pub const STATS_REPOS: u32 = 37;
pub const STATS_FOLLOWERS: u32 = 6;

pub const CHIPS: &[Chip] = &[
    Chip {
        label: "Agentic AI",
        tone: "pink",
    },
    Chip {
        label: "RIIR",
        tone: "yellow",
    },
    Chip {
        label: "Motion Design",
        tone: "green",
    },
];

pub const SPOKEN_LANGUAGES: &[&str] = &["Indonesia", "English", "Français", "中文"];

pub const SOCIALS: &[SocialLink] = &[
    SocialLink {
        id: "github",
        label: "GitHub",
        sub: "susenayw",
        url: "https://github.com/susenayw",
        icon: "github",
    },
    SocialLink {
        id: "email",
        label: "Email",
        sub: "anesus666@gmail.com",
        url: "https://mail.google.com/mail/?view=cm&to=anesus666@gmail.com",
        icon: "email",
    },
    SocialLink {
        id: "discord",
        label: "Discord",
        sub: "profile",
        url: "https://discord.com/users/691693077383086093",
        icon: "discord",
    },
    SocialLink {
        id: "x",
        label: "X",
        sub: "@Suwsyw",
        url: "https://x.com/Suwsyw",
        icon: "x",
    },
    SocialLink {
        id: "spotify",
        label: "Spotify",
        sub: "playlists",
        url: SPOTIFY_URL,
        icon: "spotify",
    },
    SocialLink {
        id: "steam",
        label: "Steam",
        sub: "Anesus",
        url: "https://steamcommunity.com/id/Anesus/",
        icon: "steam",
    },
];

pub const FOCUS: &[FocusPillar] = &[
    FocusPillar {
        num: "01",
        title: "Product & Delivery",
        detail: "Scoping requirements, priorities & clear paths to release.",
        tone: "green",
    },
    FocusPillar {
        num: "02",
        title: "Desktop & Mobile UX",
        detail: "Typography, shortcuts & clean layouts.",
        tone: "pink",
    },
    FocusPillar {
        num: "03",
        title: "Systems & Performance",
        detail: "Memory, GPU & hardware decoding.",
        tone: "yellow",
    },
];

pub const TOOLBOX: &[ToolGroup] = &[
    ToolGroup {
        title: "Editors & AI",
        items: &[
            ToolItem {
                label: "VS Code",
                icon: "vscode",
            },
            ToolItem {
                label: "Codex",
                icon: "codex",
            },
            ToolItem {
                label: "AGY",
                icon: "agy",
            },
        ],
    },
    ToolGroup {
        title: "Languages",
        items: &[
            ToolItem {
                label: "Rust",
                icon: "rust",
            },
            ToolItem {
                label: "Python",
                icon: "python",
            },
            ToolItem {
                label: "JavaScript",
                icon: "javascript",
            },
        ],
    },
    ToolGroup {
        title: "Frameworks & Tools",
        items: &[
            ToolItem {
                label: "Leptos",
                icon: "leptos",
            },
            ToolItem {
                label: "Flutter",
                icon: "flutter",
            },
            ToolItem {
                label: "Electron",
                icon: "electron",
            },
            ToolItem {
                label: "egui / eframe",
                icon: "egui",
            },
            ToolItem {
                label: "Tauri",
                icon: "tauri",
            },
            ToolItem {
                label: "GPUI",
                icon: "gpui",
            },
            ToolItem {
                label: "Git",
                icon: "git",
            },
        ],
    },
];

pub const CONTRIBUTION_DAYS: &[Option<ContributionDay>] = &[
    Some(ContributionDay {
        day: 22,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 23,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 24,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 25,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 26,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 27,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 28,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 29,
        count: 3,
        today: false,
    }),
    Some(ContributionDay {
        day: 30,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 1,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 2,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 3,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 4,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 5,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 6,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 7,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 8,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 9,
        count: 13,
        today: false,
    }),
    Some(ContributionDay {
        day: 10,
        count: 0,
        today: false,
    }),
    Some(ContributionDay {
        day: 11,
        count: 0,
        today: true,
    }),
    None,
];

pub fn panels_for(page: PageId) -> &'static [SpreadPanel] {
    match page {
        PageId::Home => &[
            SpreadPanel {
                src: "/images/panels/panel_31.webp",
                alt: "Manga cutout 31",
                style: "top: 72px; right: 12vw; width: clamp(92px, 10vw, 146px);",
                rotate: 3.5,
                depth: 18.0,
            },
            SpreadPanel {
                src: "/images/panels/panel_06.webp",
                alt: "Manga cutout 06",
                style: "top: 196px; right: 23vw; width: clamp(92px, 10.5vw, 152px);",
                rotate: -2.8,
                depth: 12.0,
            },
            SpreadPanel {
                src: "/images/panels/panel_48.webp",
                alt: "Manga cutout 48",
                style: "bottom: 66px; right: 12.5vw; width: clamp(90px, 9.5vw, 138px);",
                rotate: 2.2,
                depth: 22.0,
            },
            SpreadPanel {
                src: "/images/panels/panel_26.webp",
                alt: "Manga cutout 26",
                style: "bottom: 84px; right: 24vw; width: clamp(82px, 8.5vw, 122px);",
                rotate: -4.0,
                depth: 14.0,
            },
        ],
        PageId::Focus => &[
            SpreadPanel {
                src: "/images/panels/panel_13.webp",
                alt: "Manga cutout 13",
                style: "top: 68px; right: 12vw; width: clamp(90px, 10vw, 148px);",
                rotate: 2.8,
                depth: 16.0,
            },
            SpreadPanel {
                src: "/images/panels/panel_35.webp",
                alt: "Manga cutout 35",
                style: "top: 112px; right: 24vw; width: clamp(74px, 7.6vw, 112px);",
                rotate: -2.1,
                depth: 12.0,
            },
            SpreadPanel {
                src: "/images/panels/panel_07.webp",
                alt: "Manga cutout 07",
                style: "bottom: 64px; right: 13vw; width: clamp(74px, 7.8vw, 112px);",
                rotate: -3.2,
                depth: 20.0,
            },
        ],
        PageId::Toolbox => &[
            SpreadPanel {
                src: "/images/panels/panel_14.webp",
                alt: "Manga cutout 14",
                style: "top: 68px; right: 3.5vw; width: clamp(86px, 9vw, 134px);",
                rotate: 3.0,
                depth: 18.0,
            },
            SpreadPanel {
                src: "/images/panels/panel_40.webp",
                alt: "Manga cutout 40",
                style: "top: 94px; right: 16vw; width: clamp(82px, 8.5vw, 126px);",
                rotate: -3.4,
                depth: 15.0,
            },
            SpreadPanel {
                src: "/images/panels/panel_19.webp",
                alt: "Manga cutout 19",
                style: "bottom: 58px; right: 3vw; width: clamp(74px, 7.6vw, 110px);",
                rotate: 2.0,
                depth: 11.0,
            },
        ],
        PageId::Activity => &[
            SpreadPanel {
                src: "/images/panels/panel_01.webp",
                alt: "Manga cutout 01",
                style: "top: 68px; right: 3vw; width: clamp(82px, 9vw, 130px);",
                rotate: -2.5,
                depth: 17.0,
            },
            SpreadPanel {
                src: "/images/panels/panel_50.webp",
                alt: "Manga cutout 50",
                style: "bottom: 56px; right: 2.8vw; width: clamp(72px, 7.5vw, 108px);",
                rotate: 3.6,
                depth: 21.0,
            },
        ],
        PageId::Portfolio => &[],
    }
}
