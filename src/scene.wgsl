// Draws a scene from the cartridge's tiles at the game's own resolution, then
// scales the result to the window.

struct View {
    size: vec2u,
    fine: vec2u,
    background: vec2i,
    sprites: vec2i,
    palette: array<vec4u, 4>,
    // Pixels of the picture for each pixel of the game. Only x is used.
    detail: vec4f,
}
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<storage, read> patterns: array<u32>;
@group(0) @binding(2) var<storage, read> tiles: array<u32>;
// A tile with its flags, and its three colors.
@group(0) @binding(3) var<storage, read> cells: array<vec4u>;

const COLUMNS = 64u;
const BLANK = 0x80000000u;
const FLIP_X = 0x10000000u;
const FLIP_Y = 0x20000000u;
const BEHIND = 0x40000000u;
const TILE = 0xffffffu;
const SOLID = 1u;
const SPRITE = 2u;
// See-through. The opacity is in the next byte.
const FADED = 4u;

fn pattern_byte(at: u32) -> u32 {
    return (patterns[at / 4u] >> (at % 4u * 8u)) & 255u;
}
// A tile has two planes of eight bytes, one bit for each pixel.
fn pixel(tile: u32, at: vec2u) -> u32 {
    let low = pattern_byte(tile * 16u + at.y);
    let high = pattern_byte(tile * 16u + at.y + 8u);
    let shift = 7u - at.x;
    return ((low >> shift) & 1u) | (((high >> shift) & 1u) << 1u);
}
fn rgb(color: u32) -> vec4f {
    return vec4f(vec3f(vec3u(color >> 16u, color >> 8u, color) & vec3u(255u)) / 255.0, 1.0);
}
fn background(at: vec2i) -> u32 {
    if at.x < view.background.x || at.x >= view.background.y {
        return 0u;
    }
    let place = vec2u(at) + view.fine;
    let tile = tiles[place.y / 8u * COLUMNS + place.x / 8u];
    if (tile & BLANK) != 0u {
        return 0u;
    }
    var inside = place % 8u;
    if (tile & FLIP_X) != 0u { inside.x = 7u - inside.x; }
    let value = pixel(tile & 0xffffu, inside);
    return select(0u, ((tile >> 16u) & 3u) * 4u + value, value != 0u);
}
fn background_color(index: u32) -> vec4f {
    return rgb(view.palette[index / 4u][index % 4u]);
}

// One triangle that covers the picture.
@vertex
fn cover(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}
@fragment
fn draw_background(@builtin(position) at: vec4f) -> @location(0) vec4f {
    return background_color(background(vec2i(floor(at.xy / view.detail.x))));
}

struct Quad {
    @builtin(position) position: vec4f,
    @location(0) @interpolate(flat) at: vec2f,
    @location(1) @interpolate(flat) size: vec2f,
    @location(2) @interpolate(flat) grid: vec2u,
    @location(3) @interpolate(flat) cells: vec2u,
}
@vertex
fn place_quad(
    @builtin(vertex_index) i: u32,
    @builtin(instance_index) order: u32,
    @location(0) at: vec2f,
    @location(1) size: vec2f,
    @location(2) grid: vec2u,
    @location(3) cells: vec2u,
) -> Quad {
    let corner = at + size * vec2f(f32(i & 1u), f32(i >> 1u));
    let clip = corner / vec2f(view.size) * 2.0 - 1.0;
    // The order as a depth lets faded quads find their place afterwards.
    let depth = f32(min(order, 65000u)) / 65536.0;
    return Quad(vec4f(clip.x, -clip.y, depth, 1.0), at, size, grid, cells);
}
// Quads come front first, and the depth test keeps the first pixel. As on the
// original, a sprite behind the background still hides the sprites after it.
@fragment
fn draw_quad(quad: Quad) -> @location(0) vec4f {
    if (quad.cells.y & FADED) != 0u {
        discard;
    }
    return quad_color(quad);
}
// Drawn after all others, over what is behind them.
@fragment
fn draw_faded(quad: Quad) -> @location(0) vec4f {
    let opacity = f32((quad.cells.y >> 8u) & 255u) / 255.0;
    return vec4f(quad_color(quad).rgb, opacity);
}
fn quad_color(quad: Quad) -> vec4f {
    let point = quad.position.xy / view.detail.x;
    let at = vec2i(floor(point));
    let flags = quad.cells.y;
    if (flags & SOLID) != 0u {
        return rgb(quad.cells.x);
    }
    if (flags & SPRITE) != 0u && (at.x < view.sprites.x || at.x >= view.sprites.y) {
        discard;
    }
    let pixels = vec2f(8u * quad.grid);
    let place = vec2u(clamp((point - quad.at) * pixels / quad.size, vec2f(0.0), pixels - 0.5));
    let cell = cells[quad.cells.x + place.y / 8u * quad.grid.x + place.x / 8u];
    if (cell.x & BLANK) != 0u {
        discard;
    }
    var inside = place % 8u;
    if (cell.x & FLIP_X) != 0u {
        inside.x = 7u - inside.x;
    }
    if (cell.x & FLIP_Y) != 0u {
        inside.y = 7u - inside.y;
    }
    let value = pixel(cell.x & TILE, inside);
    if value == 0u {
        discard;
    }
    if (cell.x & BEHIND) != 0u {
        let behind = background(at);
        if behind != 0u {
            return background_color(behind);
        }
    }
    return rgb(cell[value]);
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var linear: sampler;

struct Scaled {
    @builtin(position) position: vec4f,
    @location(0) at: vec2f,
}
@vertex
fn cover_window(@builtin(vertex_index) i: u32) -> Scaled {
    let corner = vec2f(f32(i & 1u) * 2.0, f32(i >> 1u) * 2.0);
    return Scaled(vec4f(corner.x * 2.0 - 1.0, 1.0 - corner.y * 2.0, 0.0, 1.0), corner);
}
// Sharp pixels at any size: only the seams between pixels are blended. A more
// detailed picture than the window is averaged over the area of each pixel.
@fragment
fn scale(in: Scaled) -> @location(0) vec4f {
    let size = vec2f(textureDimensions(picture));
    let at = in.at * size;
    let area = fwidth(at);
    if any(area > vec2f(1.01)) {
        var sum = vec4f(0.0);
        for (var i = 0u; i < 16u; i++) {
            let offset = (vec2f(f32(i % 4u), f32(i / 4u)) - 1.5) / 4.0;
            sum += textureSampleLevel(picture, linear, (at + offset * area) / size, 0.0);
        }
        return sum / 16.0;
    }
    let scale = max(1.0 / area, vec2f(1.0));
    let inner = 0.5 - 0.5 / scale;
    let center = fract(at) - 0.5;
    let blend = (center - clamp(center, -inner, inner)) * scale + 0.5;
    return textureSampleLevel(picture, linear, (floor(at) + blend) / size, 0.0);
}
