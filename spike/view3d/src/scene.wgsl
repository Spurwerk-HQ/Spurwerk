// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

// The lit scene and its shadow map. World in millimetres, z up; reverse Z in the view, standard
// depth in the light's orthographic projection.

struct Frame {
    view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    eye: vec4<f32>,
    sun: vec4<f32>,
    // Linear sky colour; w is the fog density per millimetre.
    sky: vec4<f32>,
};

@group(0) @binding(0) var<uniform> frame: Frame;
@group(1) @binding(0) var shadow_map: texture_depth_2d;
@group(1) @binding(1) var shadow_sampler: sampler_comparison;

struct MeshIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec4<f32>,
    @location(2) color: vec4<f32>,
};

struct InstanceIn {
    @location(3) offset: vec3<f32>,
    @location(4) yaw: f32,
    @location(5) scale: vec3<f32>,
    @location(6) tint: vec4<f32>,
};

struct Lit {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) albedo: vec3<f32>,
};

struct Placed {
    world: vec3<f32>,
    normal: vec3<f32>,
};

// Vertex colours are sRGB; lighting works in linear colour.
fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return pow(c, vec3<f32>(2.2));
}

fn place(pos: vec3<f32>, normal: vec3<f32>, i: InstanceIn) -> Placed {
    let c = cos(i.yaw);
    let s = sin(i.yaw);
    let p = pos * i.scale;
    // Normals take the inverse of the scale.
    let n = normal / i.scale;
    return Placed(
        vec3<f32>(c * p.x - s * p.y, s * p.x + c * p.y, p.z) + i.offset,
        normalize(vec3<f32>(c * n.x - s * n.y, s * n.x + c * n.y, n.z)),
    );
}

fn lit(world: vec3<f32>, normal: vec3<f32>, albedo: vec3<f32>) -> Lit {
    var out: Lit;
    out.clip = frame.view_proj * vec4<f32>(world, 1.0);
    out.world = world;
    out.normal = normal;
    out.albedo = albedo;
    return out;
}

@vertex
fn vs_static(m: MeshIn) -> Lit {
    return lit(m.pos, m.normal.xyz, to_linear(m.color.rgb));
}

@vertex
fn vs_instanced(m: MeshIn, i: InstanceIn) -> Lit {
    let p = place(m.pos, m.normal.xyz, i);
    return lit(p.world, p.normal, to_linear(m.color.rgb * i.tint.rgb));
}

@vertex
fn vs_shadow_static(m: MeshIn) -> @builtin(position) vec4<f32> {
    return frame.light_view_proj * vec4<f32>(m.pos, 1.0);
}

@vertex
fn vs_shadow_instanced(m: MeshIn, i: InstanceIn) -> @builtin(position) vec4<f32> {
    let p = place(m.pos, m.normal.xyz, i);
    return frame.light_view_proj * vec4<f32>(p.world, 1.0);
}

// Ambient from a hemisphere, direct sun scaled by `sunlit`, and distance fog.
fn shade(in: Lit, sunlit: f32) -> vec4<f32> {
    let n = normalize(in.normal);
    let direct = max(dot(n, frame.sun.xyz), 0.0) * sunlit;
    let ambient = 0.22 + 0.18 * (0.5 + 0.5 * n.z);
    let colour = in.albedo * (ambient + 0.8 * direct);
    let fog = 1.0 - exp(-distance(in.world, frame.eye.xyz) * frame.sky.w);
    return vec4<f32>(mix(colour, frame.sky.rgb, fog), 1.0);
}

@fragment
fn fs_lit(in: Lit) -> @location(0) vec4<f32> {
    return shade(in, 1.0);
}

// Depth below the stored depth counts as lit; the offset is in the light's depth range.
const SHADOW_BIAS: f32 = 0.0002;

@fragment
fn fs_lit_shadowed(in: Lit) -> @location(0) vec4<f32> {
    let light = frame.light_view_proj * vec4<f32>(in.world, 1.0);
    let ndc = light.xyz / light.w;
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    let sunlit = textureSampleCompare(shadow_map, shadow_sampler, uv, ndc.z - SHADOW_BIAS);
    return shade(in, sunlit);
}
