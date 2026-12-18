// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

// Model space is millimetres with y up; one uniform slot per drawn tile, all lengths on screen in
// physical pixels.

struct Slot {
    offset_px: vec2<f32>,
    scale: f32,
    srgb_target: f32,
    half_viewport: vec2<f32>,
    sleeper_half: vec2<f32>,
    grid_phase_mm: vec2<f32>,
    canvas_centre_px: vec2<f32>,
    grid_minor_mm: f32,
    grid_minor_on: f32,
    grid_major_on: f32,
    pad: f32,
};

@group(0) @binding(0) var<uniform> slot: Slot;

fn to_target(c: vec4<f32>) -> vec4<f32> {
    if slot.srgb_target > 0.5 {
        return vec4<f32>(pow(c.rgb, vec3<f32>(2.2)), c.a);
    }
    return c;
}

fn to_clip(p_px: vec2<f32>) -> vec4<f32> {
    return vec4<f32>(p_px / slot.half_viewport, 0.0, 1.0);
}

struct LineIn {
    @location(0) pos: vec2<f32>,
    @location(1) normal: vec2<f32>,
    @location(2) advance: f32,
    @location(3) half_width_mm: f32,
    @location(4) min_half_px: f32,
    @location(5) dash_px: f32,
    @location(6) color: vec4<f32>,
};

struct LineOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
    @location(1) advance_px: f32,
    @location(2) dash_px: f32,
};

@vertex
fn vs_line(v: LineIn) -> LineOut {
    let half_px = max(v.half_width_mm * slot.scale, v.min_half_px);
    let p = slot.offset_px + v.pos * slot.scale + v.normal * half_px;
    var out: LineOut;
    out.clip = to_clip(p);
    out.color = to_target(v.color);
    out.advance_px = v.advance * slot.scale;
    out.dash_px = v.dash_px;
    return out;
}

@fragment
fn fs_line(v: LineOut) -> @location(0) vec4<f32> {
    if v.dash_px > 0.0 && fract(v.advance_px / v.dash_px) > 0.5 {
        discard;
    }
    return v.color;
}

struct SleeperOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) color: vec4<f32>,
};

@vertex
fn vs_sleeper(
    @builtin(vertex_index) vi: u32,
    @location(0) pos: vec2<f32>,
    @location(1) dir: vec2<f32>,
    @location(2) color: vec4<f32>,
) -> SleeperOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0),
    );
    let c = corners[vi];
    let left = vec2<f32>(-dir.y, dir.x);
    let local = dir * (c.x * slot.sleeper_half.x) + left * (c.y * slot.sleeper_half.y);
    var out: SleeperOut;
    out.clip = to_clip(slot.offset_px + (pos + local) * slot.scale);
    out.color = to_target(color);
    return out;
}

@fragment
fn fs_flat(v: SleeperOut) -> @location(0) vec4<f32> {
    return v.color;
}

struct GridOut {
    @builtin(position) clip: vec4<f32>,
};

@vertex
fn vs_grid(@builtin(vertex_index) vi: u32) -> GridOut {
    let x = f32((vi << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(vi & 2u) * 2.0 - 1.0;
    var out: GridOut;
    out.clip = vec4<f32>(x, y, 0.0, 1.0);
    return out;
}

// Dots of the design system 14 §2 grid: every fifth dot is a major one.
@fragment
fn fs_grid(v: GridOut) -> @location(0) vec4<f32> {
    let background = vec4<f32>(0.106, 0.114, 0.129, 1.0);
    let minor = vec4<f32>(0.173, 0.188, 0.212, 1.0);
    let major = vec4<f32>(0.227, 0.247, 0.275, 1.0);
    let d = v.clip.xy - slot.canvas_centre_px;
    let mm = slot.grid_phase_mm + vec2<f32>(d.x, -d.y) / slot.scale;
    let major_mm = slot.grid_minor_mm * 5.0;
    let to_major = abs(mm - round(mm / major_mm) * major_mm) * slot.scale;
    if slot.grid_major_on > 0.5 && max(to_major.x, to_major.y) < 1.0 {
        return to_target(major);
    }
    let to_minor = abs(mm - round(mm / slot.grid_minor_mm) * slot.grid_minor_mm) * slot.scale;
    if slot.grid_minor_on > 0.5 && max(to_minor.x, to_minor.y) < 0.75 {
        return to_target(minor);
    }
    return to_target(background);
}
