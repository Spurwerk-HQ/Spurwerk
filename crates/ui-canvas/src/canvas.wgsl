// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

// Lengths on the layout are millimetres with y up, lengths on the screen physical pixels.

struct Tile {
    // From the middle of the view to the origin of the tile.
    offset: vec2<f32>,
    half_view: vec2<f32>,
    pixels_per_millimetre: f32,
    pixels_per_point: f32,
}

@group(0) @binding(0) var<uniform> tile: Tile;

// Whether the target turns linear colours into sRGB itself.
override is_linear: bool = false;

fn to_target(colour: vec4<f32>) -> vec4<f32> {
    if !is_linear {
        return colour;
    }
    let low = colour.rgb / 12.92;
    let high = pow((colour.rgb + 0.055) / 1.055, vec3<f32>(2.4));
    return vec4<f32>(select(high, low, colour.rgb <= vec3<f32>(0.04045)), colour.a);
}

fn to_clip(at: vec2<f32>) -> vec4<f32> {
    return vec4<f32>(at / tile.half_view, 0.0, 1.0);
}

struct LineIn {
    @location(0) at: vec2<f32>,
    @location(1) normal: vec2<f32>,
    @location(2) side: f32,
    @location(3) half_width: f32,
    @location(4) least_half_width: f32,
    @location(5) colour: vec4<f32>,
}

struct LineOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) colour: vec4<f32>,
    // The distance from the middle of the line, and half its width.
    @location(1) across: f32,
    @location(2) half_width: f32,
}

@vertex
fn line_vertex(vertex: LineIn) -> LineOut {
    let half_width = max(
        vertex.half_width * tile.pixels_per_millimetre,
        vertex.least_half_width * tile.pixels_per_point,
    );
    // Half a pixel more on each side holds the soft edge.
    let reach = half_width + 0.5;
    var out: LineOut;
    out.clip = to_clip(
        tile.offset + vertex.at * tile.pixels_per_millimetre + vertex.normal * reach,
    );
    out.colour = to_target(vertex.colour);
    out.across = vertex.side * reach;
    out.half_width = half_width;
    return out;
}

@fragment
fn line_fragment(line: LineOut) -> @location(0) vec4<f32> {
    let cover = clamp(line.half_width + 0.5 - abs(line.across), 0.0, 1.0);
    return line.colour * cover;
}

struct SleeperIn {
    @builtin(vertex_index) corner: u32,
    @location(0) middle: vec2<f32>,
    @location(1) half_length: vec2<f32>,
    @location(2) half_width: f32,
    @location(3) colour: vec4<f32>,
}

struct SleeperOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) colour: vec4<f32>,
    @location(1) across: f32,
    @location(2) half_width: f32,
}

@vertex
fn sleeper_vertex(sleeper: SleeperIn) -> SleeperOut {
    // The corners of a triangle strip.
    let along = select(-1.0, 1.0, (sleeper.corner & 1u) == 1u);
    let side = select(-1.0, 1.0, sleeper.corner > 1u);
    let half_width = sleeper.half_width * tile.pixels_per_millimetre;
    let reach = half_width + 0.5;
    let direction = normalize(sleeper.half_length);
    let normal = vec2<f32>(-direction.y, direction.x);
    let end = sleeper.middle + sleeper.half_length * along;
    var out: SleeperOut;
    out.clip = to_clip(
        tile.offset + end * tile.pixels_per_millimetre + normal * side * reach,
    );
    out.colour = to_target(sleeper.colour);
    out.across = side * reach;
    out.half_width = half_width;
    return out;
}

@fragment
fn sleeper_fragment(sleeper: SleeperOut) -> @location(0) vec4<f32> {
    let cover = clamp(sleeper.half_width + 0.5 - abs(sleeper.across), 0.0, 1.0);
    return sleeper.colour * cover;
}

struct Grid {
    background: vec4<f32>,
    minor: vec4<f32>,
    major: vec4<f32>,
    // The middle of the view on the target, whose y points down.
    middle: vec2<f32>,
    // The place of the middle of the view in the squares of the major dots, in millimetres.
    phase: vec2<f32>,
    pixels_per_millimetre: f32,
    pixels_per_point: f32,
    // The distance of the minor and the major dots in millimetres, 0 without them.
    minor_step: f32,
    major_step: f32,
}

@group(0) @binding(0) var<uniform> grid: Grid;

@vertex
fn grid_vertex(@builtin(vertex_index) corner: u32) -> @builtin(position) vec4<f32> {
    // One triangle that covers the view.
    let x = select(-1.0, 3.0, corner == 1u);
    let y = select(-1.0, 3.0, corner == 2u);
    return vec4<f32>(x, y, 0.0, 1.0);
}

// How much of a pixel at `place` the dot next to it covers.
fn dot_cover(place: vec2<f32>, step: f32, radius: f32) -> f32 {
    if step <= 0.0 {
        return 0.0;
    }
    let away = (place - round(place / step) * step) * grid.pixels_per_millimetre;
    return clamp(radius * grid.pixels_per_point + 0.5 - length(away), 0.0, 1.0);
}

@fragment
fn grid_fragment(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let from_middle = at.xy - grid.middle;
    let place = grid.phase
        + vec2<f32>(from_middle.x, -from_middle.y) / grid.pixels_per_millimetre;
    let minor = dot_cover(place, grid.minor_step, 0.75);
    let major = dot_cover(place, grid.major_step, 1.25);
    let colour = mix(mix(grid.background, grid.minor, minor), grid.major, major);
    return to_target(colour);
}
