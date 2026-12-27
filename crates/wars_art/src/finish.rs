//! Shaders that finish a picture on a PC that has time to spare: light in the air, a glow around
//! what is bright, a darker rim, finer detail and a little more depth.
//!
//! The solid shader leaves the distance in the alpha of the picture. A small copy of the picture
//! then holds the glow in its colours and the light in the air in its alpha. Both are soft, so a
//! quarter of the width and height is enough, and only the last step costs a read for each pixel.

use crate::shader::{REACH, SHADOW_SIZE};

/// The small copy has this part of the width and height.
pub const SMALL: u32 = 4;

/// A triangle over the whole picture, without a buffer.
pub const VERTEX: &str = "#version 300 es
precision highp float;
out vec2 v_uv;
void main() {
    vec2 p = vec2(float(gl_VertexID & 1), float(gl_VertexID >> 1)) * 4.0 - 1.0;
    v_uv = p * 0.5 + 0.5;
    gl_Position = vec4(p, 0.0, 1.0);
}";

/// Collects what glows, and walks from the eye through the shadow map to see where sun is in the
/// air.
pub fn air_fragment() -> String {
    AIR.replace("REACH_METRES", &format!("{REACH:.1}"))
        .replace("SHADOW_TEXELS", &format!("{SHADOW_SIZE}.0"))
}

const AIR: &str = "#version 300 es
precision highp float;
precision highp sampler2DShadow;
in vec2 v_uv;
uniform sampler2D u_scene;
uniform sampler2DShadow u_shadow;
uniform mat4 u_inverse_view_proj;
uniform mat4 u_shadow_proj;
// The last number is how far to walk, in metres.
uniform vec4 u_eye;
uniform vec3 u_sun_dir;
// Light in the air: towards the sun, in every direction. Then the size of a pixel of the scene.
uniform vec4 u_air;
// Where the sun is in the picture, how much of it to use, and width by height.
uniform vec4 u_sun_at;
out vec4 frag;

const int STEPS = 10;
const int RAYS = 12;

vec3 glow(vec2 at, vec3 d) {
    vec4 c = texture(u_scene, at);
    // The sky is bright everywhere. Only the sun in it glows. Below it only lamps and windows do,
    // not a pale wall or sand in the sun.
    float own = c.a < 0.98 ? 1.0 : smoothstep(0.985, 0.998, dot(d, u_sun_dir));
    float top = max(c.r, max(c.g, c.b));
    return c.rgb * smoothstep(c.a < 0.98 ? 0.94 : 0.84, 1.0, top) * own;
}

void main() {
    vec4 b = u_inverse_view_proj * vec4(v_uv * 2.0 - 1.0, 1.0, 1.0);
    vec3 d = normalize(b.xyz / b.w - u_eye.xyz);
    vec2 o = u_air.zw;
    vec3 bright = 0.25 * (glow(v_uv + o, d) + glow(v_uv - o, d)
        + glow(v_uv + vec2(o.x, -o.y), d) + glow(v_uv + vec2(-o.x, o.y), d));

    float away = texture(u_scene, v_uv).a;
    float reach = min(away > 0.99 ? 8.0 : away * away * REACH_METRES, u_eye.w);
    float s = max(dot(d, u_sun_dir), 0.0);
    float strength = u_air.y + u_air.x * (away > 0.99 ? 1.0 : 0.4) * s * s * s;
    float start = fract(52.9829 * fract(dot(gl_FragCoord.xy, vec2(0.06711, 0.00584))));

    // Rays past roofs and trees: how much sky there is on the way to the sun.
    float rays = 0.0;
    vec2 to_sun = u_sun_at.xy - v_uv;
    float far = length(to_sun * vec2(u_sun_at.w, 1.0));
    float close = 1.0 - smoothstep(0.1, 1.15, far);
    if (u_sun_at.z * close > 0.0) {
        for (int i = 0; i < RAYS; i++) {
            float k = (float(i) + start) / float(RAYS);
            vec2 at = v_uv + to_sun * k * 0.92;
            vec2 e = abs(at - 0.5);
            // Beyond the picture there is some sky and some shade.
            rays += max(e.x, e.y) > 0.5 ? 0.4 : step(0.99, textureLod(u_scene, at, 0.0).a);
        }
        rays = rays / float(RAYS);
        // What is near keeps its own colours: `away` is the root of the distance.
        rays *= rays * close * u_sun_at.z * (away > 0.99 ? 0.25 : 0.12 + 0.38 * away * away);
    }

    float light = 0.0;
    if (strength > 0.001) {
        // Each pixel starts elsewhere. The blur turns the difference into a smooth picture.
        float before = 0.0;
        for (int i = 0; i < STEPS; i++) {
            float k = (float(i) + start) / float(STEPS);
            // Short steps near the eye, where one can tell the shafts apart.
            float t = reach * k * (0.4 + 0.6 * k);
            vec4 q = u_shadow_proj * vec4(u_eye.xyz + d * t, 1.0);
            q.xyz = q.xyz * 0.5 + 0.5;
            vec2 e = abs(q.xy - 0.5);
            float lit = max(e.x, e.y) > 0.495 ? 0.55 : textureLod(u_shadow, vec3(q.xy, q.z - 0.0014), 0.0);
            light += lit * (t - before) * exp(-0.045 * t);
            before = t;
        }
        light = light / 12.0 * strength;
    }
    frag = vec4(bright, min(light + rays, 1.0));
}";

/// Blurs the small copy along `u_step`.
pub const BLUR_FRAGMENT: &str = "#version 300 es
precision mediump float;
in vec2 v_uv;
uniform sampler2D u_scene;
uniform vec4 u_step;
out vec4 frag;
void main() {
    vec2 a = u_step.xy * 1.3846, b = u_step.xy * 3.2308;
    frag = texture(u_scene, v_uv) * 0.2270
        + (texture(u_scene, v_uv + a) + texture(u_scene, v_uv - a)) * 0.3162
        + (texture(u_scene, v_uv + b) + texture(u_scene, v_uv - b)) * 0.0703;
}";

/// Finds the places close to the eye where things meet, edges that catch light, and what stands
/// behind something else, at half the width and height. The result has the light that is left, the
/// light on edges, the shade behind things, and the distance for the blur.
pub const CORNERS_FRAGMENT: &str = "#version 300 es
precision highp float;
in vec2 v_uv;
uniform highp sampler2D u_depth;
// How wide and high the picture is one metre from the eye, then the nearest and farthest distance.
uniform vec4 u_lens;
out vec4 frag;

const int LOOKS = 8;
// Metres in which something hides light, and from which it fades.
const float NEAR_BY = 0.5;
const float GONE = 22.0;

// The middle of the pixel that has the distance, or a flat lawn would shade itself.
vec3 place(vec2 at) {
    ivec2 size = textureSize(u_depth, 0);
    ivec2 own = clamp(ivec2(at * vec2(size)), ivec2(0), size - 1);
    float d = texelFetch(u_depth, own, 0).r * 2.0 - 1.0;
    float z = 2.0 * u_lens.z * u_lens.w / (u_lens.w + u_lens.z - d * (u_lens.w - u_lens.z));
    return vec3(((vec2(own) + 0.5) / vec2(size) - 0.5) * u_lens.xy * z, z);
}

void main() {
    vec2 o = 1.0 / vec2(textureSize(u_depth, 0));
    vec2 own = v_uv + o * 0.5;
    vec3 p = place(own);
    // Hands are drawn into the very front of the depth.
    if (p.z > GONE || p.z < u_lens.z * 1.2) {
        frag = vec4(1.0, 0.0, 0.0, 1.0);
        return;
    }
    // The way the surface faces, from the closer neighbour on each axis.
    vec3 a = place(own + vec2(o.x, 0.0)) - p, b = p - place(own - vec2(o.x, 0.0));
    vec3 c = place(own + vec2(0.0, o.y)) - p, d = p - place(own - vec2(0.0, o.y));
    vec3 n = normalize(cross(abs(c.z) < abs(d.z) ? c : d, abs(a.z) < abs(b.z) ? a : b));
    n *= n.z > 0.0 ? -1.0 : 1.0;
    // Each pixel of a block of 4 x 4 looks elsewhere. The blur puts them together.
    ivec2 at = ivec2(gl_FragCoord.xy) & 3;
    float turn = float((at.x * 5 + at.y * 11 + (at.x ^ at.y) * 3) & 15) / 16.0;
    // Never far across the picture, or a wall beside the eye turns dark.
    vec2 wide = min(NEAR_BY / p.z, 0.2) / u_lens.xy;
    float hidden = 0.0, edge = 0.0, behind = 0.0;
    for (int i = 0; i < LOOKS; i++) {
        float r = (float(i) + turn) / float(LOOKS);
        float angle = (float(i) + turn) * 2.39996;
        vec3 to = place(own + vec2(cos(angle), sin(angle)) * r * wide) - p;
        // The hands are not really where their depth says.
        float far = p.z + to.z < u_lens.z * 1.2 ? 1.0 : dot(to, to);
        float up = max(dot(to, n) - 0.004 * p.z, 0.0) * inversesqrt(far + 1e-4);
        if (p.z + to.z > u_lens.z * 1.2) {
            // The surface bends away from the eye here, so nothing keeps the light off.
            edge += max(-dot(to, n) - 0.0025 * p.z, 0.0) * inversesqrt(far + 1e-4) * max(1.0 - far * 9.0, 0.0);
            behind += smoothstep(0.7, 3.0, -to.z) * (1.0 - r);
        }
        hidden += up * max(1.0 - far / (NEAR_BY * NEAR_BY), 0.0);
    }
    hidden = min(hidden / float(LOOKS) * 3.2, 0.8) * smoothstep(GONE, GONE * 0.5, p.z);
    // Less on what is close, or every board of a room would get a bright rim.
    edge = min(edge / float(LOOKS) * 6.0, 1.0) * smoothstep(GONE, GONE * 0.5, p.z);
    edge *= mix(0.3, 1.0, smoothstep(1.5, 7.0, p.z));
    behind = min(behind / float(LOOKS) * 3.0, 1.0) * smoothstep(GONE, GONE * 0.8, p.z);
    frag = vec4(1.0 - hidden, edge, behind, min(p.z / GONE, 1.0));
}";

/// Takes the grain out of the corners, but not across an edge.
pub const SMOOTH_FRAGMENT: &str = "#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_scene;
out vec4 frag;
void main() {
    vec2 o = 1.0 / vec2(textureSize(u_scene, 0));
    vec4 own = texture(u_scene, v_uv);
    vec3 sum = vec3(0.0);
    float all = 0.0;
    // Each read takes the mean of four pixels, so four of them cover the whole block.
    for (int i = 0; i < 4; i++) {
        vec4 c = texture(u_scene, v_uv + (vec2(float(i & 1), float(i >> 1)) * 2.0 - 1.5) * o);
        float same = 1.0 / (0.004 + abs(c.a - own.a) / (own.a + 0.02));
        sum += c.rgb * same;
        all += same;
    }
    frag = vec4(sum / all, 1.0);
}";

/// Puts the picture, the corners and the small copy together, and sharpens what is not sky.
pub const JOIN_FRAGMENT: &str = "#version 300 es
precision highp float;
in vec2 v_uv;
uniform sampler2D u_scene;
uniform sampler2D u_small;
uniform sampler2D u_corners;
// Colour of the light in the air, and how strong the glow is.
uniform vec4 u_beam;
// Another number for each picture, so that the grain does not stick to the screen.
uniform float u_grain;
out vec4 frag;

// Makes fine detail clearer, but less where the contrast is high already. The result stays between
// the colours around it, so no edge gets a bright or dark line.
vec3 sharpened(vec3 c) {
    vec2 o = 1.0 / vec2(textureSize(u_scene, 0));
    vec3 e = texture(u_scene, v_uv + vec2(o.x, 0.0)).rgb, w = texture(u_scene, v_uv - vec2(o.x, 0.0)).rgb;
    vec3 n = texture(u_scene, v_uv + vec2(0.0, o.y)).rgb, s = texture(u_scene, v_uv - vec2(0.0, o.y)).rgb;
    vec3 low = min(c, min(min(e, w), min(n, s))), high = max(c, max(max(e, w), max(n, s)));
    float k = -0.1 * sqrt(clamp(min(low.g, 1.0 - high.g) / max(high.g, 0.01), 0.0, 1.0));
    return clamp((c + (e + w + n + s) * k) / (1.0 + 4.0 * k), low, high);
}

void main() {
    vec4 own = texture(u_scene, v_uv);
    vec3 c = own.a < 0.985 ? sharpened(own.rgb) : own.rgb;
    vec4 near = texture(u_corners, v_uv);
    // A little violet, because the shade in the garden is not grey either.
    c *= mix(vec3(0.17, 0.15, 0.19), vec3(1.0), near.r);
    // Shade behind what stands in front, then warm light on edges.
    c *= 1.0 - vec3(0.38, 0.36, 0.31) * near.b;
    c += c * (1.0 - c) * vec3(1.21, 1.10, 0.94) * near.g;
    vec4 soft = texture(u_small, v_uv);
    vec3 more = soft.rgb * u_beam.w + u_beam.rgb * soft.a;
    c = 1.0 - (1.0 - c) * (1.0 - min(more, 1.0));
    vec2 m = v_uv - 0.5;
    c *= 1.0 - 0.15 * smoothstep(0.12, 0.5, dot(m, m));
    // Deeper dark tones. The darkest keep their light, or one could not see into a room.
    c *= 1.0 - 0.286 * (1.0 - c) * (1.0 - c) * c / (c + 0.08);
    float bright = dot(c, vec3(0.30, 0.59, 0.11));
    float grain = fract(sin(dot(floor(gl_FragCoord.xy) + u_grain, vec2(12.9898, 78.233))) * 43758.547);
    c += 0.015 * (grain - 0.5) * (1.0 - 0.7 * bright);
    c += (fract(52.9829 * fract(dot(gl_FragCoord.xy, vec2(0.06711, 0.00584)))) - 0.5) / 255.0;
    frag = vec4(c, 1.0);
}";
