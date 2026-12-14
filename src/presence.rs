use serde::Deserialize;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestCache, RequestInit, Response};

use crate::data::{DISCORD_ID, LASTFM_USER, SPOTIFY_URL};

#[derive(Clone, Debug)]
pub struct SpotifyState {
    pub title: String,
    pub subtitle: String,
    pub is_live: bool,
    pub href: String,
    pub art_url: String,
}

impl Default for SpotifyState {
    fn default() -> Self {
        Self {
            title: "Loading…".to_string(),
            subtitle: format!("@{LASTFM_USER}"),
            is_live: false,
            href: format!("https://www.last.fm/user/{LASTFM_USER}"),
            art_url: String::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct DiscordState {
    pub name: String,
    pub activity: String,
    pub status: String,
    pub avatar_url: String,
    pub href: String,
}

impl Default for DiscordState {
    fn default() -> Self {
        Self {
            name: "susena".to_string(),
            activity: "Connecting…".to_string(),
            status: "offline".to_string(),
            avatar_url: String::new(),
            href: format!("https://discord.com/users/{DISCORD_ID}"),
        }
    }
}

#[derive(Deserialize)]
struct LanyardResponse {
    data: Option<LanyardData>,
}

#[derive(Deserialize)]
struct LanyardData {
    discord_status: Option<String>,
    discord_user: Option<LanyardUser>,
    #[serde(default)]
    activities: Vec<LanyardActivity>,
    #[serde(default)]
    listening_to_spotify: bool,
    spotify: Option<LanyardSpotify>,
}

#[derive(Deserialize)]
struct LanyardUser {
    id: String,
    username: Option<String>,
    global_name: Option<String>,
    avatar: Option<String>,
}

#[derive(Deserialize)]
struct LanyardActivity {
    #[serde(rename = "type")]
    kind: u8,
    name: Option<String>,
    details: Option<String>,
    state: Option<String>,
}

#[derive(Deserialize)]
struct LanyardSpotify {
    song: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    track_id: Option<String>,
    album_art_url: Option<String>,
}

#[derive(Deserialize)]
struct LastFmResponse {
    track: Option<LastFmTrack>,
}

#[derive(Deserialize)]
struct LastFmTrack {
    name: Option<String>,
    url: Option<String>,
    artist: Option<LastFmText>,
    album: Option<LastFmText>,
    #[serde(default)]
    image: Vec<LastFmImage>,
    #[serde(rename = "@attr")]
    attr: Option<LastFmAttr>,
}

#[derive(Deserialize)]
struct LastFmText {
    #[serde(rename = "#text")]
    text: Option<String>,
}

#[derive(Deserialize)]
struct LastFmImage {
    #[serde(rename = "#text")]
    text: Option<String>,
    size: Option<String>,
}

#[derive(Deserialize)]
struct LastFmAttr {
    nowplaying: Option<String>,
}

async fn fetch_json<T: for<'de> Deserialize<'de>>(url: &str, no_store: bool) -> Option<T> {
    let window = web_sys::window()?;
    let init = RequestInit::new();
    init.set_method("GET");
    if no_store {
        init.set_cache(RequestCache::NoStore);
    }
    let req = Request::new_with_str_and_init(url, &init).ok()?;
    let resp_val = JsFuture::from(window.fetch_with_request(&req)).await.ok()?;
    let resp: Response = resp_val.dyn_into().ok()?;
    if !resp.ok() {
        return None;
    }
    let text_val = JsFuture::from(resp.text().ok()?).await.ok()?;
    let text = text_val.as_string()?;
    serde_json::from_str(&text).ok()
}

pub async fn fetch_presence() -> (Option<DiscordState>, Option<SpotifyState>) {
    let mut discord_out: Option<DiscordState> = None;
    let mut spotify_out: Option<SpotifyState> = None;

    let lanyard_url = format!("https://api.lanyard.rest/v1/users/{DISCORD_ID}");
    if let Some(parsed) = fetch_json::<LanyardResponse>(&lanyard_url, true).await
        && let Some(d) = parsed.data
    {
        let status = d.discord_status.unwrap_or_else(|| "offline".to_string());
        let name = d
            .discord_user
            .as_ref()
            .and_then(|u| u.global_name.clone().or_else(|| u.username.clone()))
            .unwrap_or_else(|| "SUWS".to_string());

        let avatar_url = d
            .discord_user
            .as_ref()
            .and_then(|u| {
                u.avatar.as_ref().map(|av| {
                    format!(
                        "https://cdn.discordapp.com/avatars/{}/{av}.png?size=96",
                        u.id
                    )
                })
            })
            .unwrap_or_default();

        let custom = d.activities.iter().find(|a| a.kind == 4);
        let rich = d.activities.iter().find(|a| a.kind != 4 && a.kind != 2);

        let activity = if let Some(r) = rich {
            let mut parts = Vec::new();
            if let Some(n) = &r.name
                && !n.is_empty()
            {
                parts.push(n.as_str());
            }
            if let Some(det) = &r.details
                && !det.is_empty()
            {
                parts.push(det.as_str());
            } else if let Some(st) = &r.state
                && !st.is_empty()
            {
                parts.push(st.as_str());
            }
            if parts.is_empty() {
                "In app".to_string()
            } else {
                parts.join(" · ")
            }
        } else if let Some(c) = custom
            && let Some(st) = &c.state
            && !st.is_empty()
        {
            st.clone()
        } else if status == "offline" {
            "Offline right now".to_string()
        } else {
            "Chilling".to_string()
        };

        discord_out = Some(DiscordState {
            name,
            activity,
            status,
            avatar_url,
            href: format!("https://discord.com/users/{DISCORD_ID}"),
        });

        if d.listening_to_spotify
            && let Some(sp) = d.spotify
            && let Some(song) = sp.song
        {
            let artist = sp.artist.unwrap_or_default();
            let subtitle = match sp.album {
                Some(alb) if !alb.is_empty() => format!("{artist} · {alb}"),
                _ => artist,
            };
            let href = match sp.track_id {
                Some(tid) if !tid.is_empty() => format!("https://open.spotify.com/track/{tid}"),
                _ => SPOTIFY_URL.to_string(),
            };
            spotify_out = Some(SpotifyState {
                title: song,
                subtitle,
                is_live: true,
                href,
                art_url: sp.album_art_url.unwrap_or_default(),
            });
        }
    }

    if spotify_out.is_none() {
        let lfm_url =
            format!("https://lastfm-last-played.biancarosa.com.br/{LASTFM_USER}/latest-song");
        if let Some(parsed) = fetch_json::<LastFmResponse>(&lfm_url, false).await
            && let Some(track) = parsed.track
            && let Some(title) = track.name
            && !title.is_empty()
        {
            let is_live = track
                .attr
                .and_then(|a| a.nowplaying)
                .is_some_and(|v| v == "true");
            let artist = track.artist.and_then(|a| a.text).unwrap_or_default();
            let album = track.album.and_then(|a| a.text).unwrap_or_default();
            let subtitle = if album.is_empty() {
                artist
            } else {
                format!("{artist} · {album}")
            };
            let art_url = track
                .image
                .iter()
                .find(|i| matches!(i.size.as_deref(), Some("large" | "extralarge")))
                .or_else(|| track.image.last())
                .and_then(|i| i.text.clone())
                .filter(|u| !u.is_empty() && !u.contains("2a96cbd8b46e442fc41c2b86b821562f"))
                .unwrap_or_default();
            let href = track
                .url
                .filter(|u| !u.is_empty())
                .unwrap_or_else(|| format!("https://www.last.fm/user/{LASTFM_USER}"));

            spotify_out = Some(SpotifyState {
                title,
                subtitle,
                is_live,
                href,
                art_url,
            });
        }
    }

    (discord_out, spotify_out)
}
