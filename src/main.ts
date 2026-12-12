import "./styles/main.css";
import { PAGE_PANELS, PROFILE, type PageId } from "./data/profile";

type WasmModule = {
  default: () => Promise<unknown>;
  DotField: new (width: number, height: number, gap: number) => {
    resize(width: number, height: number): void;
    set_pointer(x: number, y: number, active: boolean): void;
    pulse(x: number, y: number, nowMs: number): void;
    compute_frame(nowMs: number, reducedMotion: boolean): Float32Array;
  };
  fuzzy_match: (text: string, query: string) => Int32Array;
};

const ICONS: Record<string, string> = {
  github: `<svg viewBox="0 0 24 24" fill="#0F0F0F"><path d="M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.57.1.78-.25.78-.55 0-.27-.01-1.16-.02-2.1-3.2.7-3.88-1.36-3.88-1.36-.52-1.33-1.28-1.69-1.28-1.69-1.04-.71.08-.7.08-.7 1.15.08 1.76 1.18 1.76 1.18 1.02 1.76 2.68 1.25 3.34.96.1-.74.4-1.25.73-1.54-2.55-.29-5.24-1.28-5.24-5.68 0-1.25.45-2.28 1.18-3.08-.12-.29-.51-1.46.11-3.04 0 0 .97-.31 3.16 1.18a10.9 10.9 0 0 1 5.76 0c2.2-1.49 3.16-1.18 3.16-1.18.63 1.58.23 2.75.11 3.04.74.8 1.18 1.83 1.18 3.08 0 4.41-2.69 5.38-5.26 5.67.41.36.78 1.06.78 2.13 0 1.54-.01 2.78-.01 3.16 0 .31.21.66.79.55A11.51 11.51 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5Z"/></svg>`,
  email: `<svg viewBox="0 0 24 24" fill="#EA4335"><path d="M24 5.457v13.909c0 .904-.732 1.636-1.636 1.636h-3.819V11.73L12 16.64l-6.545-4.91v9.273H1.636A1.636 1.636 0 0 1 0 19.366V5.457c0-2.023 2.309-3.178 3.927-1.964L5.455 4.64 12 9.548l6.545-4.91 1.528-1.145C21.69 2.28 24 3.434 24 5.457z"/></svg>`,
  discord: `<svg viewBox="0 0 24 24" fill="#5865F2"><path d="M20.32 4.37a19.8 19.8 0 0 0-4.89-1.52.07.07 0 0 0-.08.04c-.21.38-.44.87-.61 1.25a18.27 18.27 0 0 0-5.49 0c-.17-.39-.41-.87-.62-1.25a.08.08 0 0 0-.08-.04A19.74 19.74 0 0 0 3.68 4.37a.07.07 0 0 0-.03.03C.53 9.05-.32 13.58.1 18.06a.08.08 0 0 0 .03.05 19.9 19.9 0 0 0 5.99 3.03.08.08 0 0 0 .08-.03c.46-.63.87-1.3 1.23-2a.08.08 0 0 0-.04-.11 13.1 13.1 0 0 1-1.87-.89.08.08 0 0 1-.01-.13c.13-.09.25-.19.37-.29a.08.08 0 0 1 .08-.01c3.93 1.79 8.18 1.79 12.06 0a.08.08 0 0 1 .08.01c.12.1.25.2.37.29a.08.08 0 0 1-.01.13c-.6.35-1.22.65-1.87.89a.08.08 0 0 0-.04.11c.36.7.77 1.37 1.22 2a.08.08 0 0 0 .08.03 19.83 19.83 0 0 0 6-3.03.08.08 0 0 0 .03-.05c.5-5.18-.84-9.68-3.55-13.66a.06.06 0 0 0-.03-.03ZM8.02 15.33c-1.18 0-2.16-1.08-2.16-2.42 0-1.33.96-2.42 2.16-2.42 1.21 0 2.18 1.1 2.16 2.42 0 1.34-.96 2.42-2.16 2.42Zm7.97 0c-1.18 0-2.16-1.08-2.16-2.42 0-1.33.96-2.42 2.16-2.42 1.21 0 2.18 1.1 2.16 2.42 0 1.34-.95 2.42-2.16 2.42Z"/></svg>`,
  x: `<svg viewBox="0 0 24 24" fill="#0F0F0F"><path d="M18.244 2.25h3.308l-7.227 8.26 8.502 11.24H16.17l-5.214-6.817L4.99 21.75H1.68l7.73-8.835L1.254 2.25H8.08l4.713 6.231zm-1.161 17.52h1.833L7.084 4.126H5.117z"/></svg>`,
  spotify: `<svg viewBox="0 0 24 24" fill="#1DB954"><path d="M12 1.5A10.5 10.5 0 1 0 22.5 12 10.5 10.5 0 0 0 12 1.5Zm4.82 15.15a.66.66 0 0 1-.9.22c-2.48-1.52-5.6-1.86-9.27-1.02a.66.66 0 1 1-.29-1.28c4.02-.92 7.47-.52 10.24 1.17a.66.66 0 0 1 .22.91Zm1.28-2.86a.82.82 0 0 1-1.13.27c-2.84-1.74-7.17-2.25-10.52-1.23a.82.82 0 1 1-.48-1.57c3.83-1.16 8.6-.6 11.86 1.4a.82.82 0 0 1 .27 1.13Zm.11-2.98c-3.4-2.02-9.02-2.21-12.27-1.22a.99.99 0 1 1-.57-1.89c3.73-1.13 9.93-.91 13.85 1.41a.99.99 0 0 1-1.01 1.7Z"/></svg>`,
  steam: `<svg viewBox="0 0 24 24" fill="#1B75BC"><path d="M11.98 1.5a10.5 10.5 0 0 0-10.35 8.81l5.6 2.31a2.95 2.95 0 0 1 1.67-.51l2.5-3.63v-.05a3.94 3.94 0 1 1 3.94 3.94h-.09l-3.57 2.55a2.96 2.96 0 0 1-5.86.44l-4.01-1.66A10.5 10.5 0 1 0 11.98 1.5Zm-3.83 14.3-1.26-.52a2.21 2.21 0 0 0 4.07.14 2.2 2.2 0 0 0-1.19-2.89l1.31.54a1.62 1.62 0 1 1-1.24 2.99l-1.69-.26Zm9.78-7.37a2.63 2.63 0 1 0-5.25 0 2.63 2.63 0 0 0 5.25 0Zm-4.59 0a1.97 1.97 0 1 1 3.94 0 1.97 1.97 0 0 1-3.94 0Z"/></svg>`,
  vscode: `<svg viewBox="0 0 24 24" fill="#0066B8"><path d="M 17.019 23.836 a 1.494 1.494 0 0 0 1.191 -0.046 l 4.941 -2.378 a 1.5 1.5 0 0 0 0.849 -1.352 V 3.939 a 1.5 1.5 0 0 0 -0.849 -1.352 L 18.209 0.21 a 1.494 1.494 0 0 0 -1.705 0.29 l -9.459 8.63 L 2.925 6.002 a 0.999 0.999 0 0 0 -1.276 0.057 l -1.321 1.202 a 1 1 0 0 0 -0.001 1.479 L 3.899 12 0.326 15.26 a 1.001 1.001 0 0 0 0.001 1.479 l 1.321 1.202 a 0.999 0.999 0 0 0 1.276 0.057 l 4.12 -3.127 9.459 8.63 a 1.492 1.492 0 0 0 0.514 0.336 Z m 0.985 -17.284 L 10.826 12 l 7.178 5.448 V 6.552 Z"/></svg>`,
  codex: `<svg viewBox="0 0 24 24" fill="#2563EB"><path d="M8.086.457a6.105 6.105 0 013.046-.415c1.333.153 2.521.72 3.564 1.7a.117.117 0 00.107.029c1.408-.346 2.762-.224 4.061.366l.063.03.154.076c1.357.703 2.33 1.77 2.918 3.198.278.679.418 1.388.421 2.126a5.655 5.655 0 01-.18 1.631.167.167 0 00.04.155 5.982 5.982 0 011.578 2.891c.385 1.901-.01 3.615-1.183 5.14l-.182.22a6.063 6.063 0 01-2.934 1.851.162.162 0 00-.108.102c-.255.736-.511 1.364-.987 1.992-1.199 1.582-2.962 2.462-4.948 2.451-1.583-.008-2.986-.587-4.21-1.736a.145.145 0 00-.14-.032c-.518.167-1.04.191-1.604.185a5.924 5.924 0 01-2.595-.622 6.058 6.058 0 01-2.146-1.781c-.203-.269-.404-.522-.551-.821a7.74 7.74 0 01-.495-1.283 6.11 6.11 0 01-.017-3.064.166.166 0 00.008-.074.115.115 0 00-.037-.064 5.958 5.958 0 01-1.38-2.202 5.196 5.196 0 01-.333-1.589 6.915 6.915 0 01.188-2.132c.45-1.484 1.309-2.648 2.577-3.493.282-.188.55-.334.802-.438.286-.12.573-.22.861-.304a.129.129 0 00.087-.087A6.016 6.016 0 015.635 2.31C6.315 1.464 7.132.846 8.086.457zm-.804 7.85a.848.848 0 00-1.473.842l1.694 2.965-1.688 2.848a.849.849 0 001.46.864l1.94-3.272a.849.849 0 00.007-.854l-1.94-3.393zm5.446 6.24a.849.849 0 000 1.695h4.848a.849.849 0 000-1.696h-4.848z"/></svg>`,
  agy: `<svg viewBox="0 0 24 24" fill="#D93025"><path d="M21.751 22.607c1.34 1.005 3.35.335 1.508-1.508C17.73 15.74 18.904 1 12.037 1 5.17 1 6.342 15.74.815 21.1c-2.01 2.009.167 2.511 1.507 1.506 5.192-3.517 4.857-9.714 9.715-9.714 4.857 0 4.522 6.197 9.714 9.715z"/></svg>`,
  rust: `<svg viewBox="0 0 24 24" fill="none" stroke="#C2410C" stroke-width="2" stroke-linecap="round"><circle cx="12" cy="12" r="7"/><path d="M12 2v3m0 14v3M2 12h3m14 0h3M4.9 4.9l2.1 2.1m10 10 2.1 2.1M19.1 4.9 17 7M7 17l-2.1 2.1"/><circle cx="12" cy="12" r="2.2" fill="#C2410C"/></svg>`,
  python: `<svg viewBox="0 0 24 24" fill="#2B5B84"><path d="M11.9 2C7.4 2 7.7 3.9 7.7 3.9l.01 2h4.3v.6H6S3 6.2 3 10.9c0 4.7 2.6 4.5 2.6 4.5h1.6v-2.2s-.1-2.6 2.6-2.6h4.4s2.5.04 2.5-2.4V4.5S17 2 11.9 2Zm-2.4 1.5a.8.8 0 1 1 0 1.6.8.8 0 0 1 0-1.6ZM12.1 22c4.5 0 4.2-1.9 4.2-1.9l-.01-2H12v-.6h6s3 .3 3-4.4c0-4.7-2.6-4.5-2.6-4.5h-1.6v2.2s.1 2.6-2.6 2.6H9.8s-2.5-.04-2.5 2.4v3.7S7 22 12.1 22Zm2.4-1.5a.8.8 0 1 1 0-1.6.8.8 0 0 1 0 1.6Z"/></svg>`,
  javascript: `<svg viewBox="0 0 24 24" fill="#D49B00"><rect x="2.5" y="2.5" width="19" height="19"/><path d="M10.5 16.4c0 1.2-.7 1.8-1.8 1.8-.9 0-1.5-.4-1.8-1.1l1.2-.7c.2.4.4.6.8.6.4 0 .6-.2.6-.8v-4.7h1.3v4.9h-.3Zm4.9 1.8c-1.3 0-2.2-.6-2.7-1.5l1.2-.7c.3.5.7.9 1.5.9.6 0 1-.3 1-.7 0-.5-.4-.7-1.2-1l-.4-.2c-1.2-.5-2-1.1-2-2.4 0-1.2.9-2.1 2.4-2.1 1 0 1.8.4 2.3 1.3l-1.2.8c-.3-.5-.6-.7-1.1-.7-.5 0-.8.3-.8.7 0 .5.3.7 1.1 1l.4.2c1.4.6 2.1 1.2 2.1 2.5 0 1.5-1.1 2.1-2.6 2.1Z" fill="#FFFFFF"/></svg>`,
  flutter: `<svg viewBox="0 0 24 24" fill="#0267C1"><path d="M14.3 2 4 12.3l3.2 3.2L20.7 2h-6.4Zm0 9.6-5.5 5.5 3.2 3.2 3.2-3.2 5.5-5.5h-6.4Zm-2.3 8.7 2.3 2.3h6.4l-5.5-5.5-3.2 3.2Z"/></svg>`,
  electron: `<svg viewBox="0 0 24 24" fill="none" stroke="#0E7490" stroke-width="1.8"><ellipse cx="12" cy="12" rx="9" ry="3.8"/><ellipse cx="12" cy="12" rx="9" ry="3.8" transform="rotate(60 12 12)"/><ellipse cx="12" cy="12" rx="9" ry="3.8" transform="rotate(120 12 12)"/><circle cx="12" cy="12" r="1.7" fill="#0E7490"/></svg>`,
  egui: `<svg viewBox="0 0 24 24" fill="none" stroke="#C2410C" stroke-width="2.2"><rect x="3" y="3" width="7" height="7"/><rect x="14" y="3" width="7" height="7"/><rect x="14" y="14" width="7" height="7"/><rect x="3" y="14" width="7" height="7"/></svg>`,
  tauri: `<svg viewBox="0 0 24 24" fill="none" stroke="#0D94A8" stroke-width="2.2" stroke-linecap="round"><circle cx="15" cy="9" r="3"/><circle cx="9" cy="15" r="3"/><path d="M10.5 5.2a7 7 0 0 1 8.3 8.3M13.5 18.8a7 7 0 0 1-8.3-8.3"/></svg>`,
  gpui: `<svg viewBox="0 0 24 24" fill="none" stroke="#1D4ED8" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>`,
  git: `<svg viewBox="0 0 24 24" fill="none" stroke="#D1381B" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><circle cx="18" cy="18" r="3"/><circle cx="6" cy="6" r="3"/><path d="M6 21V9a9 9 0 0 0 9 9"/></svg>`,
};

const app = document.getElementById("app")!;

app.innerHTML = `
  <canvas class="dot-canvas" id="dotCanvas" aria-hidden="true"></canvas>
  <div class="panels-layer" id="panelsLayer" aria-hidden="true"></div>

  <div class="site">
    <header class="corner-bar">
      <button class="brand-mark" type="button" data-route="home">
        <span class="brand-dot" aria-hidden="true"></span>
        <span>${PROFILE.name}</span>
      </button>

      <button class="cmd-trigger" type="button" id="openCmdBtn" aria-label="Open command palette">
        / Ctrl K
      </button>
    </header>

    <nav class="spine-nav" aria-label="Sections">
      <button class="nav-tab" type="button" data-route="home" aria-current="page"><span class="nav-tick" aria-hidden="true"></span>Home</button>
      <button class="nav-tab" type="button" data-route="focus"><span class="nav-tick" aria-hidden="true"></span>Focus</button>
      <button class="nav-tab" type="button" data-route="toolbox"><span class="nav-tick" aria-hidden="true"></span>Toolbox</button>
      <button class="nav-tab" type="button" data-route="activity"><span class="nav-tick" aria-hidden="true"></span>Activity</button>
      <span class="nav-divider" aria-hidden="true"></span>
      <button class="nav-tab is-special" type="button" data-route="portofolio"><span class="nav-tick" aria-hidden="true"></span>Portofolio<span class="nav-special-dot" aria-hidden="true"></span></button>
    </nav>

    <main class="stage">
      <!-- HOME -->
      <section class="page is-active" data-page="home" aria-label="Home">
        <div class="home-stack">
          <div class="hero-lockup">
            <button class="avatar-wrap" type="button" id="avatarBtn" aria-label="View profile picture fullscreen" title="Click to view fullscreen">
              <img src="${PROFILE.avatar}" alt="${PROFILE.name} profile picture" />
            </button>

            <div class="hero-copy">
              <div class="hero-head-row">
                <h1 class="hero-name">${PROFILE.name}</h1>
                <span class="hero-handle">${PROFILE.handle}</span>
              </div>
              <p class="hero-role">${PROFILE.role}</p>
              <p class="hero-bio">${PROFILE.bio}</p>
            </div>
          </div>

          <div class="interest-strip" aria-label="Interests">
            ${PROFILE.chips
              .map(
                (c, i) =>
                  `${i > 0 ? `<span class="interest-sep" aria-hidden="true">/</span>` : ""}<span class="interest-item" data-tone="${c.tone}"><span class="interest-dot" aria-hidden="true"></span>${c.label}</span>`
              )
              .join("")}
          </div>
        </div>
      </section>

      <!-- FOCUS -->
      <section class="page" data-page="focus" aria-label="What I focus on">
        <div class="subpage-stack">
          <div>
            <h1 class="subpage-title">What I focus on</h1>
            <p class="subpage-lead">Three areas I keep returning to across product scoping, UX craft, and systems performance.</p>
          </div>
          <div class="focus-list">
            ${PROFILE.focus
              .map(
                (f) => `
              <article class="focus-row" data-tone="${f.tone}">
                <span class="focus-num">${f.num}</span>
                <h2 class="focus-title">${f.title}</h2>
                <p class="focus-detail">${f.detail}</p>
              </article>`
              )
              .join("")}
          </div>
        </div>
      </section>

      <!-- TOOLBOX -->
      <section class="page" data-page="toolbox" aria-label="My toolbox">
        <div class="subpage-stack">
          <div>
            <h1 class="subpage-title">My toolbox</h1>
            <p class="subpage-lead">Editors, languages, and frameworks I reach for every day.</p>
          </div>
          <div class="toolbox-rows">
            ${PROFILE.toolbox
              .map(
                (g) => `
              <section class="tool-section">
                <h2 class="tool-section-label">${g.title}</h2>
                <div class="tool-chips">
                  ${g.items
                    .map(
                      (item) => `<span class="tool-chip">${ICONS[item.icon] || ""}<span>${item.label}</span></span>`
                    )
                    .join("")}
                </div>
              </section>`
              )
              .join("")}
          </div>
        </div>
      </section>

      <!-- ACTIVITY (SEPARATE SPOTIFY, DISCORD, GITHUB HIERARCHY) -->
      <section class="page" data-page="activity" aria-label="Activity">
        <div class="subpage-stack">
          <div>
            <h1 class="subpage-title">Activity</h1>
            <p class="subpage-lead">What I'm listening to, up to, and shipping lately.</p>
          </div>

          <div class="activity-sections">
            <div class="presence-split">
              <!-- Spotify Section -->
              <section class="activity-block" aria-label="Spotify activity">
                <div class="activity-block-head">
                  <h2 class="activity-block-title">
                    ${ICONS.spotify}
                    <span>Spotify</span>
                  </h2>
                </div>

                <a class="spotify-row" id="spinningStrip" href="https://www.last.fm/user/${PROFILE.spotify.lastfmUser}" target="_blank" rel="noreferrer">
                  <img class="spotify-art is-empty" id="spotifyArt" src="" alt="" />
                  <div class="spotify-meta">
                    <span class="spotify-track" id="spotifyTrack">Loading…</span>
                    <span class="spotify-artist" id="spotifyArtist">@${PROFILE.spotify.lastfmUser}</span>
                  </div>
                  <span class="spotify-badge">
                    <span class="spinning-bars" aria-hidden="true"><i></i><i></i><i></i></span>
                    <span id="spotifyState">Idle</span>
                  </span>
                </a>
              </section>

              <!-- Discord Section -->
              <section class="activity-block" aria-label="Discord activity">
                <div class="activity-block-head">
                  <h2 class="activity-block-title">
                    ${ICONS.discord}
                    <span>Discord</span>
                  </h2>
                </div>

                <a class="spotify-row" id="discordRow" href="https://discord.com/users/${PROFILE.discordId}" target="_blank" rel="noreferrer">
                  <img class="spotify-art is-empty" id="discordAvatar" src="" alt="" />
                  <div class="spotify-meta">
                    <span class="spotify-track" id="discordName">susena</span>
                    <span class="spotify-artist" id="discordActivity">Connecting…</span>
                  </div>
                  <span class="discord-status-text">
                    <span class="discord-dot" id="discordDot" data-status="offline" aria-hidden="true"></span>
                    <span id="discordStatus">offline</span>
                  </span>
                </a>
              </section>
            </div>

            <!-- GitHub Section -->
            <section class="activity-block" aria-label="GitHub activity">
              <div class="activity-block-head">
                <h2 class="activity-block-title">
                  ${ICONS.github}
                  <span>GitHub</span>
                </h2>
              </div>

              <div class="activity-grid">
                <div class="stat-list">
                  <div class="stat-row">
                    <span class="stat-label">Contributions this year</span>
                    <span class="stat-num">${PROFILE.stats.contributions}</span>
                  </div>
                  <div class="stat-row">
                    <span class="stat-label">Public repos</span>
                    <span class="stat-num">${PROFILE.stats.repos}</span>
                  </div>
                  <div class="stat-row">
                    <span class="stat-label">Followers</span>
                    <span class="stat-num">${PROFILE.stats.followers}</span>
                  </div>
                </div>

                <div class="cal-wrap">
                  <div class="cal-header">
                    <span class="cal-title">Last 21 days</span>
                    <span class="cal-readout" id="calReadout">Hover a day</span>
                  </div>
                  <div class="cal-weekdays" aria-hidden="true">
                    <span>S</span><span>M</span><span>T</span><span>W</span><span>T</span><span>F</span><span>S</span>
                  </div>
                  <div class="cal-cells" id="calCells" role="list"></div>
                </div>
              </div>
            </section>
          </div>
        </div>
      </section>
      <!-- PORTOFOLIO (SPECIAL SECTION) -->
      <section class="page" data-page="portofolio" aria-label="Portofolio">
        <div class="subpage-stack">
          <div>
            <h1 class="subpage-title">Portofolio</h1>
          </div>
          <div class="porto-placeholder" role="region" aria-label="Portofolio placeholder">
            <p class="porto-coming">
              Coming soon<span class="coming-dots" aria-hidden="true"><span>.</span><span>.</span><span>.</span></span>
            </p>
          </div>
        </div>
      </section>
    </main>

    <footer class="footbar">
      <nav class="foot-links" aria-label="Social links">
        ${PROFILE.socials
          .map((s) =>
            s.icon === "email"
              ? `<a class="foot-conn" id="emailFootLink" href="${s.url}" target="_blank" rel="noreferrer" title="Compose email in Gmail (${PROFILE.email})">
                  ${ICONS[s.icon] || ""}
                  <span>${s.label}</span>
                </a>`
              : `<a class="foot-conn" href="${s.url}" target="_blank" rel="noreferrer" title="${s.sub}">
                  ${ICONS[s.icon] || ""}
                  <span>${s.label}</span>
                </a>`
          )
          .join("")}
      </nav>
    </footer>
  </div>

  <dialog class="cmd-dialog" id="cmdDialog" closedby="any" aria-label="Command palette">
    <div class="cmd-backdrop" id="cmdBackdrop"></div>
    <div class="cmd-stage" id="cmdStage">
      <div class="cmd-panel" id="cmdPanel">
        <div class="cmd-head">
          <input class="cmd-input" id="cmdInput" type="text" placeholder="Jump to page or link..." autocomplete="off" />
          <button class="cmd-close" type="button" id="cmdCloseBtn">Esc</button>
        </div>
        <ul class="cmd-list" id="cmdList" role="listbox"></ul>
      </div>
    </div>
  </dialog>

  <dialog class="lightbox-dialog" id="lightboxDialog" closedby="any" aria-label="Full screen profile picture">
    <div class="lightbox-backdrop" id="lightboxBackdrop"></div>
    <button class="lightbox-close" type="button" id="lightboxCloseBtn" aria-label="Close full screen view">Close · Esc</button>
    <div class="lightbox-stage">
      <img class="lightbox-img" id="lightboxImg" src="${PROFILE.avatar}" alt="${PROFILE.name} profile picture full screen" />
    </div>
  </dialog>

  <div class="toast" id="toast" role="status" aria-live="polite"></div>
`;

// Profile picture fullscreen lightbox (<dialog closedby="any"> + shared-element FLIP morph)
const lightboxDialog = document.getElementById("lightboxDialog") as HTMLDialogElement;
const lightboxBackdrop = document.getElementById("lightboxBackdrop") as HTMLDivElement;
const lightboxImg = document.getElementById("lightboxImg") as HTMLImageElement;
const avatarBtn = document.getElementById("avatarBtn") as HTMLButtonElement;
const avatarImg = avatarBtn.querySelector("img") as HTMLImageElement;
let lightboxAnim: Animation | null = null;
let lightboxClosing = false;

function getAvatarFlipTransform(): string {
  const fromRect = avatarImg.getBoundingClientRect();
  const toRect = lightboxImg.getBoundingClientRect();
  if (!toRect.width || !fromRect.width) return "translate3d(0, 0, 0) scale(0.92)";
  const dx = fromRect.left + fromRect.width / 2 - (toRect.left + toRect.width / 2);
  const dy = fromRect.top + fromRect.height / 2 - (toRect.top + toRect.height / 2);
  const scale = fromRect.width / toRect.width;
  return `translate3d(${dx.toFixed(2)}px, ${dy.toFixed(2)}px, 0) scale(${scale.toFixed(4)})`;
}

function openLightbox(src: string, alt: string) {
  if (lightboxDialog.open || lightboxClosing) return;
  lightboxImg.src = src;
  lightboxImg.alt = alt;

  lightboxAnim?.cancel();
  lightboxDialog.classList.remove("is-open", "is-closing");
  lightboxDialog.showModal();
  avatarBtn.classList.add("is-morphing");

  const startTransform = getAvatarFlipTransform();
  const preferReduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  if (preferReduced) {
    lightboxDialog.classList.add("is-open");
    return;
  }

  // Trigger backdrop blur & close button fade right after lift-off
  requestAnimationFrame(() => {
    lightboxDialog.classList.add("is-open");
  });

  lightboxAnim = lightboxImg.animate(
    [
      { transform: startTransform },
      { transform: "translate3d(0, 0, 0) scale(1)" },
    ],
    {
      duration: 420,
      easing: "cubic-bezier(0.22, 1, 0.36, 1)",
      fill: "none",
    }
  );
}

function closeLightbox() {
  if (!lightboxDialog.open || lightboxClosing) return;
  lightboxClosing = true;

  const preferReduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const finishClose = () => {
    lightboxAnim?.cancel();
    lightboxAnim = null;
    lightboxDialog.classList.remove("is-open", "is-closing");
    if (lightboxDialog.open) lightboxDialog.close();
    avatarBtn.classList.remove("is-morphing");
    lightboxClosing = false;
    avatarBtn.focus({ preventScroll: true });
  };

  if (preferReduced) {
    finishClose();
    return;
  }

  lightboxAnim?.cancel();
  const endTransform = getAvatarFlipTransform();
  lightboxDialog.classList.remove("is-open");
  lightboxDialog.classList.add("is-closing");

  lightboxAnim = lightboxImg.animate(
    [
      { transform: "translate3d(0, 0, 0) scale(1)" },
      { transform: endTransform },
    ],
    {
      duration: 340,
      easing: "cubic-bezier(0.32, 0.72, 0, 1)",
      fill: "forwards",
    }
  );

  lightboxAnim.finished.then(finishClose, finishClose);
}

avatarBtn.addEventListener("click", () => {
  openLightbox(PROFILE.avatar, `${PROFILE.name} profile picture`);
});
document.getElementById("lightboxCloseBtn")!.addEventListener("click", closeLightbox);
lightboxBackdrop.addEventListener("click", closeLightbox);
lightboxImg.addEventListener("click", closeLightbox);
lightboxDialog.addEventListener("cancel", (event) => {
  event.preventDefault();
  closeLightbox();
});
lightboxDialog.addEventListener("click", (event) => {
  if (event.target === lightboxDialog || (event.target as HTMLElement).classList.contains("lightbox-stage")) {
    closeLightbox();
  }
});

// Live Discord + Spotify presence via Lanyard, with Last.fm fallback for last-spun Spotify tracks
function setSpotifyDisplay(opts: {
  title: string;
  subtitle: string;
  isLive: boolean;
  href?: string;
  artUrl?: string;
}) {
  const strip = document.getElementById("spinningStrip") as HTMLAnchorElement | null;
  const trackEl = document.getElementById("spotifyTrack");
  const artistEl = document.getElementById("spotifyArtist");
  const stateEl = document.getElementById("spotifyState");
  const artEl = document.getElementById("spotifyArt") as HTMLImageElement | null;
  if (!strip || !trackEl || !artistEl || !stateEl) return;

  strip.classList.toggle("is-live", opts.isLive);
  if (opts.href) strip.href = opts.href;
  trackEl.textContent = opts.title;
  artistEl.textContent = opts.subtitle;
  stateEl.textContent = opts.isLive ? "Spinning" : "Last spun";
  if (artEl && opts.artUrl) {
    artEl.src = opts.artUrl;
    artEl.alt = `${opts.title} cover`;
    artEl.classList.remove("is-empty");
  }
}

async function refreshLastFmFallback() {
  const { lastfmUser, lastfmApiKey } = PROFILE.spotify;
  if (!lastfmUser) return;
  try {
    let track: {
      name?: string;
      url?: string;
      artist?: { "#text"?: string };
      album?: { "#text"?: string };
      image?: { "#text"?: string; size?: string }[];
      "@attr"?: { nowplaying?: string };
    } | null = null;

    if (lastfmApiKey) {
      const url = `https://ws.audioscrobbler.com/2.0/?method=user.getrecenttracks&user=${encodeURIComponent(lastfmUser)}&api_key=${encodeURIComponent(lastfmApiKey)}&format=json&limit=1`;
      const res = await fetch(url);
      if (res.ok) track = (await res.json())?.recenttracks?.track?.[0] ?? null;
    } else {
      const url = `https://lastfm-last-played.biancarosa.com.br/${encodeURIComponent(lastfmUser)}/latest-song`;
      const res = await fetch(url);
      if (res.ok) track = (await res.json())?.track ?? null;
    }

    if (!track?.name) return;
    const isNow = track["@attr"]?.nowplaying === "true";
    const artist = track.artist?.["#text"] || "";
    const album = track.album?.["#text"] || "";
    const imgUrl =
      track.image?.find((i) => i.size === "large" || i.size === "extralarge")?.["#text"] ||
      track.image?.[track.image.length - 1]?.["#text"] ||
      "";
    setSpotifyDisplay({
      title: track.name,
      subtitle: album ? `${artist} · ${album}` : artist,
      isLive: isNow,
      href: track.url,
      artUrl: imgUrl,
    });
  } catch {
    // Keep existing text silently
  }
}

async function refreshPresence() {
  const discordNameEl = document.getElementById("discordName");
  const discordActivityEl = document.getElementById("discordActivity");
  const discordDotEl = document.getElementById("discordDot");
  const discordStatusEl = document.getElementById("discordStatus");
  const discordAvatarEl = document.getElementById("discordAvatar") as HTMLImageElement | null;

  let spotifyLiveFromLanyard = false;
  try {
    const res = await fetch(`https://api.lanyard.rest/v1/users/${PROFILE.discordId}`, {
      cache: "no-store",
    });
    if (res.ok) {
      const json = await res.json();
      const d = json?.data;
      if (d) {
        const user = d.discord_user;
        const status: string = d.discord_status || "offline";
        const activities: Array<{ type: number; name?: string; details?: string; state?: string }> =
          d.activities || [];

        if (discordNameEl && user) {
          discordNameEl.textContent = user.global_name || user.username || "SUWS";
        }
        if (discordDotEl) discordDotEl.setAttribute("data-status", status);
        if (discordStatusEl) discordStatusEl.textContent = status;

        if (discordAvatarEl && user?.avatar) {
          discordAvatarEl.src = `https://cdn.discordapp.com/avatars/${user.id}/${user.avatar}.png?size=96`;
          discordAvatarEl.alt = `${user.username || "Discord"} avatar`;
          discordAvatarEl.classList.remove("is-empty");
        }

        // Prefer Rich Presence / game (type 0), else custom status (type 4), else platform hint
        const game = activities.find((a) => a.type === 0);
        const custom = activities.find((a) => a.type === 4);
        if (discordActivityEl) {
          if (game) {
            discordActivityEl.textContent = game.details ? `${game.name} · ${game.details}` : game.name || "In game";
          } else if (custom?.state) {
            discordActivityEl.textContent = custom.state;
          } else if (status === "offline") {
            discordActivityEl.textContent = "Offline";
          } else {
            const client = d.active_on_discord_desktop
              ? "Desktop"
              : d.active_on_discord_mobile
              ? "Mobile"
              : "Web";
            discordActivityEl.textContent = `Active on ${client}`;
          }
        }

        if (d.listening_to_spotify && d.spotify?.song) {
          spotifyLiveFromLanyard = true;
          setSpotifyDisplay({
            title: d.spotify.song,
            subtitle: d.spotify.album ? `${d.spotify.artist} · ${d.spotify.album}` : d.spotify.artist,
            isLive: true,
            href: d.spotify.track_id ? `https://open.spotify.com/track/${d.spotify.track_id}` : PROFILE.spotify.url,
            artUrl: d.spotify.album_art_url,
          });
        }
      }
    }
  } catch {
    if (discordActivityEl && discordActivityEl.textContent === "Connecting…") {
      discordActivityEl.textContent = "Unavailable";
    }
  }

  if (!spotifyLiveFromLanyard) {
    await refreshLastFmFallback();
  }
}

refreshPresence();
window.setInterval(refreshPresence, 20000);

// Toast
const toastEl = document.getElementById("toast")!;
let toastTimer: number | undefined;
function showToast(msg: string) {
  toastEl.textContent = msg;
  toastEl.classList.add("show");
  window.clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => toastEl.classList.remove("show"), 1800);
}

// Copy email
async function copyEmail() {
  try {
    await navigator.clipboard.writeText(PROFILE.email);
    showToast(`Copied ${PROFILE.email}`);
  } catch {
    window.open(`https://mail.google.com/mail/?view=cm&to=${PROFILE.email}`, "_blank");
  }
}

// Email link: opens Gmail compose in a new tab + copies address as convenience
document.getElementById("emailFootLink")?.addEventListener("click", () => {
  navigator.clipboard?.writeText(PROFILE.email).catch(() => {});
  showToast(`Opening Gmail · ${PROFILE.email} copied`);
});

// 21-day GitHub grid
const calCells = document.getElementById("calCells")!;
const calReadout = document.getElementById("calReadout")!;
PROFILE.stats.days.forEach((d) => {
  if (!d) {
    const empty = document.createElement("div");
    empty.className = "cal-cell is-empty";
    calCells.appendChild(empty);
    return;
  }
  const cell = document.createElement("button");
  cell.type = "button";
  cell.className = "cal-cell";
  const lvl = d.c === 0 ? 0 : d.c <= 3 ? 1 : d.c <= 8 ? 2 : 3;
  cell.dataset.level = String(lvl);
  if (d.today) cell.classList.add("is-today");
  cell.textContent = String(d.day);
  const label = `Day ${d.day} · ${d.c} contrib${d.c === 1 ? "" : "s"}${d.today ? " (today)" : ""}`;
  cell.title = label;
  cell.setAttribute("aria-label", label);
  const showDay = () => { calReadout.textContent = label; };
  cell.addEventListener("mouseenter", showDay);
  cell.addEventListener("focus", showDay);
  cell.addEventListener("click", showDay);
  calCells.appendChild(cell);
});
calCells.addEventListener("mouseleave", () => { calReadout.textContent = "Hover a day"; });

// Persistent draggable & resizable spread manga panels per page (positions & sizes survive page switches)
const panelsLayer = document.getElementById("panelsLayer")!;
const panelGroups = new Map<PageId, HTMLElement>();
const pagePanelRefs = new Map<PageId, { el: HTMLElement; depth: number; dragged: boolean }[]>();
let activePanels: { el: HTMLElement; depth: number; dragged: boolean }[] = [];
let topPanelZ = 10;
let activeWheelResize: ((e: WheelEvent) => void) | null = null;
let activeTouchPinchTarget: {
  addPointer: (e: PointerEvent) => void;
  movePointer: (e: PointerEvent) => void;
  endPointer: (e: PointerEvent) => void;
  hasPointer: (id: number) => boolean;
} | null = null;

window.addEventListener(
  "wheel",
  (e) => {
    if (!activeWheelResize) return;
    e.preventDefault();
    e.stopPropagation();
    activeWheelResize(e);
  },
  { passive: false, capture: true }
);

// Catch a second pinch finger even if it lands slightly outside a small panel
window.addEventListener("pointerdown", (e) => {
  if (e.pointerType !== "touch" || !activeTouchPinchTarget) return;
  if (activeTouchPinchTarget.hasPointer(e.pointerId)) return;
  activeTouchPinchTarget.addPointer(e);
});
window.addEventListener("pointermove", (e) => {
  if (e.pointerType !== "touch" || !activeTouchPinchTarget) return;
  if (!activeTouchPinchTarget.hasPointer(e.pointerId)) return;
  activeTouchPinchTarget.movePointer(e);
});
const onWindowTouchEnd = (e: PointerEvent) => {
  if (e.pointerType !== "touch" || !activeTouchPinchTarget) return;
  if (!activeTouchPinchTarget.hasPointer(e.pointerId)) return;
  activeTouchPinchTarget.endPointer(e);
};
window.addEventListener("pointerup", onWindowTouchEnd);
window.addEventListener("pointercancel", onWindowTouchEnd);

function initAllPanels() {
  (Object.keys(PAGE_PANELS) as PageId[]).forEach((pageId) => {
    const group = document.createElement("div");
    group.className = "panels-group";
    group.dataset.page = pageId;

    const refs = PAGE_PANELS[pageId].map((p) => {
      const el = document.createElement("div");
      el.className = "manga-panel";
      el.setAttribute("style", p.style);
      el.style.setProperty("--rot", `${p.rotate}deg`);
      el.innerHTML = `<img src="${p.src}" alt="${p.alt}" />`;

      const ref = { el, depth: p.depth, dragged: false };
      const pointers = new Map<number, { x: number; y: number }>();

      let baseWidth = 0;
      let startX = 0;
      let startY = 0;
      let origLeft = 0;
      let origTop = 0;
      let lastPointerX = 0;
      let lastPointerY = 0;
      let moved = false;

      // Two-finger pinch state
      let pinchStartDist = 0;
      let pinchStartWidth = 0;
      let pinchStartMidX = 0;
      let pinchStartMidY = 0;
      let pinchStartLeft = 0;
      let pinchStartTop = 0;

      const getBounds = () => {
        const refW = baseWidth || el.offsetWidth || 120;
        const minW = Math.max(56, Math.round(refW * 0.5));
        const maxW = Math.min(Math.round(window.innerWidth * 0.52), Math.max(380, Math.round(refW * 2.8)));
        return { minW, maxW };
      };

      const lockPanelCoords = () => {
        if (!baseWidth) baseWidth = el.offsetWidth || 120;
        if (el.style.right !== "auto" || !el.style.left) {
          const rect = el.getBoundingClientRect();
          const curW = el.offsetWidth || rect.width;
          const curH = el.offsetHeight || rect.height;
          const lockedLeft = rect.left + (rect.width - curW) / 2;
          const lockedTop = rect.top + (rect.height - curH) / 2;
          el.style.right = "auto";
          el.style.bottom = "auto";
          el.style.left = `${lockedLeft}px`;
          el.style.top = `${lockedTop}px`;
          el.style.width = `${curW}px`;
        }
      };

      const applyResize = (targetW: number, anchorX: number, anchorY: number) => {
        const { minW, maxW } = getBounds();
        const oldW = el.offsetWidth || baseWidth || 120;
        const oldH = el.offsetHeight || oldW;
        const newW = Math.max(minW, Math.min(maxW, targetW));
        const ratio = newW / oldW;
        const newH = oldH * ratio;

        const curLeft = parseFloat(el.style.left) || 0;
        const curTop = parseFloat(el.style.top) || 0;
        let nextLeft = anchorX - (anchorX - curLeft) * ratio;
        let nextTop = anchorY - (anchorY - curTop) * ratio;

        nextLeft = Math.max(0, Math.min(Math.max(0, window.innerWidth - newW), nextLeft));
        nextTop = Math.max(0, Math.min(Math.max(0, window.innerHeight - newH), nextTop));

        el.style.width = `${newW}px`;
        el.style.left = `${nextLeft}px`;
        el.style.top = `${nextTop}px`;

        // Keep drag baseline synced so moving after scrolling never jumps
        origLeft = nextLeft;
        origTop = nextTop;
        startX = lastPointerX;
        startY = lastPointerY;
        moved = true;
        ref.dragged = true;
        el.style.setProperty("--px", "0px");
        el.style.setProperty("--py", "0px");
      };

      const onHeldWheel = (e: WheelEvent) => {
        const clampedDelta = Math.max(-160, Math.min(160, e.deltaY));
        // Scroll up (negative deltaY) expands; scroll down (positive deltaY) shrinks
        const factor = Math.exp(-clampedDelta * 0.0011);
        applyResize(el.offsetWidth * factor, e.clientX, e.clientY);
      };

      const beginPinch = () => {
        const pts = Array.from(pointers.values());
        if (pts.length < 2) return;
        const [p1, p2] = pts;
        pinchStartDist = Math.max(10, Math.hypot(p2.x - p1.x, p2.y - p1.y));
        pinchStartWidth = el.offsetWidth || baseWidth || 120;
        pinchStartMidX = (p1.x + p2.x) / 2;
        pinchStartMidY = (p1.y + p2.y) / 2;
        pinchStartLeft = parseFloat(el.style.left) || 0;
        pinchStartTop = parseFloat(el.style.top) || 0;
        moved = true;
        ref.dragged = true;
        el.style.setProperty("--px", "0px");
        el.style.setProperty("--py", "0px");
      };

      const handlePointerDown = (e: PointerEvent) => {
        if (e.pointerType === "mouse" && e.button !== 0) return;
        e.stopPropagation();

        lockPanelCoords();
        pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });
        try {
          el.setPointerCapture(e.pointerId);
        } catch {
          // Synthetic or already-ended pointers can skip capture safely
        }

        if (pointers.size === 1) {
          startX = e.clientX;
          startY = e.clientY;
          lastPointerX = e.clientX;
          lastPointerY = e.clientY;
          origLeft = parseFloat(el.style.left) || 0;
          origTop = parseFloat(el.style.top) || 0;
          moved = false;

          el.style.zIndex = String(++topPanelZ);
          el.classList.add("is-dragging");
          if (e.pointerType === "touch") {
            activeTouchPinchTarget = pinchTarget;
          } else {
            activeWheelResize = onHeldWheel;
          }
        } else if (pointers.size === 2) {
          activeWheelResize = null;
          beginPinch();
        }
      };

      const handlePointerMove = (e: PointerEvent) => {
        if (!pointers.has(e.pointerId)) return;
        pointers.set(e.pointerId, { x: e.clientX, y: e.clientY });

        if (pointers.size >= 2) {
          const pts = Array.from(pointers.values());
          const [p1, p2] = pts;
          const dist = Math.hypot(p2.x - p1.x, p2.y - p1.y);
          const midX = (p1.x + p2.x) / 2;
          const midY = (p1.y + p2.y) / 2;

          const { minW, maxW } = getBounds();
          const newW = Math.max(minW, Math.min(maxW, pinchStartWidth * (dist / pinchStartDist)));
          const actualRatio = newW / pinchStartWidth;
          const aspect = (el.offsetHeight || pinchStartWidth) / (el.offsetWidth || pinchStartWidth);
          const newH = newW * aspect;

          let nextLeft = midX - (pinchStartMidX - pinchStartLeft) * actualRatio;
          let nextTop = midY - (pinchStartMidY - pinchStartTop) * actualRatio;
          nextLeft = Math.max(0, Math.min(Math.max(0, window.innerWidth - newW), nextLeft));
          nextTop = Math.max(0, Math.min(Math.max(0, window.innerHeight - newH), nextTop));

          el.style.width = `${newW}px`;
          el.style.left = `${nextLeft}px`;
          el.style.top = `${nextTop}px`;
          return;
        }

        if (!el.classList.contains("is-dragging")) return;
        lastPointerX = e.clientX;
        lastPointerY = e.clientY;
        const dx = e.clientX - startX;
        const dy = e.clientY - startY;
        if (Math.hypot(dx, dy) > 4) {
          moved = true;
          ref.dragged = true;
          el.style.setProperty("--px", "0px");
          el.style.setProperty("--py", "0px");
        }
        const maxLeft = Math.max(0, window.innerWidth - el.offsetWidth);
        const maxTop = Math.max(0, window.innerHeight - el.offsetHeight);
        el.style.left = `${Math.max(0, Math.min(maxLeft, origLeft + dx))}px`;
        el.style.top = `${Math.max(0, Math.min(maxTop, origTop + dy))}px`;
      };

      const finishPointer = (e: PointerEvent) => {
        if (!pointers.has(e.pointerId)) return;
        pointers.delete(e.pointerId);
        try {
          if (el.hasPointerCapture(e.pointerId)) {
            el.releasePointerCapture(e.pointerId);
          }
        } catch {
          // ignore
        }

        if (pointers.size === 1) {
          // Smoothly resume single-finger drag from remaining pointer
          const [rem] = Array.from(pointers.values());
          startX = rem.x;
          startY = rem.y;
          lastPointerX = rem.x;
          lastPointerY = rem.y;
          origLeft = parseFloat(el.style.left) || 0;
          origTop = parseFloat(el.style.top) || 0;
          return;
        }

        if (pointers.size === 0) {
          el.classList.remove("is-dragging");
          if (activeWheelResize === onHeldWheel) {
            activeWheelResize = null;
          }
          if (activeTouchPinchTarget === pinchTarget) {
            activeTouchPinchTarget = null;
          }
          if (!moved) {
            const r = el.getBoundingClientRect();
            triggerPulse(r.left + r.width / 2, r.top + r.height / 2);
          }
        }
      };

      const pinchTarget = {
        addPointer: handlePointerDown,
        movePointer: handlePointerMove,
        endPointer: finishPointer,
        hasPointer: (id: number) => pointers.has(id),
      };

      el.addEventListener("pointerdown", handlePointerDown);
      el.addEventListener("pointermove", handlePointerMove);
      el.addEventListener("pointerup", finishPointer);
      el.addEventListener("pointercancel", finishPointer);

      group.appendChild(el);
      return ref;
    });

    panelsLayer.appendChild(group);
    panelGroups.set(pageId, group);
    pagePanelRefs.set(pageId, refs);
  });
}

window.addEventListener("blur", () => {
  activeWheelResize = null;
  activeTouchPinchTarget = null;
});

initAllPanels();

function switchPanelGroup(target: PageId, prev: PageId, dir: "up" | "down", animate: boolean) {
  panelGroups.forEach((group, id) => {
    group.classList.remove("is-entering-down", "is-entering-up", "is-leaving-down", "is-leaving-up");
    if (id === target) {
      group.classList.add("is-active");
      if (animate) {
        void group.offsetWidth;
        group.classList.add(dir === "down" ? "is-entering-down" : "is-entering-up");
      }
    } else if (id === prev && animate) {
      group.classList.remove("is-active");
      void group.offsetWidth;
      group.classList.add(dir === "down" ? "is-leaving-down" : "is-leaving-up");
    } else {
      group.classList.remove("is-active");
    }
  });
  activePanels = pagePanelRefs.get(target) || [];
}

// Page router + directional up/down scroll animations
const validPages: PageId[] = ["home", "focus", "toolbox", "activity", "portofolio"];
let currentPage: PageId = "home";
const animClasses = ["is-entering-down", "is-entering-up", "is-leaving-down", "is-leaving-up"];
let leaveTimer: number | undefined;

function navigate(raw: string, forcedDir?: "up" | "down") {
  const target: PageId = validPages.includes(raw as PageId) ? (raw as PageId) : "home";
  const prev = currentPage;
  const prevIdx = validPages.indexOf(prev);
  const nextIdx = validPages.indexOf(target);
  const dir: "up" | "down" = forcedDir ?? (nextIdx >= prevIdx ? "down" : "up");

  currentPage = target;
  window.clearTimeout(leaveTimer);

  document.querySelectorAll<HTMLElement>(".page").forEach((el) => {
    const id = el.dataset.page as PageId;
    el.classList.remove(...animClasses);

    if (id === target) {
      el.classList.add("is-active");
      if (prev !== target) {
        void el.offsetWidth;
        el.classList.add(dir === "down" ? "is-entering-down" : "is-entering-up");
      }
    } else if (id === prev && prev !== target) {
      el.classList.remove("is-active");
      void el.offsetWidth;
      el.classList.add(dir === "down" ? "is-leaving-down" : "is-leaving-up");
    } else {
      el.classList.remove("is-active");
    }
  });

  leaveTimer = window.setTimeout(() => {
    document.querySelectorAll<HTMLElement>(".page, .panels-group").forEach((el) => {
      el.classList.remove("is-leaving-down", "is-leaving-up");
    });
  }, 210);

  document.querySelectorAll<HTMLElement>(".nav-tab").forEach((el) => {
    if (el.dataset.route === target) el.setAttribute("aria-current", "page");
    else el.removeAttribute("aria-current");
  });
  switchPanelGroup(target, prev, dir, prev !== target);
}

function stepPage(direction: "up" | "down") {
  const idx = validPages.indexOf(currentPage);
  const next =
    direction === "down"
      ? (idx + 1) % validPages.length
      : (idx - 1 + validPages.length) % validPages.length;
  navigate(validPages[next], direction);
}

// Scroll through pages ONLY when hovering over the tight page selection area (.spine-nav)
const spineNav = document.querySelector<HTMLElement>(".spine-nav")!;
let lastWheelAt = 0;
let lastTriggerAt = 0;
let wheelAccum = 0;

spineNav.addEventListener(
  "wheel",
  (e) => {
    if (cmdDialog.open || lightboxDialog.open) return;
    e.preventDefault();
    const now = performance.now();
    if (now - lastWheelAt > 160) wheelAccum = 0;
    lastWheelAt = now;

    if (now - lastTriggerAt < 75) return;
    wheelAccum += e.deltaY;

    if (Math.abs(wheelAccum) >= 20) {
      const dir = wheelAccum > 0 ? "down" : "up";
      wheelAccum = 0;
      lastTriggerAt = now;
      stepPage(dir);
    }
  },
  { passive: false }
);

document.querySelectorAll<HTMLElement>("[data-route]").forEach((el) => {
  el.addEventListener("click", () => {
    navigate(el.dataset.route || "home");
  });
});

if (location.hash) {
  navigate(location.hash.replace(/^#\/?/, ""));
  history.replaceState(null, "", location.pathname + location.search);
} else {
  navigate("home");
}

// Rust/WASM Dot-Matrix Pulse Engine
const canvas = document.getElementById("dotCanvas") as HTMLCanvasElement;
const ctx = canvas.getContext("2d")!;
const reducedMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

// Interpolate dot color smoothly from pure black (#0F0F0F) to rose-pink (#E11D48)
function mixBlackToPink(t: number): string {
  if (t <= 0.01) return "#0F0F0F";
  if (t >= 0.99) return "#E11D48";
  const r = Math.round(15 + (225 - 15) * t);
  const g = Math.round(15 + (29 - 15) * t);
  const b = Math.round(15 + (72 - 15) * t);
  return `rgb(${r},${g},${b})`;
}

let wasmField: InstanceType<WasmModule["DotField"]> | null = null;
let wasmFuzzy: WasmModule["fuzzy_match"] | null = null;

function resizeCanvas() {
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  const w = window.innerWidth;
  const h = window.innerHeight;
  canvas.width = Math.max(1, Math.floor(w * dpr));
  canvas.height = Math.max(1, Math.floor(h * dpr));
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  wasmField?.resize(w, h);
}
resizeCanvas();
window.addEventListener("resize", resizeCanvas);

function triggerPulse(x: number, y: number) {
  wasmField?.pulse(x, y, performance.now());
}

window.addEventListener("pointermove", (e) => {
  const target = e.target as HTMLElement | null;
  const inQuietZone = Boolean(
    target?.closest(".spine-nav, .activity-sections, .porto-placeholder, .footbar, .corner-bar, a, button, dialog")
  );
  if (inQuietZone) {
    wasmField?.set_pointer(-999, -999, false);
  } else {
    wasmField?.set_pointer(e.clientX, e.clientY, true);
  }

  if (!reducedMotion) {
    const nx = e.clientX / window.innerWidth - 0.5;
    const ny = e.clientY / window.innerHeight - 0.5;
    for (const p of activePanels) {
      if (p.dragged) continue;
      p.el.style.setProperty("--px", `${(-nx * p.depth).toFixed(1)}px`);
      p.el.style.setProperty("--py", `${(-ny * p.depth).toFixed(1)}px`);
    }
  }
});

window.addEventListener("pointerleave", () => {
  wasmField?.set_pointer(-999, -999, false);
});

document.addEventListener("click", (e) => {
  if ((e.target as HTMLElement).closest("a, button, dialog, input, .manga-panel")) return;
  triggerPulse(e.clientX, e.clientY);
});

function drawFrame(now: number) {
  const w = window.innerWidth;
  const h = window.innerHeight;
  ctx.clearRect(0, 0, w, h);

  if (wasmField) {
    const data = wasmField.compute_frame(now, reducedMotion);
    for (let i = 0; i < data.length; i += 5) {
      const x = data[i];
      const y = data[i + 1];
      const r = data[i + 2];
      const alpha = data[i + 3];
      const pinkMix = data[i + 4];
      ctx.globalAlpha = alpha;
      ctx.fillStyle = mixBlackToPink(pinkMix);
      ctx.beginPath();
      ctx.arc(x, y, r, 0, Math.PI * 2);
      ctx.fill();
    }
  }
  ctx.globalAlpha = 1;
  if (!reducedMotion) requestAnimationFrame(drawFrame);
}

(async () => {
  try {
    const mod = (await import("./wasm/suws_wasm.js")) as unknown as WasmModule;
    await mod.default();
    wasmField = new mod.DotField(window.innerWidth, window.innerHeight, 20);
    wasmFuzzy = mod.fuzzy_match;
    if (reducedMotion) drawFrame(performance.now());
  } catch (err) {
    console.warn("WASM init fallback:", err);
  }
})();

requestAnimationFrame(drawFrame);

// Command Palette (<dialog closedby="any"> + FLIP motion + Rust fuzzy_match)
const cmdDialog = document.getElementById("cmdDialog") as HTMLDialogElement;
const cmdBackdrop = document.getElementById("cmdBackdrop") as HTMLDivElement;
const cmdPanel = document.getElementById("cmdPanel") as HTMLDivElement;
const openCmdBtn = document.getElementById("openCmdBtn") as HTMLButtonElement;
const cmdInput = document.getElementById("cmdInput") as HTMLInputElement;
const cmdList = document.getElementById("cmdList")!;
let activeIdx = 0;
let cmdAnim: Animation | null = null;
let cmdClosing = false;

const commands = [
  { name: "Go to Home", sub: "page", run: () => navigate("home") },
  { name: "Go to Focus", sub: "page", run: () => navigate("focus") },
  { name: "Go to Toolbox", sub: "page", run: () => navigate("toolbox") },
  { name: "Go to Activity", sub: "page", run: () => navigate("activity") },
  { name: "Go to Portofolio", sub: "featured", run: () => navigate("portofolio") },
  {
    name: "Open Gmail compose",
    sub: PROFILE.email,
    run: () => {
      window.open(`https://mail.google.com/mail/?view=cm&to=${PROFILE.email}`, "_blank", "noopener,noreferrer");
      navigator.clipboard?.writeText(PROFILE.email).catch(() => {});
      showToast(`Opening Gmail · ${PROFILE.email} copied`);
    },
  },
  { name: "Copy email address", sub: PROFILE.email, run: copyEmail },
  ...PROFILE.socials
    .filter((s) => !s.copyValue && s.url)
    .map((s) => ({
      name: `Open ${s.label}`,
      sub: s.sub,
      run: () => window.open(s.url, "_blank"),
    })),
  {
    name: "Pulse dot-matrix field",
    sub: "wasm wave",
    run: () => triggerPulse(window.innerWidth * 0.65, window.innerHeight * 0.35),
  },
];

function scoreCommand(text: string, query: string): { score: number; indices: number[] } | null {
  if (wasmFuzzy) {
    const res = wasmFuzzy(text, query);
    if (res.length === 0) return null;
    return { score: res[0], indices: Array.from(res.slice(1)) };
  }
  if (!query.trim()) return { score: 1, indices: [] };
  const t = text.toLowerCase();
  const q = query.trim().toLowerCase();
  let qi = 0;
  const indices: number[] = [];
  for (let i = 0; i < t.length && qi < q.length; i++) {
    if (t[i] === q[qi]) { indices.push(i); qi++; }
  }
  return qi === q.length ? { score: 100 - (indices[indices.length - 1] - indices[0]), indices } : null;
}

function highlight(text: string, indices: number[]): string {
  if (!indices.length) return text;
  const set = new Set(indices);
  return [...text].map((ch, i) => (set.has(i) ? `<mark>${ch}</mark>` : ch)).join("");
}

let filtered = commands.map((c) => ({ ...c, score: 1, indices: [] as number[] }));

function renderCommands() {
  const q = cmdInput.value.trim();
  filtered = commands
    .map((c) => {
      const m = scoreCommand(c.name, q);
      return m ? { ...c, score: m.score, indices: m.indices } : null;
    })
    .filter((x): x is NonNullable<typeof x> => x !== null)
    .sort((a, b) => b.score - a.score);

  activeIdx = Math.min(activeIdx, Math.max(0, filtered.length - 1));
  if (!filtered.length) {
    cmdList.innerHTML = `<li class="cmd-empty">No matching command.</li>`;
    return;
  }
  cmdList.innerHTML = filtered
    .map(
      (item, i) => `
      <li>
        <button type="button" class="cmd-item" role="option" aria-selected="${i === activeIdx}" data-idx="${i}">
          <span>${highlight(item.name, item.indices)}</span>
          <span class="cmd-sub">${item.sub}</span>
        </button>
      </li>`
    )
    .join("");
}

function getCmdFlipTransform(): string {
  const fromRect = openCmdBtn.getBoundingClientRect();
  const toRect = cmdPanel.getBoundingClientRect();
  if (!toRect.width || !fromRect.width) return "translate3d(0, -18px, 0) scale(0.92)";
  const dx = (fromRect.left + fromRect.width / 2 - (toRect.left + toRect.width / 2)) * 0.42;
  const dy = (fromRect.top + fromRect.height / 2 - (toRect.top + toRect.height / 2)) * 0.42;
  return `translate3d(${dx.toFixed(2)}px, ${dy.toFixed(2)}px, 0) scale(0.86)`;
}

function openCmd() {
  if (cmdDialog.open || cmdClosing) return;
  cmdInput.value = "";
  activeIdx = 0;
  renderCommands();

  cmdAnim?.cancel();
  cmdDialog.classList.remove("is-open", "is-closing");
  cmdDialog.showModal();
  cmdInput.focus();

  const preferReduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (preferReduced) {
    cmdDialog.classList.add("is-open");
    return;
  }

  const startTransform = getCmdFlipTransform();
  requestAnimationFrame(() => {
    cmdDialog.classList.add("is-open");
  });

  cmdAnim = cmdPanel.animate(
    [
      { opacity: 0, transform: startTransform },
      { opacity: 1, transform: "translate3d(0, 0, 0) scale(1)" },
    ],
    {
      duration: 380,
      easing: "cubic-bezier(0.22, 1, 0.36, 1)",
      fill: "none",
    }
  );
}

function closeCmd(afterClose?: () => void) {
  if (!cmdDialog.open || cmdClosing) return;
  cmdClosing = true;

  const preferReduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const finishClose = () => {
    cmdAnim?.cancel();
    cmdAnim = null;
    cmdDialog.classList.remove("is-open", "is-closing");
    if (cmdDialog.open) cmdDialog.close();
    cmdClosing = false;
    afterClose?.();
  };

  if (preferReduced) {
    finishClose();
    return;
  }

  cmdAnim?.cancel();
  const endTransform = getCmdFlipTransform();
  cmdDialog.classList.remove("is-open");
  cmdDialog.classList.add("is-closing");

  cmdAnim = cmdPanel.animate(
    [
      { opacity: 1, transform: "translate3d(0, 0, 0) scale(1)" },
      { opacity: 0, transform: endTransform },
    ],
    {
      duration: 260,
      easing: "cubic-bezier(0.32, 0.72, 0, 1)",
      fill: "forwards",
    }
  );

  cmdAnim.finished.then(finishClose, finishClose);
}

function runCommand(idx: number) {
  const item = filtered[idx];
  if (!item) return;
  closeCmd(() => item.run());
}

openCmdBtn.addEventListener("click", openCmd);
document.getElementById("cmdCloseBtn")!.addEventListener("click", () => closeCmd());
cmdBackdrop.addEventListener("click", () => closeCmd());
cmdDialog.addEventListener("cancel", (event) => {
  event.preventDefault();
  closeCmd();
});
cmdDialog.addEventListener("click", (event) => {
  if (event.target === cmdDialog || (event.target as HTMLElement).id === "cmdStage") {
    closeCmd();
  }
});
cmdInput.addEventListener("input", () => { activeIdx = 0; renderCommands(); });
cmdList.addEventListener("click", (e) => {
  const btn = (e.target as HTMLElement).closest<HTMLElement>(".cmd-item");
  if (btn) runCommand(Number(btn.dataset.idx));
});
cmdInput.addEventListener("keydown", (e) => {
  if (e.key === "ArrowDown") {
    e.preventDefault();
    activeIdx = (activeIdx + 1) % Math.max(1, filtered.length);
    renderCommands();
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    activeIdx = (activeIdx - 1 + Math.max(1, filtered.length)) % Math.max(1, filtered.length);
    renderCommands();
  } else if (e.key === "Enter") {
    e.preventDefault();
    runCommand(activeIdx);
  }
});

// Disable right-click context menu
document.addEventListener("contextmenu", (e) => e.preventDefault());

window.addEventListener("keydown", (e) => {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
    e.preventDefault();
    if (cmdDialog.open) closeCmd();
    else openCmd();
    return;
  }

  if (cmdDialog.open || lightboxDialog.open) return;
  const activeTag = (document.activeElement as HTMLElement | null)?.tagName;
  if (activeTag === "INPUT" || activeTag === "TEXTAREA") return;

  if (e.key === "ArrowDown" || e.key === "ArrowUp") {
    e.preventDefault();
    stepPage(e.key === "ArrowDown" ? "down" : "up");
  }
});
