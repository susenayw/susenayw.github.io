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
    demo_url: Some("/demos/suws-slide.html?v=2"),
    year: "2026",
}];

#[derive(Clone, Copy, PartialEq)]
pub struct ThemePaletteSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub vibe: &'static str,
    pub dark_bg: &'static str,
    pub dark_surface: &'static str,
    pub dark_accent: &'static str,
    pub dark_accent_rgb: (f32, f32, f32),
    pub light_bg: &'static str,
    pub light_surface: &'static str,
    pub light_accent: &'static str,
    pub light_accent_rgb: (f32, f32, f32),
}

pub const THEME_PALETTES: &[ThemePaletteSpec] = &[
    ThemePaletteSpec {
        id: "obsidian-crimson",
        label: "Obsidian Crimson",
        vibe: "Technical editorial",
        dark_bg: "#0c0c0e",
        dark_surface: "#141418",
        dark_accent: "#f43f5e",
        dark_accent_rgb: (244.0, 63.0, 94.0),
        light_bg: "#f6f6f8",
        light_surface: "#ececf0",
        light_accent: "#be123c",
        light_accent_rgb: (190.0, 18.0, 60.0),
    },
    ThemePaletteSpec {
        id: "slate-cobalt",
        label: "Slate Cobalt",
        vibe: "Swiss systems",
        dark_bg: "#0b0e14",
        dark_surface: "#121722",
        dark_accent: "#60a5fa",
        dark_accent_rgb: (96.0, 165.0, 250.0),
        light_bg: "#f5f7fa",
        light_surface: "#eaeff5",
        light_accent: "#1d4ed8",
        light_accent_rgb: (29.0, 78.0, 216.0),
    },
    ThemePaletteSpec {
        id: "pine-amber",
        label: "Pine Amber",
        vibe: "Architectural botanical",
        dark_bg: "#0a110e",
        dark_surface: "#111b17",
        dark_accent: "#34d399",
        dark_accent_rgb: (52.0, 211.0, 153.0),
        light_bg: "#f4f4ee",
        light_surface: "#e9eae0",
        light_accent: "#065f46",
        light_accent_rgb: (6.0, 95.0, 70.0),
    },
    ThemePaletteSpec {
        id: "graphite-mono",
        label: "Graphite Mono",
        vibe: "Archival print",
        dark_bg: "#0a0a0b",
        dark_surface: "#131315",
        dark_accent: "#f4f4f5",
        dark_accent_rgb: (244.0, 244.0, 245.0),
        light_bg: "#f7f6f2",
        light_surface: "#ecebe5",
        light_accent: "#121214",
        light_accent_rgb: (18.0, 18.0, 20.0),
    },
    ThemePaletteSpec {
        id: "sandstone-oxide",
        label: "Sandstone Oxide",
        vibe: "Warm terracotta",
        dark_bg: "#12100e",
        dark_surface: "#1b1815",
        dark_accent: "#fb923c",
        dark_accent_rgb: (251.0, 146.0, 60.0),
        light_bg: "#f5efe4",
        light_surface: "#eae2d3",
        light_accent: "#9a3412",
        light_accent_rgb: (154.0, 52.0, 18.0),
    },
];

pub fn palette_by_id(id: &str) -> &'static ThemePaletteSpec {
    THEME_PALETTES
        .iter()
        .find(|p| p.id == id)
        .unwrap_or(&THEME_PALETTES[0])
}

pub fn parse_hex_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let h = hex.trim().strip_prefix('#').unwrap_or(hex.trim());
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    Some((r, g, b))
}

pub fn contrast_fg_for_hex(hex: &str) -> &'static str {
    let Some((r, g, b)) = parse_hex_rgb(hex) else {
        return "#ffffff";
    };
    let lin = |v: u8| {
        let s = f32::from(v) / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let lum = 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
    if lum > 0.34 { "#0c0c0e" } else { "#f4f4f6" }
}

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
