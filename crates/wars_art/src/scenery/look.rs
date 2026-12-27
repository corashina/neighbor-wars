//! The shader of the scenery. It is far away, so it does with three texture reads per pixel what
//! the shader for solid things does with eight, and works out most of the light at the corners. Tone,
//! haze and colours are the same, or one would see where the plot ends.

use crate::daylight::OPEN;
use crate::shader::{Placing, solid_parts, with_placing};

pub fn vertex() -> String {
    let open = OPEN.map(|b| (f32::from(b) / 255.0).powi(2));
    let bounced = format!("vec3({:.4}, {:.4}, {:.4})", open[0], open[1], open[2]);
    with_placing(&solid_parts(VERTEX), Placing::Joints).replace("OPEN_BOUNCE", &bounced)
}

pub fn fragment() -> String {
    solid_parts(FRAGMENT).replace("SHADE_REACH", &format!("{:.1}", super::REACH))
}

const VERTEX: &str = "#version 300 es
precision highp float;
layout(location=0) in vec3 a_pos;
layout(location=1) in vec4 a_normal;
layout(location=2) in vec4 a_color;
layout(location=3) in vec4 a_info;
uniform mat4 u_view_proj;
uniform mat4 u_shadow_proj;
uniform vec3 u_sun_dir;
uniform vec3 u_sun;
uniform vec3 u_sky;
uniform vec3 u_ground;
//JOINT
//BRIGHTNESS
out vec3 v_world;
// Where the pattern of the surface is.
out vec2 v_place;
out vec3 v_normal;
out vec3 v_base;
out vec3 v_shadow;
// Light of the sun, and all other light.
out vec3 v_sun;
out vec3 v_rest;
flat out float v_material;
// 1 on the ground itself, which takes the shadows.
out float v_floor;
void main() {
    mat4 m = joint();
    vec4 w = m * vec4(a_pos, 1.0);
    vec3 n = normalize(mat3(m) * a_normal.xyz + vec3(0.0, 1e-5, 0.0));
    v_world = w.xyz;
    v_normal = n;
    v_base = a_color.rgb * a_color.rgb;
    v_material = a_info.x;
    // Turned so that wood grain runs along Y, as on all solid things.
    bool gx = a_info.z < 0.5, gz = a_info.z > 1.5;
    vec3 q = gx ? a_pos.yxz : gz ? a_pos.xzy : a_pos;
    vec3 a = abs(gx ? a_normal.yxz : gz ? a_normal.xzy : a_normal.xyz);
    bool rows = v_material > 5.5 && v_material < 8.5;
    v_place = a.y > (rows ? 0.85 : max(a.x, a.z)) ? (rows ? q.zx : q.xz) : a.x > a.z ? q.zy : q.xy;
    vec4 s = u_shadow_proj * vec4(w.xyz + n * 0.05, 1.0);
    v_shadow = s.xyz * 0.5 + 0.5;
    // Only what lies on the ground has no shade of its own.
    v_floor = step(0.5, n.y) * step(0.998, a_color.a) * step(a_info.y, 0.5);

    float open = a_color.a;
    float d = dot(n, u_sun_dir);
    float warm = smoothstep(0.0, 0.3, u_sun.r - u_sun.b);
    v_sun = u_sun * smoothstep(-0.15, 0.85, d) * mix(0.55, 1.0, open);
    v_sun += u_sun * vec3(0.30, 0.09, 0.05) * warm * smoothstep(0.35, 0.0, abs(d - 0.05));
    v_sun += u_sun * u_ground * (0.21 - 0.20 * n.y) * exp(-0.45 * max(w.y, 0.0)) * open;
    v_rest = SKY_LIGHT * mix(u_ground, u_sky, n.y * 0.5 + 0.5) * open * open;
    v_rest += u_sun * OPEN_BOUNCE * BOUNCED * open;
    gl_Position = u_view_proj * w;
}";

const FRAGMENT: &str = "#version 300 es
precision highp float;
precision mediump sampler2DShadow;
precision mediump sampler2DArray;
//LAYERS
//BRIGHTNESS
//GRADE
in vec3 v_world;
in vec2 v_place;
in vec3 v_normal;
in vec3 v_base;
in vec3 v_shadow;
in vec3 v_sun;
in vec3 v_rest;
flat in float v_material;
in float v_floor;
uniform sampler2D u_pattern;
uniform sampler2DArray u_detail;
uniform sampler2DShadow u_shadow;
// See [`super::shade`].
uniform sampler2D u_shade;
uniform vec3 u_eye;
uniform vec3 u_sun_dir;
uniform vec3 u_sun;
uniform vec3 u_ground;
uniform vec4 u_fog;
uniform vec4 u_air;
uniform vec4 u_toward;
uniform vec4 u_sunside;
uniform vec3 u_zenith;
uniform vec3 u_horizon;
uniform mat4 u_marks;
// Seconds, in x.
uniform vec3 u_time;
out vec4 frag;
//AIR
//MARKS

const int GLOW = 5, BRICKS = 7, SHINY = SHINY_NUMBER, SOFT = SOFT_NUMBER, LEAVES = 13, GRASS = 14, STONE = 15;

void main() {
    vec3 base = v_base;
    vec3 to_eye = u_eye - v_world;
    float dist = length(to_eye);
    vec3 v = to_eye / dist;
    int kind = int(v_material + 0.5);
    if (kind == GLOW) {
        base *= 1.7;
    } else {
        vec4 layer = LAYERS[kind];
        vec4 look = texture(u_detail, vec3(v_place * layer.xy, kind));
        base *= look.z * 2.0;
        if (layer.z > 0.0) {
            base = mix(base, kind == BRICKS ? vec3(0.60, 0.50, 0.38) : base * 0.28, look.w);
        } else if (kind == STONE) {
            base = mix(base, vec3(0.42, 0.37, 0.31), look.w);
        } else if (kind == GRASS || kind == LEAVES) {
            base *= mix(vec3(0.84, 0.94, 1.0), vec3(1.16, 1.06, 0.78), look.w);
            if (kind == GRASS) {
                float dry = textureLod(u_pattern, v_world.xz * 0.043, 0.0).r;
                base *= mix(vec3(0.74, 0.90, 0.82), vec3(1.10, 1.02, 0.86), smoothstep(0.25, 0.75, dry)) * LAWN;
            }
        }
        float lit = 1.0;
        vec2 e = abs(v_shadow.xy - 0.5);
        if (max(e.x, e.y) < 0.495) lit = texture(u_shadow, vec3(v_shadow.xy, v_shadow.z - 0.0008));
        if (v_floor > 0.99) lit *= 1.0 - texture(u_shade, v_world.xz / (2.0 * SHADE_REACH) + 0.5).r;
        vec3 light = v_sun * lit + v_rest;
        if (kind == LEAVES || kind == GRASS || kind == SOFT) {
            float through = max(dot(-v, u_sun_dir), 0.0);
            light += u_sun * vec3(0.22, 0.26, 0.10) * through * through * through * mix(0.25, 1.0, lit);
        }
        base *= light;
        if (kind == SHINY) {
            vec3 n = normalize(v_normal);
            // Water. Its ripples get smaller far away, where the pattern is only grey.
            bool wet = v_floor > 0.99 && v_world.y < -0.1;
            if (wet) {
                float t = u_time.x;
                vec2 near = texture(u_pattern, v_world.xz * 0.11 + t * vec2(0.012, 0.007)).rg;
                vec2 wide = texture(u_pattern, v_world.zx * 0.037 - t * vec2(0.004, 0.006)).gr;
                n = normalize(vec3((near + wide - 1.0) * 0.34, 1.0).xzy);
            }
            vec3 r = reflect(-v, n);
            vec3 seen = mix(u_horizon, u_zenith, smoothstep(0.0, 0.6, r.y));
            seen = mix(u_ground * 0.45, seen, smoothstep(-0.06, 0.03, r.y));
            float bent = 1.0 - clamp(dot(n, v), 0.0, 1.0);
            base = mix(base, seen, 0.26 + 0.60 * bent * bent * bent);
            if (wet) base += u_sun * lit * pow(max(dot(r, u_sun_dir), 0.0), 90.0) * 0.9;
        }
        base = marked(base, v_world, v_normal.y);
    }
    frag = seen_through_air(base, v, dist);
}";
