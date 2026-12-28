use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, MouseEvent, PointerEvent, Window};

use crate::data::{palette_by_id, parse_hex_rgb};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DemoId {
    KineticType,
    CurveLab,
    VerletMesh,
    BoidsSwarm,
    ThemeStudio,
}

impl DemoId {
    pub const ALL: [DemoId; 5] = [
        DemoId::KineticType,
        DemoId::CurveLab,
        DemoId::VerletMesh,
        DemoId::BoidsSwarm,
        DemoId::ThemeStudio,
    ];

    pub fn num(self) -> &'static str {
        match self {
            DemoId::KineticType => "01",
            DemoId::CurveLab => "02",
            DemoId::VerletMesh => "03",
            DemoId::BoidsSwarm => "04",
            DemoId::ThemeStudio => "05",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            DemoId::KineticType => "Kinetic Type",
            DemoId::CurveLab => "Curve Lab",
            DemoId::VerletMesh => "Verlet Mesh",
            DemoId::BoidsSwarm => "Boids Swarm",
            DemoId::ThemeStudio => "Theme Studio",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            DemoId::KineticType => "Spring-physics typography · Hover to warp, click to blast",
            DemoId::CurveLab => "Live easing & spring solver · Click to replay, switch curves",
            DemoId::VerletMesh => "Rust Verlet fabric · Drag to whip, tension glows accent",
            DemoId::BoidsSwarm => "260-agent flocking needles · Move to guide, click to scatter",
            DemoId::ThemeStudio => "10 WCAG AA palettes, polarity, custom accent & corner geometry",
        }
    }

    pub fn short_subtitle(self) -> &'static str {
        match self {
            DemoId::KineticType => "Spring-physics type",
            DemoId::CurveLab => "Easing & spring solver",
            DemoId::VerletMesh => "Interactive cloth mesh",
            DemoId::BoidsSwarm => "Flocking needle swarm",
            DemoId::ThemeStudio => "Palettes, polarity & geometry",
        }
    }

    pub fn preview_svg(self) -> &'static str {
        match self {
            DemoId::KineticType => {
                r#"<svg class="pg-svg pg-svg-type" viewBox="0 0 280 112" fill="none" xmlns="http://www.w3.org/2000/svg">
  <g class="pg-v-muted" fill="currentColor" opacity="0.28">
    <circle cx="36" cy="24" r="1.4"/><circle cx="52" cy="24" r="1.4"/><circle cx="68" cy="24" r="1.4"/>
    <circle cx="36" cy="88" r="1.4"/><circle cx="52" cy="88" r="1.4"/><circle cx="68" cy="88" r="1.4"/>
    <circle cx="228" cy="24" r="1.4"/><circle cx="244" cy="24" r="1.4"/>
    <circle cx="228" cy="88" r="1.4"/><circle cx="244" cy="88" r="1.4"/>
  </g>
  <g class="pg-v-ink" fill="currentColor">
    <circle cx="88" cy="28" r="2.8"/><circle cx="100" cy="24" r="2.8"/><circle cx="114" cy="24" r="2.8"/><circle cx="126" cy="28" r="2.8"/>
    <circle cx="82" cy="39" r="2.8"/><circle cx="86" cy="50" r="2.8"/><circle cx="99" cy="54" r="2.8"/><circle cx="113" cy="58" r="2.8"/>
    <circle cx="126" cy="65" r="2.8"/><circle cx="127" cy="77" r="2.8"/><circle cx="117" cy="86" r="2.8"/><circle cx="103" cy="88" r="2.8"/><circle cx="89" cy="86" r="2.8"/><circle cx="79" cy="78" r="2.6"/>
  </g>
  <g class="pg-v-burst">
    <line x1="138" y1="36" x2="154" y2="30" stroke="var(--accent)" stroke-width="1.2" stroke-linecap="round" opacity="0.55"/>
    <line x1="142" y1="56" x2="168" y2="54" stroke="var(--accent)" stroke-width="1.2" stroke-linecap="round" opacity="0.7"/>
    <line x1="138" y1="74" x2="158" y2="82" stroke="var(--accent)" stroke-width="1.2" stroke-linecap="round" opacity="0.45"/>
    <circle cx="158" cy="28" r="3" fill="var(--accent)"/>
    <circle cx="174" cy="40" r="2.3" fill="currentColor" opacity="0.75"/>
    <circle cx="174" cy="54" r="3.4" fill="var(--accent)"/>
    <circle cx="192" cy="46" r="2.2" fill="var(--accent)" opacity="0.8"/>
    <circle cx="164" cy="70" r="2.6" fill="currentColor" opacity="0.65"/>
    <circle cx="186" cy="68" r="2.8" fill="var(--accent)" opacity="0.9"/>
    <circle cx="162" cy="84" r="2.2" fill="var(--accent)" opacity="0.6"/>
    <circle cx="204" cy="58" r="2" fill="currentColor" opacity="0.45"/>
    <circle cx="212" cy="36" r="1.8" fill="var(--accent)" opacity="0.55"/>
    <circle cx="206" cy="79" r="1.8" fill="currentColor" opacity="0.35"/>
  </g>
</svg>"#
            }
            DemoId::CurveLab => {
                r#"<svg class="pg-svg pg-svg-curve" viewBox="0 0 280 112" fill="none" xmlns="http://www.w3.org/2000/svg">
  <g stroke="currentColor" stroke-opacity="0.14" stroke-width="1">
    <line x1="36" y1="22" x2="244" y2="22"/>
    <line x1="36" y1="56" x2="244" y2="56"/>
    <line x1="36" y1="90" x2="244" y2="90"/>
    <line x1="36" y1="22" x2="36" y2="90"/>
    <line x1="140" y1="22" x2="140" y2="90"/>
    <line x1="244" y1="22" x2="244" y2="90"/>
  </g>
  <line x1="36" y1="90" x2="244" y2="22" stroke="currentColor" stroke-opacity="0.22" stroke-width="1" stroke-dasharray="3 4"/>
  <g class="pg-v-handles">
    <line x1="36" y1="90" x2="88" y2="20" stroke="currentColor" stroke-opacity="0.4" stroke-width="1"/>
    <line x1="244" y1="22" x2="188" y2="22" stroke="currentColor" stroke-opacity="0.4" stroke-width="1"/>
    <circle cx="88" cy="20" r="3.2" fill="var(--surface)" stroke="currentColor" stroke-opacity="0.7" stroke-width="1.4"/>
    <circle cx="188" cy="22" r="3.2" fill="var(--surface)" stroke="currentColor" stroke-opacity="0.7" stroke-width="1.4"/>
  </g>
  <path class="pg-v-path" d="M 36 90 C 66 90, 74 14, 128 24 C 166 31, 192 18, 244 22" stroke="var(--accent)" stroke-width="2.4" stroke-linecap="round"/>
  <circle cx="36" cy="90" r="3.5" fill="currentColor"/>
  <circle cx="244" cy="22" r="3.5" fill="currentColor"/>
  <circle class="pg-v-dot" cx="116" cy="22" r="4.5" fill="var(--accent)"/>
  <circle class="pg-v-dot" cx="116" cy="22" r="9" stroke="var(--accent)" stroke-opacity="0.35" stroke-width="1.2"/>
</svg>"#
            }
            DemoId::VerletMesh => {
                r#"<svg class="pg-svg pg-svg-mesh" viewBox="0 0 280 112" fill="none" xmlns="http://www.w3.org/2000/svg">
  <g stroke="currentColor" stroke-opacity="0.32" stroke-width="1.2" stroke-linecap="round">
    <path d="M 52 20 Q 96 26 140 20 Q 184 26 228 20"/>
    <path d="M 55 44 Q 98 54 142 49 Q 186 52 225 43"/>
    <path d="M 60 69 Q 102 84 148 79 Q 188 76 222 67"/>
    <path d="M 66 93 Q 106 105 154 98 Q 190 95 220 90"/>
    <path d="M 52 20 Q 56 56 66 93"/>
    <path d="M 96 23 Q 100 62 108 100"/>
    <path d="M 140 20 Q 146 60 154 98"/>
    <path d="M 184 23 Q 187 58 190 95"/>
    <path d="M 228 20 Q 224 55 220 90"/>
  </g>
  <g class="pg-v-tension" stroke="var(--accent)" stroke-width="1.8" stroke-linecap="round">
    <path d="M 100 52 Q 124 52 142 49 Q 165 51 186 50" opacity="0.85"/>
    <path d="M 104 80 Q 128 82 148 79 Q 168 78 188 75"/>
    <path d="M 140 20 Q 145 55 154 98" opacity="0.9"/>
    <path d="M 96 23 Q 100 58 106 86" opacity="0.6"/>
  </g>
  <g fill="var(--accent)">
    <circle cx="52" cy="20" r="3.4"/>
    <circle cx="140" cy="20" r="3.4"/>
    <circle cx="228" cy="20" r="3.4"/>
  </g>
  <circle class="pg-v-grab" cx="148" cy="79" r="3.2" fill="var(--accent)"/>
  <circle class="pg-v-grab" cx="148" cy="79" r="8" stroke="var(--accent)" stroke-opacity="0.35" stroke-width="1.2"/>
</svg>"#
            }
            DemoId::BoidsSwarm => {
                r#"<svg class="pg-svg pg-svg-boids" viewBox="0 0 280 112" fill="none" xmlns="http://www.w3.org/2000/svg">
  <circle cx="192" cy="56" r="24" stroke="var(--accent)" stroke-opacity="0.28" stroke-width="1.2" stroke-dasharray="3 4"/>
  <circle cx="192" cy="56" r="3" fill="var(--accent)" opacity="0.8"/>
  <g class="pg-v-flock-back" fill="currentColor">
    <polygon points="58,64 46,60 49,68" opacity="0.35"/>
    <polygon points="74,46 62,43 65,51" opacity="0.45"/>
    <polygon points="84,74 72,71 75,79" opacity="0.4"/>
    <polygon points="104,36 92,35 96,43" opacity="0.55"/>
    <polygon points="108,60 95,57 98,65" opacity="0.65"/>
    <polygon points="122,82 110,79 113,87" opacity="0.5"/>
    <polygon points="134,44 121,42 124,50" opacity="0.7"/>
    <polygon points="142,68 129,65 132,73" opacity="0.72"/>
    <polygon points="230,38 220,30 218,38" opacity="0.55"/>
    <polygon points="236,68 225,74 227,66" opacity="0.5"/>
  </g>
  <g class="pg-v-flock-lead" fill="var(--accent)">
    <polygon points="164,34 151,33 155,41" opacity="0.85"/>
    <polygon points="170,54 156,50 159,59"/>
    <polygon points="168,74 155,72 159,80" opacity="0.9"/>
    <polygon points="200,32 187,29 190,37" opacity="0.92"/>
    <polygon points="214,50 202,44 203,53"/>
    <polygon points="204,78 192,77 196,85" opacity="0.85"/>
  </g>
</svg>"#
            }
            DemoId::ThemeStudio => {
                r##"<svg class="pg-svg pg-svg-theme" viewBox="0 0 280 112" fill="none" xmlns="http://www.w3.org/2000/svg">
  <rect x="28" y="20" width="42" height="72" rx="8" fill="#141418" stroke="currentColor" stroke-opacity="0.24" stroke-width="1.2"/>
  <rect x="35" y="28" width="28" height="10" rx="3" fill="#f43f5e"/>
  <rect x="35" y="44" width="28" height="4" rx="2" fill="currentColor" opacity="0.5"/>
  <rect x="35" y="53" width="20" height="4" rx="2" fill="currentColor" opacity="0.28"/>

  <rect x="78" y="20" width="42" height="72" rx="8" fill="#121722" stroke="currentColor" stroke-opacity="0.24" stroke-width="1.2"/>
  <rect x="85" y="28" width="28" height="10" rx="3" fill="#60a5fa"/>
  <rect x="85" y="44" width="28" height="4" rx="2" fill="currentColor" opacity="0.5"/>
  <rect x="85" y="53" width="20" height="4" rx="2" fill="currentColor" opacity="0.28"/>

  <rect x="128" y="20" width="42" height="72" rx="8" fill="#111b17" stroke="currentColor" stroke-opacity="0.24" stroke-width="1.2"/>
  <rect x="135" y="28" width="28" height="10" rx="3" fill="#34d399"/>
  <rect x="135" y="44" width="28" height="4" rx="2" fill="currentColor" opacity="0.5"/>
  <rect x="135" y="53" width="20" height="4" rx="2" fill="currentColor" opacity="0.28"/>

  <rect x="178" y="20" width="74" height="72" rx="8" fill="var(--surface)" stroke="var(--accent)" stroke-width="1.4"/>
  <circle cx="198" cy="44" r="10" fill="var(--accent)"/>
  <circle cx="220" cy="44" r="10" fill="currentColor" opacity="0.2"/>
  <rect x="188" y="64" width="54" height="5" rx="2.5" fill="currentColor" opacity="0.55"/>
  <rect x="188" y="75" width="36" height="5" rx="2.5" fill="var(--accent)" opacity="0.8"/>
</svg>"##
            }
        }
    }
}

#[derive(Clone)]
pub struct DemoControlState {
    pub running: bool,
    pub pointer_x: f64,
    pub pointer_y: f64,
    pub pointer_down: bool,
    pub pointer_active: bool,
    // Demo 1: Kinetic Type
    pub word: String,
    pub word_dirty: bool,
    pub spring_snappy: bool,
    pub blast_seq: u32,
    // Demo 2: Curve Lab
    pub curve_preset: u8, // 0=Expo Out, 1=Whip Snap, 2=Elastic Spring, 3=Heavy Bounce
    pub replay_seq: u32,
    // Demo 3: Verlet Mesh
    pub pin_corners_only: bool,
    pub wind_on: bool,
    pub reset_seq: u32,
    // Demo 4: Boids Swarm
    pub repel_mode: bool,
    pub scatter_seq: u32,
}

impl Default for DemoControlState {
    fn default() -> Self {
        Self {
            running: true,
            pointer_x: -9999.0,
            pointer_y: -9999.0,
            pointer_down: false,
            pointer_active: false,
            word: "SUWS".to_string(),
            word_dirty: false,
            spring_snappy: true,
            blast_seq: 0,
            curve_preset: 0,
            replay_seq: 0,
            pin_corners_only: false,
            wind_on: false,
            reset_seq: 0,
            repel_mode: false,
            scatter_seq: 0,
        }
    }
}

fn is_dark_theme() -> bool {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .and_then(|el| el.get_attribute("data-theme"))
        .is_none_or(|t| t != "light")
}

fn active_palette_spec() -> &'static crate::data::ThemePaletteSpec {
    let id = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .and_then(|el| el.get_attribute("data-palette"))
        .unwrap_or_default();
    palette_by_id(&id)
}

fn active_custom_accent() -> Option<String> {
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .and_then(|el| el.get_attribute("data-custom-accent"))
        .filter(|v| !v.is_empty())
}

fn palette(dark: bool) -> (String, &'static str, String, &'static str) {
    let spec = active_palette_spec();
    let accent = active_custom_accent().unwrap_or_else(|| {
        if dark {
            spec.dark_accent.to_string()
        } else {
            spec.light_accent.to_string()
        }
    });
    if dark {
        (
            spec.dark_bg.to_string(),
            "#f2f2f5",
            accent,
            "rgba(255,255,255,0.12)",
        )
    } else {
        (
            spec.light_bg.to_string(),
            "#141416",
            accent,
            "rgba(15,15,18,0.12)",
        )
    }
}

fn mix_ink_pink(t: f64, dark: bool) -> String {
    let t = t.clamp(0.0, 1.0);
    let (r0, g0, b0) = if dark {
        (242.0, 242.0, 245.0)
    } else {
        (20.0, 20.0, 22.0)
    };
    let spec = active_palette_spec();
    let (r1, g1, b1) = active_custom_accent()
        .and_then(|hex| parse_hex_rgb(&hex))
        .map(|(r, g, b)| (f64::from(r), f64::from(g), f64::from(b)))
        .unwrap_or_else(|| {
            let (r, g, b) = if dark {
                spec.dark_accent_rgb
            } else {
                spec.light_accent_rgb
            };
            (f64::from(r), f64::from(g), f64::from(b))
        });
    let r = (r0 + (r1 - r0) * t).round() as u8;
    let g = (g0 + (g1 - g0) * t).round() as u8;
    let b = (b0 + (b1 - b0) * t).round() as u8;
    format!("rgb({r},{g},{b})")
}

// ==================== DEMO 1: KINETIC TYPE ====================
struct TypeParticle {
    x: f64,
    y: f64,
    tx: f64,
    ty: f64,
    vx: f64,
    vy: f64,
    size: f64,
}

fn sample_word_particles(word: &str, w: f64, h: f64) -> Vec<TypeParticle> {
    let mut out = Vec::new();
    let Some(doc) = web_sys::window().and_then(|win| win.document()) else {
        return out;
    };
    let Ok(el) = doc.create_element("canvas") else {
        return out;
    };
    let Ok(off) = el.dyn_into::<HtmlCanvasElement>() else {
        return out;
    };

    let cw = w.clamp(320.0, 1200.0) as u32;
    let ch = h.clamp(240.0, 720.0) as u32;
    off.set_width(cw);
    off.set_height(ch);
    let Ok(Some(ctx_obj)) = off.get_context("2d") else {
        return out;
    };
    let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else {
        return out;
    };

    let clean = if word.trim().is_empty() {
        "SUWS"
    } else {
        word.trim()
    };
    let len = clean.chars().count().max(1) as f64;
    let font_px = ((f64::from(cw) * 0.82) / (len * 0.62))
        .min(f64::from(ch) * 0.56)
        .clamp(64.0, 280.0);

    ctx.clear_rect(0.0, 0.0, f64::from(cw), f64::from(ch));
    ctx.set_fill_style_str("#ffffff");
    ctx.set_font(&format!("800 {font_px:.0}px SUSE, sans-serif"));
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");
    let _ = ctx.fill_text(
        &clean.to_uppercase(),
        f64::from(cw) * 0.5,
        f64::from(ch) * 0.5,
    );

    let Ok(img) = ctx.get_image_data(0.0, 0.0, f64::from(cw), f64::from(ch)) else {
        return out;
    };
    let data = img.data();
    let step = if cw < 520 {
        5
    } else if cw > 900 {
        8
    } else {
        7
    };
    let ox = (w - f64::from(cw)) * 0.5;
    let oy = (h - f64::from(ch)) * 0.5;

    let mut y = 0usize;
    while y < ch as usize {
        let mut x = 0usize;
        while x < cw as usize {
            let idx = (y * cw as usize + x) * 4 + 3;
            if idx < data.len() && data[idx] > 120 {
                let tx = ox + x as f64;
                let ty = oy + y as f64;
                let seed = (x.wrapping_mul(73_856_093) ^ y.wrapping_mul(19_349_663)) as f64;
                let angle = (seed % 628.0) * 0.01;
                out.push(TypeParticle {
                    x: tx + angle.cos() * 48.0,
                    y: ty + angle.sin() * 48.0,
                    tx,
                    ty,
                    vx: 0.0,
                    vy: 0.0,
                    size: if cw > 900 { 2.6 } else { 2.2 },
                });
            }
            x += step;
        }
        y += step;
    }
    out
}

// ==================== DEMO 2: CURVE LAB ====================
fn eval_curve(preset: u8, t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    match preset {
        // 0: Expo Out
        0 => {
            if t >= 1.0 {
                1.0
            } else {
                1.0 - 2.0_f64.powf(-10.0 * t)
            }
        }
        // 1: Whip Snap (cubic overshoot)
        1 => {
            let c1 = 1.85;
            let c3 = c1 + 1.0;
            1.0 + c3 * (t - 1.0).powi(3) + c1 * (t - 1.0).powi(2)
        }
        // 2: Elastic Spring
        2 => {
            if t <= 0.0 {
                0.0
            } else if t >= 1.0 {
                1.0
            } else {
                1.0 - (-7.5 * t).exp() * (t * 21.0).cos()
            }
        }
        // 3: Heavy Bounce
        _ => {
            let n1 = 7.5625;
            let d1 = 2.75;
            if t < 1.0 / d1 {
                n1 * t * t
            } else if t < 2.0 / d1 {
                let u = t - 1.5 / d1;
                n1 * u * u + 0.75
            } else if t < 2.5 / d1 {
                let u = t - 2.25 / d1;
                n1 * u * u + 0.9375
            } else {
                let u = t - 2.625 / d1;
                n1 * u * u + 0.984_375
            }
        }
    }
}

fn preset_meta(preset: u8) -> (&'static str, &'static str) {
    match preset {
        0 => ("EXPO OUT", "1 - 2^(-10t) · Magnetic zero-overshoot stop"),
        1 => (
            "WHIP SNAP",
            "cubic-bezier(0.16, 1.18, 0.3, 1) · Tactile punch",
        ),
        2 => (
            "ELASTIC SPRING",
            "1 - e^(-7.5t)·cos(21t) · Underdamped harmonic",
        ),
        _ => (
            "HEAVY BOUNCE",
            "Piecewise parabolic impact · Physical weight",
        ),
    }
}

// ==================== DEMO 3: VERLET MESH ====================
struct VerletNode {
    x: f64,
    y: f64,
    ox: f64,
    oy: f64,
    pinned: bool,
}

struct VerletStick {
    a: usize,
    b: usize,
    len: f64,
}

fn build_verlet_mesh(w: f64, h: f64, corners_only: bool) -> (Vec<VerletNode>, Vec<VerletStick>) {
    let portrait = w < h || w < 640.0;
    let (cols, rows) = if portrait {
        (14usize, 18usize)
    } else {
        (26usize, 15usize)
    };
    let mesh_w = if portrait {
        (w * 0.84).min(420.0)
    } else {
        (w * 0.74).min(920.0)
    };
    let mesh_h = if portrait {
        (h * 0.50).min(440.0)
    } else {
        (h * 0.56).min(460.0)
    };
    let dx = mesh_w / (cols - 1) as f64;
    let dy = mesh_h / (rows - 1) as f64;
    let start_x = (w - mesh_w) * 0.5;
    let start_y = if portrait {
        (h - mesh_h) * 0.42
    } else {
        (h - mesh_h) * 0.44
    };

    let mut nodes = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        for c in 0..cols {
            let x = start_x + c as f64 * dx;
            let y = start_y + r as f64 * dy;
            let pinned = if r == 0 {
                if corners_only {
                    c == 0 || c == cols - 1 || c == cols / 2
                } else if portrait {
                    c % 3 == 0 || c == cols - 1
                } else {
                    c % 5 == 0 || c == cols - 1
                }
            } else {
                false
            };
            nodes.push(VerletNode {
                x,
                y,
                ox: x,
                oy: y,
                pinned,
            });
        }
    }

    let mut sticks = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let i = r * cols + c;
            if c + 1 < cols {
                sticks.push(VerletStick {
                    a: i,
                    b: i + 1,
                    len: dx,
                });
            }
            if r + 1 < rows {
                sticks.push(VerletStick {
                    a: i,
                    b: i + cols,
                    len: dy,
                });
            }
        }
    }
    (nodes, sticks)
}

// ==================== DEMO 4: BOIDS SWARM ====================
struct Boid {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    heat: f64,
}

fn build_boids(w: f64, h: f64) -> Vec<Boid> {
    let count = if w < 640.0 { 150usize } else { 240usize };
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let f = i as f64;
        let rx = ((f * 12.9898).sin() * 43758.5453).fract().abs();
        let ry = ((f * 78.233).sin() * 24634.6345).fract().abs();
        let angle = (i as f64 / count as f64) * std::f64::consts::TAU;
        out.push(Boid {
            x: w * 0.1 + rx * w * 0.8,
            y: h * 0.12 + ry * h * 0.76,
            vx: angle.cos() * 2.6,
            vy: angle.sin() * 2.6,
            heat: 0.0,
        });
    }
    out
}

// ==================== RUNNER ====================
pub fn start_demo_loop(demo: DemoId, state: Rc<RefCell<DemoControlState>>) {
    if demo == DemoId::ThemeStudio {
        return;
    }
    let Some(win) = web_sys::window() else { return };
    let Some(doc) = win.document() else { return };
    let Some(canvas_el) = doc.get_element_by_id("demoCanvas") else {
        return;
    };
    let Ok(canvas) = canvas_el.dyn_into::<HtmlCanvasElement>() else {
        return;
    };
    let Ok(Some(ctx_obj)) = canvas.get_context("2d") else {
        return;
    };
    let Ok(ctx) = ctx_obj.dyn_into::<CanvasRenderingContext2d>() else {
        return;
    };

    let size_canvas =
        |win: &Window, canvas: &HtmlCanvasElement, ctx: &CanvasRenderingContext2d| -> (f64, f64) {
            let dpr = win.device_pixel_ratio().min(2.0);
            let w = win
                .inner_width()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(1280.0);
            let h = win
                .inner_height()
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(800.0);
            let pw = (w * dpr).max(1.0) as u32;
            let ph = (h * dpr).max(1.0) as u32;
            if canvas.width() != pw || canvas.height() != ph {
                canvas.set_width(pw);
                canvas.set_height(ph);
            }
            let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
            (w, h)
        };

    let (w0, h0) = size_canvas(&win, &canvas, &ctx);

    // Pointer listeners scoped to #demoCanvas
    {
        let st = state.clone();
        let on_move = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
            let mut s = st.borrow_mut();
            s.pointer_x = f64::from(e.client_x());
            s.pointer_y = f64::from(e.client_y());
            s.pointer_active = true;
        });
        let _ = canvas
            .add_event_listener_with_callback("pointermove", on_move.as_ref().unchecked_ref());
        on_move.forget();
    }
    {
        let st = state.clone();
        let on_down = Closure::<dyn FnMut(PointerEvent)>::new(move |e: PointerEvent| {
            let mut s = st.borrow_mut();
            s.pointer_x = f64::from(e.client_x());
            s.pointer_y = f64::from(e.client_y());
            s.pointer_down = true;
            s.pointer_active = true;
            match demo {
                DemoId::KineticType => s.blast_seq = s.blast_seq.wrapping_add(1),
                DemoId::CurveLab => s.replay_seq = s.replay_seq.wrapping_add(1),
                DemoId::BoidsSwarm => s.scatter_seq = s.scatter_seq.wrapping_add(1),
                DemoId::VerletMesh | DemoId::ThemeStudio => {}
            }
        });
        let _ = canvas
            .add_event_listener_with_callback("pointerdown", on_down.as_ref().unchecked_ref());
        on_down.forget();
    }
    {
        let st = state.clone();
        let on_up = Closure::<dyn FnMut(MouseEvent)>::new(move |_e: MouseEvent| {
            st.borrow_mut().pointer_down = false;
        });
        let _ = win.add_event_listener_with_callback("pointerup", on_up.as_ref().unchecked_ref());
        on_up.forget();
    }
    {
        let st = state.clone();
        let on_leave = Closure::<dyn FnMut()>::new(move || {
            let mut s = st.borrow_mut();
            s.pointer_active = false;
            s.pointer_down = false;
        });
        let _ = canvas
            .add_event_listener_with_callback("pointerleave", on_leave.as_ref().unchecked_ref());
        on_leave.forget();
    }

    // Per-demo persistent simulation state
    let mut particles = if demo == DemoId::KineticType {
        sample_word_particles(&state.borrow().word, w0, h0)
    } else {
        Vec::new()
    };
    let mut last_blast = state.borrow().blast_seq;

    let mut cycle_start_ms = win.performance().map_or(0.0, |p| p.now());
    let mut last_replay = state.borrow().replay_seq;
    let mut last_preset = state.borrow().curve_preset;

    let (mut nodes, mut sticks) = if demo == DemoId::VerletMesh {
        build_verlet_mesh(w0, h0, state.borrow().pin_corners_only)
    } else {
        (Vec::new(), Vec::new())
    };
    let mut last_reset = state.borrow().reset_seq;
    let mut last_pins = state.borrow().pin_corners_only;
    let mut grabbed_node: Option<usize> = None;

    let mut boids = if demo == DemoId::BoidsSwarm {
        build_boids(w0, h0)
    } else {
        Vec::new()
    };
    let mut last_scatter = state.borrow().scatter_seq;
    let mut last_w = w0;
    let mut last_h = h0;

    type RafCallback = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;
    let raf_cell: RafCallback = Rc::new(RefCell::new(None));
    let raf_init = raf_cell.clone();

    let win_raf = win.clone();
    *raf_init.borrow_mut() = Some(Closure::new(move |now_ms: f64| {
        if !state.borrow().running {
            return;
        }
        let (w, h) = size_canvas(&win_raf, &canvas, &ctx);
        let dark = is_dark_theme();
        let (bg_s, ink, accent_s, muted) = palette(dark);
        let bg = bg_s.as_str();
        let accent = accent_s.as_str();

        ctx.set_fill_style_str(bg);
        ctx.fill_rect(0.0, 0.0, w, h);

        let snap = state.borrow().clone();
        let resized = (w - last_w).abs() > 2.0 || (h - last_h).abs() > 2.0;
        if resized {
            last_w = w;
            last_h = h;
        }

        match demo {
            DemoId::KineticType => {
                if resized || snap.word_dirty {
                    particles = sample_word_particles(&snap.word, w, h);
                    state.borrow_mut().word_dirty = false;
                }
                if snap.blast_seq != last_blast {
                    last_blast = snap.blast_seq;
                    let bx = if snap.pointer_active {
                        snap.pointer_x
                    } else {
                        w * 0.5
                    };
                    let by = if snap.pointer_active {
                        snap.pointer_y
                    } else {
                        h * 0.5
                    };
                    for p in &mut particles {
                        let dx = p.x - bx;
                        let dy = p.y - by;
                        let dist = dx.hypot(dy).max(16.0);
                        let force = (4200.0 / dist).min(38.0);
                        p.vx += (dx / dist) * force;
                        p.vy += (dy / dist) * force;
                    }
                }

                let (k, damp) = if snap.spring_snappy {
                    (0.11, 0.78)
                } else {
                    (0.045, 0.88)
                };
                for p in &mut particles {
                    p.vx += (p.tx - p.x) * k;
                    p.vy += (p.ty - p.y) * k;

                    if snap.pointer_active {
                        let dx = p.x - snap.pointer_x;
                        let dy = p.y - snap.pointer_y;
                        let dist = dx.hypot(dy);
                        if dist < 135.0 && dist > 0.1 {
                            let push = (1.0 - dist / 135.0).powi(2) * 14.0;
                            p.vx += (dx / dist) * push;
                            p.vy += (dy / dist) * push;
                        }
                    }

                    p.vx *= damp;
                    p.vy *= damp;
                    p.x += p.vx;
                    p.y += p.vy;

                    let disp = (p.x - p.tx).hypot(p.y - p.ty);
                    let heat = (disp / 44.0).min(1.0);
                    ctx.set_fill_style_str(&mix_ink_pink(heat, dark));
                    ctx.begin_path();
                    let _ = ctx.arc(p.x, p.y, p.size + heat * 1.4, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                }
            }

            DemoId::CurveLab => {
                if snap.replay_seq != last_replay || snap.curve_preset != last_preset {
                    last_replay = snap.replay_seq;
                    last_preset = snap.curve_preset;
                    cycle_start_ms = now_ms;
                }
                let elapsed = (now_ms - cycle_start_ms) % 2200.0;
                let t = (elapsed / 1200.0).min(1.0);
                let v = eval_curve(snap.curve_preset, t);

                let portrait = w < 680.0 || w < h * 0.85;
                let (
                    pad_x,
                    top_y,
                    box_h,
                    graph_w,
                    stage_x,
                    stage_w,
                    track_y,
                    text_y,
                    mask_h,
                    font_sz,
                    sq_half,
                ) = if portrait {
                    let px = (w * 0.08).clamp(22.0, 38.0);
                    let gw = (w - px * 2.0).max(200.0);
                    let ty = 138.0_f64.max(h * 0.175);
                    let bh = (h * 0.25).clamp(160.0, 215.0);
                    let tr_y = ty + bh + 82.0;
                    let tx_y = tr_y + 72.0;
                    (px, ty, bh, gw, px, gw, tr_y, tx_y, 58.0, 36.0, 16.0)
                } else {
                    let px = (w * 0.09).max(56.0);
                    let ty = (h * 0.22).max(115.0);
                    let bh = (h * 0.52).clamp(240.0, 420.0);
                    let gw = ((w - px * 2.0) * 0.44).clamp(220.0, 440.0);
                    let sx = px + gw + (w * 0.06).max(36.0);
                    let sw = (w - sx - px).max(220.0);
                    (
                        px,
                        ty,
                        bh,
                        gw,
                        sx,
                        sw,
                        ty + bh * 0.22,
                        ty + bh * 0.62,
                        68.0,
                        54.0,
                        22.0,
                    )
                };

                // Graph frame + grid
                ctx.set_stroke_style_str(muted);
                ctx.set_line_width(1.0);
                for i in 0..=4 {
                    let gx = pad_x + graph_w * (f64::from(i) / 4.0);
                    let gy = top_y + box_h * (f64::from(i) / 4.0);
                    ctx.begin_path();
                    ctx.move_to(gx, top_y);
                    ctx.line_to(gx, top_y + box_h);
                    ctx.stroke();
                    ctx.begin_path();
                    ctx.move_to(pad_x, gy);
                    ctx.line_to(pad_x + graph_w, gy);
                    ctx.stroke();
                }

                // Compute vertical bounds so overshoot curves (Whip Snap, Spring) stay inside the grid
                let (mut y_min, mut y_max) = (0.0_f64, 1.0_f64);
                for i in 0..=100 {
                    let fv = eval_curve(snap.curve_preset, f64::from(i) / 100.0);
                    y_min = y_min.min(fv);
                    y_max = y_max.max(fv);
                }
                let y_span = (y_max - y_min).max(1.0);
                let map_y = |fv: f64| -> f64 { top_y + box_h - ((fv - y_min) / y_span) * box_h };

                // Plot full easing curve
                ctx.set_stroke_style_str(accent);
                ctx.set_line_width(2.5);
                ctx.begin_path();
                for i in 0..=100 {
                    let ft = f64::from(i) / 100.0;
                    let fv = eval_curve(snap.curve_preset, ft);
                    let px = pad_x + ft * graph_w;
                    let py = map_y(fv);
                    if i == 0 {
                        ctx.move_to(px, py);
                    } else {
                        ctx.line_to(px, py);
                    }
                }
                ctx.stroke();

                // Active playhead dot on curve
                let head_x = pad_x + t * graph_w;
                let head_y = map_y(v);
                ctx.set_fill_style_str(ink);
                ctx.begin_path();
                let _ = ctx.arc(head_x, head_y, 6.0, 0.0, std::f64::consts::TAU);
                ctx.fill();

                // Preset title & math formula below graph
                let (pname, pformula) = preset_meta(snap.curve_preset);
                ctx.set_fill_style_str(ink);
                ctx.set_font("700 13px 'JetBrains Mono', monospace");
                ctx.set_text_align("left");
                ctx.set_text_baseline("top");
                let _ = ctx.fill_text(pname, pad_x, top_y + box_h + 16.0);
                ctx.set_fill_style_str(if dark { "#7c7c88" } else { "#6e6e77" });
                ctx.set_font("400 11px 'JetBrains Mono', monospace");
                let _ = ctx.fill_text(pformula, pad_x, top_y + box_h + 36.0);

                // Stage 1: Puck track with onion-skin ghost trails
                ctx.set_stroke_style_str(muted);
                ctx.set_line_width(1.5);
                ctx.begin_path();
                ctx.move_to(stage_x + 18.0, track_y);
                ctx.line_to(stage_x + stage_w - 18.0, track_y);
                ctx.stroke();

                let puck_r = if portrait { 12.0 } else { 15.0 };
                for ghost in (1..=6).rev() {
                    let gt = (t - f64::from(ghost) * 0.032).max(0.0);
                    let gv = eval_curve(snap.curve_preset, gt);
                    let gx = stage_x + 18.0 + gv * (stage_w - 36.0);
                    ctx.set_global_alpha(0.08 * f64::from(7 - ghost));
                    ctx.set_fill_style_str(accent);
                    ctx.begin_path();
                    let _ = ctx.arc(gx, track_y, puck_r - 1.0, 0.0, std::f64::consts::TAU);
                    ctx.fill();
                }
                ctx.set_global_alpha(1.0);
                let puck_x = stage_x + 18.0 + v * (stage_w - 36.0);
                ctx.set_fill_style_str(accent);
                ctx.begin_path();
                let _ = ctx.arc(puck_x, track_y, puck_r, 0.0, std::f64::consts::TAU);
                ctx.fill();

                // Stage 2: Mask-sliced kinetic word driven by exact same curve
                ctx.save();
                ctx.begin_path();
                ctx.rect(stage_x, text_y - mask_h * 0.5, stage_w, mask_h);
                ctx.clip();
                ctx.set_fill_style_str(ink);
                ctx.set_font(&format!("800 {font_sz:.0}px SUSE, sans-serif"));
                ctx.set_text_align("left");
                ctx.set_text_baseline("middle");
                let offset_y = (1.0 - v) * (mask_h + 10.0);
                let _ = ctx.fill_text("MOTION", stage_x, text_y + offset_y);
                ctx.restore();

                // Baseline hairline under kinetic word
                ctx.set_stroke_style_str(muted);
                ctx.begin_path();
                ctx.move_to(stage_x, text_y + mask_h * 0.5);
                ctx.line_to(stage_x + stage_w, text_y + mask_h * 0.5);
                ctx.stroke();

                // Stage 3: Rotating + scaling indicator square
                let sq_x = stage_x + stage_w - (sq_half + 12.0);
                let sq_y = text_y;
                ctx.save();
                let _ = ctx.translate(sq_x, sq_y);
                let _ = ctx.rotate(v * std::f64::consts::FRAC_PI_2);
                let sc = 0.55 + v * 0.45;
                let _ = ctx.scale(sc, sc);
                ctx.set_stroke_style_str(accent);
                ctx.set_line_width(2.5);
                ctx.stroke_rect(-sq_half, -sq_half, sq_half * 2.0, sq_half * 2.0);
                ctx.restore();
            }

            DemoId::VerletMesh => {
                if resized || snap.reset_seq != last_reset || snap.pin_corners_only != last_pins {
                    last_reset = snap.reset_seq;
                    last_pins = snap.pin_corners_only;
                    let (n, s) = build_verlet_mesh(w, h, snap.pin_corners_only);
                    nodes = n;
                    sticks = s;
                    grabbed_node = None;
                }

                if snap.pointer_down {
                    if grabbed_node.is_none() {
                        let mut best = None;
                        let mut best_d = 75.0_f64;
                        for (i, n) in nodes.iter().enumerate() {
                            if n.pinned {
                                continue;
                            }
                            let d = (n.x - snap.pointer_x).hypot(n.y - snap.pointer_y);
                            if d < best_d {
                                best_d = d;
                                best = Some(i);
                            }
                        }
                        grabbed_node = best;
                    }
                } else {
                    grabbed_node = None;
                }

                let wind_f = if snap.wind_on {
                    (now_ms * 0.0022).sin() * 0.35 + 0.35
                } else {
                    0.0
                };

                for (i, n) in nodes.iter_mut().enumerate() {
                    if n.pinned {
                        continue;
                    }
                    if grabbed_node == Some(i) {
                        n.ox = n.x;
                        n.oy = n.y;
                        n.x = snap.pointer_x;
                        n.y = snap.pointer_y;
                        continue;
                    }
                    let vx = (n.x - n.ox) * 0.985;
                    let vy = (n.y - n.oy) * 0.985;
                    n.ox = n.x;
                    n.oy = n.y;
                    n.x += vx + wind_f;
                    n.y += vy + 0.38;

                    if snap.pointer_active && !snap.pointer_down {
                        let dx = n.x - snap.pointer_x;
                        let dy = n.y - snap.pointer_y;
                        let dist = dx.hypot(dy);
                        if dist < 82.0 && dist > 0.1 {
                            let push = (1.0 - dist / 82.0) * 1.4;
                            n.x += (dx / dist) * push;
                            n.y += (dy / dist) * push;
                        }
                    }

                    n.x = n.x.clamp(24.0, w - 24.0);
                    n.y = n.y.clamp(24.0, h - 24.0);
                }

                for _ in 0..5 {
                    for st in &sticks {
                        let (ax, ay, ap) = (nodes[st.a].x, nodes[st.a].y, nodes[st.a].pinned);
                        let (bx, by, bp) = (nodes[st.b].x, nodes[st.b].y, nodes[st.b].pinned);
                        let dx = bx - ax;
                        let dy = by - ay;
                        let dist = dx.hypot(dy).max(0.0001);
                        let diff = (st.len - dist) / dist;
                        if !ap && !bp {
                            let ox = dx * diff * 0.5;
                            let oy = dy * diff * 0.5;
                            nodes[st.a].x -= ox;
                            nodes[st.a].y -= oy;
                            nodes[st.b].x += ox;
                            nodes[st.b].y += oy;
                        } else if !ap {
                            nodes[st.a].x -= dx * diff;
                            nodes[st.a].y -= dy * diff;
                        } else if !bp {
                            nodes[st.b].x += dx * diff;
                            nodes[st.b].y += dy * diff;
                        }
                    }
                }

                ctx.set_line_width(1.3);
                for st in &sticks {
                    let a = &nodes[st.a];
                    let b = &nodes[st.b];
                    let dist = (b.x - a.x).hypot(b.y - a.y);
                    let stretch = ((dist - st.len).abs() / (st.len * 0.25)).min(1.0);
                    ctx.set_stroke_style_str(&mix_ink_pink(stretch, dark));
                    ctx.set_global_alpha(0.32 + stretch * 0.68);
                    ctx.begin_path();
                    ctx.move_to(a.x, a.y);
                    ctx.line_to(b.x, b.y);
                    ctx.stroke();
                }
                ctx.set_global_alpha(1.0);

                // Pinned anchor dots
                ctx.set_fill_style_str(accent);
                for n in &nodes {
                    if n.pinned {
                        ctx.begin_path();
                        let _ = ctx.arc(n.x, n.y, 3.2, 0.0, std::f64::consts::TAU);
                        ctx.fill();
                    }
                }
            }

            DemoId::BoidsSwarm => {
                if resized {
                    boids = build_boids(w, h);
                }
                if snap.scatter_seq != last_scatter {
                    last_scatter = snap.scatter_seq;
                    let sx = if snap.pointer_active {
                        snap.pointer_x
                    } else {
                        w * 0.5
                    };
                    let sy = if snap.pointer_active {
                        snap.pointer_y
                    } else {
                        h * 0.5
                    };
                    for b in &mut boids {
                        let dx = b.x - sx;
                        let dy = b.y - sy;
                        let dist = dx.hypot(dy).max(12.0);
                        b.vx += (dx / dist) * 7.5;
                        b.vy += (dy / dist) * 7.5;
                        b.heat = 1.0;
                    }
                }

                let len = boids.len();
                let mut acc_x = vec![0.0_f64; len];
                let mut acc_y = vec![0.0_f64; len];

                for i in 0..len {
                    let (mut sep_x, mut sep_y) = (0.0, 0.0);
                    let (mut ali_x, mut ali_y) = (0.0, 0.0);
                    let (mut coh_x, mut coh_y) = (0.0, 0.0);
                    let mut neighbors = 0.0;

                    for j in 0..len {
                        if i == j {
                            continue;
                        }
                        let dx = boids[j].x - boids[i].x;
                        let dy = boids[j].y - boids[i].y;
                        let d2 = dx * dx + dy * dy;
                        if d2 < 3600.0 && d2 > 0.01 {
                            let d = d2.sqrt();
                            if d < 24.0 {
                                sep_x -= dx / d;
                                sep_y -= dy / d;
                            }
                            ali_x += boids[j].vx;
                            ali_y += boids[j].vy;
                            coh_x += boids[j].x;
                            coh_y += boids[j].y;
                            neighbors += 1.0;
                        }
                    }

                    let mut ax = sep_x * 0.14;
                    let mut ay = sep_y * 0.14;
                    if neighbors > 0.0 {
                        ax += (ali_x / neighbors - boids[i].vx) * 0.04;
                        ay += (ali_y / neighbors - boids[i].vy) * 0.04;
                        ax += (coh_x / neighbors - boids[i].x) * 0.0025;
                        ay += (coh_y / neighbors - boids[i].y) * 0.0025;
                    }

                    // Gentle cursor attract/repel
                    if snap.pointer_active {
                        let dx = snap.pointer_x - boids[i].x;
                        let dy = snap.pointer_y - boids[i].y;
                        let d = dx.hypot(dy);
                        if d < 220.0 && d > 4.0 {
                            let sign = if snap.repel_mode || snap.pointer_down {
                                -1.0
                            } else {
                                1.0
                            };
                            let f = (1.0 - d / 220.0) * 0.34 * sign;
                            ax += (dx / d) * f;
                            ay += (dy / d) * f;
                            boids[i].heat = (boids[i].heat + 0.12).min(1.0);
                        }
                    }

                    // Soft edge turn
                    let margin = 72.0;
                    if boids[i].x < margin {
                        ax += 0.28;
                    }
                    if boids[i].x > w - margin {
                        ax -= 0.28;
                    }
                    if boids[i].y < margin {
                        ay += 0.28;
                    }
                    if boids[i].y > h - margin {
                        ay -= 0.28;
                    }

                    acc_x[i] = ax;
                    acc_y[i] = ay;
                }

                for i in 0..len {
                    let b = &mut boids[i];
                    b.vx += acc_x[i];
                    b.vy += acc_y[i];
                    let spd = b.vx.hypot(b.vy).clamp(1.6, 5.2);
                    let cur = b.vx.hypot(b.vy).max(0.001);
                    b.vx = (b.vx / cur) * spd;
                    b.vy = (b.vy / cur) * spd;
                    b.x += b.vx;
                    b.y += b.vy;
                    b.heat = (b.heat * 0.94).max(((spd - 3.0) / 2.2).clamp(0.0, 1.0));

                    let angle = b.vy.atan2(b.vx);
                    let ca = angle.cos();
                    let sa = angle.sin();
                    let tip_x = b.x + ca * 9.0;
                    let tip_y = b.y + sa * 9.0;
                    let l_x = b.x - ca * 5.0 - sa * 3.4;
                    let l_y = b.y - sa * 5.0 + ca * 3.4;
                    let r_x = b.x - ca * 5.0 + sa * 3.4;
                    let r_y = b.y - sa * 5.0 - ca * 3.4;

                    ctx.set_fill_style_str(&mix_ink_pink(b.heat, dark));
                    ctx.begin_path();
                    ctx.move_to(tip_x, tip_y);
                    ctx.line_to(l_x, l_y);
                    ctx.line_to(r_x, r_y);
                    ctx.close_path();
                    ctx.fill();
                }

                // Subtle cursor ring
                if snap.pointer_active {
                    ctx.set_stroke_style_str(if snap.repel_mode || snap.pointer_down {
                        accent
                    } else {
                        muted
                    });
                    ctx.set_line_width(1.0);
                    ctx.begin_path();
                    let _ = ctx.arc(
                        snap.pointer_x,
                        snap.pointer_y,
                        26.0,
                        0.0,
                        std::f64::consts::TAU,
                    );
                    ctx.stroke();
                }
            }
            DemoId::ThemeStudio => {}
        }

        if let Some(cb) = raf_cell.borrow().as_ref() {
            let _ = win_raf.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }));

    if let Some(cb) = raf_init.borrow().as_ref() {
        let _ = win.request_animation_frame(cb.as_ref().unchecked_ref());
    }
}
