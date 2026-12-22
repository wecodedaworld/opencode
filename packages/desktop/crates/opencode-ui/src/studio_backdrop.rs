//! Studio's animated backdrop: slow rain, thin streaks of light falling at three depths over a
//! faint blue haze. Drawn live by one GPU fragment shader, so it costs no
//! images, video, downloads or memory. Home shows it in full; a chat shows a quiet version.

use rune::{El, ElementShader, Live, el};

/// Where the field is shown, which sets how much of it shows.
#[derive(Clone, Copy)]
pub enum Look {
    /// The home page: a full sky behind the greeting.
    Home,
    /// Over a conversation: a see-through layer of fewer, dimmer stars and a haze kept to the
    /// edges, so text stays clear.
    Chat,
}

/// Blues in sRGB: the haze, its deeper shade, and the stars' tint.
const HAZE: [f32; 4] = [0.20, 0.36, 0.78, 1.0];
const DEEP: [f32; 4] = [0.08, 0.16, 0.44, 1.0];
const STAR: [f32; 4] = [0.70, 0.80, 1.00, 1.0];

const SHADER: &str = r#"
fn h21(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn h22(p: vec2<f32>) -> vec2<f32> {
    return fract(sin(vec2<f32>(dot(p, vec2<f32>(127.1, 311.7)), dot(p, vec2<f32>(269.5, 183.3)))) * 43758.5453);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = h21(i);
    let b = h21(i + vec2<f32>(1.0, 0.0));
    let c = h21(i + vec2<f32>(0.0, 1.0));
    let d = h21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p0: vec2<f32>) -> f32 {
    var p = p0;
    var amp = 0.5;
    var sum = 0.0;
    for (var i = 0; i < 4; i = i + 1) {
        sum = sum + amp * vnoise(p);
        p = p * 2.03 + vec2<f32>(1.7, 9.2);
        amp = amp * 0.5;
    }
    return sum;
}

@fragment
fn fs_main(in: RuneShaderIn) -> @location(0) vec4<f32> {
    let aspect = u_rune.size.x / max(u_rune.size.y, 1.0);
    let uv = vec2<f32>(in.uv.x * aspect, in.uv.y);
    let base = rune_linear_to_srgb(u_rune.params[0].rgb);
    let haze_c = u_rune.params[1].rgb;
    let deep_c = u_rune.params[2].rgb;
    let star_c = u_rune.params[3].rgb;
    let look = u_rune.params[4];
    let tune = u_rune.params[5];
    let dark = look.w > 0.5;
    let t = u_rune.params[6].x + look.y;
    // tune: x haze amount, y star brightness, z star density, w 1 keeps the haze to the edges.
    let neb = fbm(uv * 1.6 + vec2<f32>(t * 0.008, t * 0.005));
    let edge = mix(1.0, smoothstep(0.3, 0.0, in.uv.y) + smoothstep(0.7, 1.0, in.uv.y) * 0.6, tune.w);
    let corner = in.uv - vec2<f32>(0.85, 0.2);
    var light = deep_c * smoothstep(0.3, 0.8, neb) * 0.7 * tune.x * edge;
    light = light + haze_c * exp(-dot(corner, corner) / 0.18) * 0.35 * tune.x * edge;
    // Slow rain: thin streaks falling in three depths, the far ones finer, dimmer and slower.
    for (var layer = 0; layer < 3; layer = layer + 1) {
        let lf = f32(layer);
        let cols = (34.0 + lf * 26.0) * tune.z;
        let x = uv.x * cols;
        let cx = floor(x);
        let fx = fract(x) - 0.5;
        let r = h21(vec2<f32>(cx, lf * 13.0));
        let lit = step(0.45, h21(vec2<f32>(cx, lf * 13.0 + 7.0)));
        let reps = 1.0 + floor(r * 2.0);
        let speed = (0.045 + 0.035 * r) * (1.0 - lf * 0.25);
        let v = fract((in.uv.y - t * speed) * reps + r * 5.0);
        let len = 0.18;
        let streak = pow(clamp((v - (1.0 - len)) / len, 0.0, 1.0), 2.0);
        let width = smoothstep(0.07 * (1.0 - lf * 0.3), 0.0, abs(fx));
        light = light + mix(star_c, vec3<f32>(1.0), 0.4) * streak * width * lit * (0.55 - lf * 0.13) * tune.y;
    }
    // Over a chat (look.z) the field is a layer above the transcript: paint only the light,
    // see-through everywhere else, so the conversation reads through it.
    if (look.z > 0.5) {
        let amt = clamp(max(light.r, max(light.g, light.b)) * look.x, 0.0, 1.0);
        let ink = select(vec3<f32>(0.22, 0.38, 0.80), vec3<f32>(0.78, 0.83, 0.96), dark);
        return rune_from_srgb(vec4<f32>(ink, amt * 0.55));
    }
    var col = base + light * look.x;
    if (!dark) {
        // On white, the same light is laid down as blue ink.
        let amt = clamp(max(light.r, max(light.g, light.b)) * look.x, 0.0, 1.0);
        col = mix(base, vec3<f32>(0.22, 0.38, 0.80), amt * 0.8);
    }
    col = col + vec3<f32>((h21(in.pos.xy) - 0.5) * 0.012);
    return rune_from_srgb(vec4<f32>(col, 1.0));
}
"#;

/// The rain over `base` (the surface it replaces): `size` points large, or pinned to fill
/// its parent when `None`. `seed` gives each chat its own sky; `fallen` is how many seconds the rain
/// has fallen, moved on by the app (`None` for reduced motion, leaving a still frame). Not the
/// shader clock: every step redraws the whole window, and the clock steps for as long as it shows.
pub fn backdrop(size: Option<[f32; 2]>, base: rune::Color, dark: bool, seed: u64, look: Look, fallen: Option<&Live<f32>>) -> El {
    let strength = if dark { 0.9 } else { 0.8 };
    let overlay = matches!(look, Look::Chat);
    let tune = match look {
        Look::Home => [1.0, 1.0, 1.0, 0.0],
        Look::Chat => [0.7, 0.55, 0.8, 1.0],
    };
    let shader = ElementShader::new(SHADER)
        .uniform_color(base)
        .uniform_vec4(HAZE)
        .uniform_vec4(DEEP)
        .uniform_vec4(STAR)
        .uniform_vec4([strength, (seed % 97) as f32 * 3.0, if overlay { 1.0 } else { 0.0 }, if dark { 1.0 } else { 0.0 }])
        .uniform_vec4(tune)
        .hide_while_compiling();
    let shader = match fallen {
        Some(t) => shader.live_f32(t),
        None => shader.uniform_f32(0.0),
    };
    // Over a chat the field is a click-through layer above the timeline, which paints opaque.
    let field = if overlay { el().key("studio-backdrop").inert().a11y_hidden().shader(shader) } else { el().key("studio-backdrop").fill(base).shader(shader) };
    match size {
        Some([w, h]) => field.absolute(0.0, 0.0).size(w, h),
        None => field.pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)),
    }
}
