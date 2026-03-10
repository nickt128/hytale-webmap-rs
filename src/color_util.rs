use glam::Vec4;
use image::{Rgba, RgbaImage};

// src is the overlay, dst is what's already there
pub fn blend_alpha(base: Rgba<u8>, overlay: Rgba<u8>) -> Rgba<u8> {
    let base = rgba_to_vec4(base);
    let overlay = rgba_to_vec4(overlay);
    let out = base.lerp(overlay, overlay.w).with_w(base.w);
    vec4_to_rgba(out)
}

pub fn multiply_color(color: Rgba<u8>, multiplier: Rgba<u8>) -> Rgba<u8> {
    let color = rgba_to_vec4(color);
    let multiplier = rgba_to_vec4(multiplier);
    vec4_to_rgba(color * multiplier)
}

pub fn mix_color(color1: Rgba<u8>, color2: Rgba<u8>, mix: f32) -> Rgba<u8> {
    let color1 = rgba_to_vec4(color1);
    let color2 = rgba_to_vec4(color2);
    vec4_to_rgba(color1.lerp(color2, mix))
}

pub fn rgba_to_vec4(rgba: Rgba<u8>) -> Vec4 {
    Vec4::new(
        rgba[0] as f32 / 255.,
        rgba[1] as f32 / 255.,
        rgba[2] as f32 / 255.,
        rgba[3] as f32 / 255.,
    )
}

pub fn vec4_to_rgba(vec4: Vec4) -> Rgba<u8> {
    Rgba([
        (vec4.x * 255.) as u8,
        (vec4.y * 255.) as u8,
        (vec4.z * 255.) as u8,
        (vec4.w * 255.) as u8,
    ])
}

pub fn average_opaque_color(image: &RgbaImage) -> Rgba<u8> {
    let mut count = 0;
    let sum = image
        .pixels()
        .filter(|p| p[3] > 127)
        .map(|p| {
            count += 1;
            rgba_to_vec4(*p)
        })
        .sum::<Vec4>();
    vec4_to_rgba(sum / count as f32)
}
