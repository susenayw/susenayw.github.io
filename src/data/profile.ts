export type PageId = "home" | "focus" | "toolbox" | "activity";

export interface SpreadPanel {
  src: string;
  alt: string;
  /** CSS position coordinates on desktop viewport */
  style: string;
  rotate: number;
  depth: number;
  accent?: "pink" | "green" | "orange" | "yellow";
}

export interface SocialLink {
  id: string;
  label: string;
  sub: string;
  url?: string;
  copyValue?: string;
  icon: string;
  accentColor: string;
}

export interface FocusPillar {
  num: string;
  title: string;
  detail: string;
  tone: "green" | "pink" | "yellow";
  icon: string;
}

export interface ToolGroup {
  title: string;
  items: { label: string; icon: string }[];
}

export interface ContributionDay {
  day: number;
  c: number;
  today?: boolean;
}

export const PROFILE = {
  name: "SUWS",
  handle: "@susenayw",
  location: "Indonesia",
  org: "@kapal-sonkah",
  role: "Product & Systems Engineer",
  bio: "Everything is urgent until I ignore it for an hour.",
  avatar: "./images/avatar.png",
  email: "anesus666@gmail.com",
  discordId: "691693077383086093",
  spotify: {
    lastfmUser: "joealabama",
    lastfmApiKey: "",
    fallbackLabel: "Idle · Open Spotify",
    url: "https://open.spotify.com/user/yt1s3bdvz1by5jw5ye71qyyl8?si=5ef6e52103c54fbd",
  },
  chips: [
    { label: "Agentic AI", tone: "pink" as const },
    { label: "RIIR", tone: "yellow" as const },
    { label: "Motion Design", tone: "green" as const },
  ],
  socials: [
    {
      id: "github",
      label: "GitHub",
      sub: "susenayw",
      url: "https://github.com/susenayw",
      icon: "github",
      accentColor: "#0F0F0F",
    },
    {
      id: "email",
      label: "Email",
      sub: "copy addr",
      copyValue: "anesus666@gmail.com",
      url: "https://mail.google.com/mail/?view=cm&to=anesus666@gmail.com",
      icon: "email",
      accentColor: "#EA4335",
    },
    {
      id: "discord",
      label: "Discord",
      sub: "profile",
      url: "https://discord.com/users/691693077383086093",
      icon: "discord",
      accentColor: "#5865F2",
    },
    {
      id: "x",
      label: "X",
      sub: "@Suwsyw",
      url: "https://x.com/Suwsyw",
      icon: "x",
      accentColor: "#0F0F0F",
    },
    {
      id: "spotify",
      label: "Spotify",
      sub: "playlists",
      url: "https://open.spotify.com/user/yt1s3bdvz1by5jw5ye71qyyl8?si=5ef6e52103c54fbd",
      icon: "spotify",
      accentColor: "#1DB954",
    },
    {
      id: "steam",
      label: "Steam",
      sub: "Anesus",
      url: "https://steamcommunity.com/id/Anesus/",
      icon: "steam",
      accentColor: "#1B75BC",
    },
  ] satisfies SocialLink[],
  focus: [
    {
      num: "01",
      title: "Product & Delivery",
      detail: "Scoping requirements, priorities & clear paths to release.",
      tone: "green",
      icon: "briefcase",
    },
    {
      num: "02",
      title: "Desktop & Mobile UX",
      detail: "Typography, shortcuts & clean layouts.",
      tone: "pink",
      icon: "layout",
    },
    {
      num: "03",
      title: "Systems & Performance",
      detail: "Memory, GPU & hardware decoding.",
      tone: "yellow",
      icon: "bolt",
    },
  ] satisfies FocusPillar[],
  toolbox: [
    {
      title: "Editors & AI",
      items: [
        { label: "VS Code", icon: "vscode" },
        { label: "Codex", icon: "codex" },
        { label: "AGY", icon: "agy" },
      ],
    },
    {
      title: "Languages",
      items: [
        { label: "Rust", icon: "rust" },
        { label: "Python", icon: "python" },
        { label: "JavaScript", icon: "javascript" },
      ],
    },
    {
      title: "Frameworks & Tools",
      items: [
        { label: "Flutter", icon: "flutter" },
        { label: "Electron", icon: "electron" },
        { label: "egui / eframe", icon: "egui" },
        { label: "Tauri", icon: "tauri" },
        { label: "GPUI", icon: "gpui" },
        { label: "Git", icon: "git" },
      ],
    },
  ] satisfies ToolGroup[],
  stats: {
    contributions: 196,
    repos: 37,
    followers: 6,
    days: [
      { day: 22, c: 0 }, { day: 23, c: 0 }, { day: 24, c: 0 }, { day: 25, c: 0 }, { day: 26, c: 0 }, { day: 27, c: 0 }, { day: 28, c: 0 },
      { day: 29, c: 3 }, { day: 30, c: 0 }, { day: 1, c: 0 }, { day: 2, c: 0 }, { day: 3, c: 0 }, { day: 4, c: 0 }, { day: 5, c: 0 },
      { day: 6, c: 0 }, { day: 7, c: 0 }, { day: 8, c: 0 }, { day: 9, c: 13 }, { day: 10, c: 0 }, { day: 11, c: 0, today: true }, null,
    ] as (ContributionDay | null)[],
  },
};

/** Separate, spread-out manga cutout panels per page — never a solid wallpaper */
export const PAGE_PANELS: Record<PageId, SpreadPanel[]> = {
  home: [
    {
      src: "/images/panels/panel_31.png",
      alt: "Manga cutout 31",
      style: "top: 86px; right: 3.5vw; width: clamp(92px, 10.5vw, 152px);",
      rotate: 3.5,
      depth: 18,
      accent: "pink",
    },
    {
      src: "/images/panels/panel_06.png",
      alt: "Manga cutout 06",
      style: "top: 235px; right: 15vw; width: clamp(96px, 11vw, 160px);",
      rotate: -2.8,
      depth: 12,
      accent: "yellow",
    },
    {
      src: "/images/panels/panel_48.png",
      alt: "Manga cutout 48",
      style: "bottom: 72px; right: 4vw; width: clamp(92px, 10vw, 144px);",
      rotate: 2.2,
      depth: 22,
      accent: "green",
    },
    {
      src: "/images/panels/panel_26.png",
      alt: "Manga cutout 26",
      style: "bottom: 84px; right: 20vw; width: clamp(82px, 8.5vw, 122px);",
      rotate: -4.0,
      depth: 14,
      accent: "orange",
    },
  ],
  focus: [
    {
      src: "/images/panels/panel_13.png",
      alt: "Manga cutout 13",
      style: "top: 84px; right: 3.5vw; width: clamp(92px, 10.5vw, 156px);",
      rotate: 2.8,
      depth: 16,
      accent: "green",
    },
    {
      src: "/images/panels/panel_35.png",
      alt: "Manga cutout 35",
      style: "top: 230px; right: 4vw; width: clamp(74px, 7.6vw, 112px);",
      rotate: -2.1,
      depth: 12,
      accent: "yellow",
    },
    {
      src: "/images/panels/panel_07.png",
      alt: "Manga cutout 07",
      style: "bottom: 74px; right: 4.5vw; width: clamp(74px, 7.8vw, 112px);",
      rotate: -3.2,
      depth: 20,
      accent: "pink",
    },
  ],
  toolbox: [
    {
      src: "/images/panels/panel_14.png",
      alt: "Manga cutout 14",
      style: "top: 88px; right: 4vw; width: clamp(92px, 10vw, 146px);",
      rotate: 3.0,
      depth: 18,
      accent: "orange",
    },
    {
      src: "/images/panels/panel_40.png",
      alt: "Manga cutout 40",
      style: "bottom: 76px; right: 5vw; width: clamp(86px, 9.5vw, 134px);",
      rotate: -3.4,
      depth: 15,
      accent: "pink",
    },
    {
      src: "/images/panels/panel_19.png",
      alt: "Manga cutout 19",
      style: "top: 44%; right: 17vw; width: clamp(78px, 8.2vw, 118px);",
      rotate: 2.0,
      depth: 11,
      accent: "green",
    },
  ],
  activity: [
    {
      src: "/images/panels/panel_01.png",
      alt: "Manga cutout 01",
      style: "top: 74px; right: 3vw; width: clamp(84px, 9.5vw, 138px);",
      rotate: -2.5,
      depth: 17,
      accent: "yellow",
    },
    {
      src: "/images/panels/panel_50.png",
      alt: "Manga cutout 50",
      style: "bottom: 48px; right: 2vw; width: clamp(74px, 8vw, 114px);",
      rotate: 3.6,
      depth: 21,
      accent: "pink",
    },
  ],
};
