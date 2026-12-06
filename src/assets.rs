use std::{
    collections::VecDeque,
    sync::atomic::{AtomicBool, Ordering},
};

use rune::{Image, ImageCache};

pub const IMAGE_FILES: &[&str] = &[
    "anim_hero_alice.webp",
    "anim_boss_luna.webp",
    "anim_boss_chronoa.webp",
    "anim_boss_chatnoir.webp",
    "anim_boss_rouge.webp",
    "anim_boss_alice_zero.webp",
    "hero_alice.png",
    "enemy_tea_fairy.png",
    "enemy_card_soldier.png",
    "enemy_clock_rabbit.png",
    "enemy_cheshire_witch.png",
    "enemy_mirror_doll.png",
    "boss_luna.png",
    "boss_chronoa.png",
    "boss_chatnoir.png",
    "boss_rouge.png",
    "boss_alice_zero.png",
    "bg_tea_garden.png",
    "bg_stage1_scroll.png",
    "bg_stage2_scroll.png",
    "bg_stage3_scroll.png",
    "bg_stage4_scroll.png",
    "bg_stage5_scroll.png",
    "bg_card_clockwork.png",
    "bg_mirror_library.png",
    "bg_queen_palace.png",
    "bg_wonderland_abyss.png",
    "fx_scroll_motes.png",
    "item_heal.png",
    "item_power.png",
    "item_sp.png",
    "orb_azure_rose.png",
    "orb_chrono_gear.png",
    "orb_mirror_prism.png",
    "orb_crimson_crown.png",
];

fn image_path(name: &str) -> String {
    #[cfg(target_arch = "wasm32")]
    {
        format!("assets/images/{name}")
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        format!("{}/assets/images/{name}", env!("CARGO_MANIFEST_DIR"))
    }
}

struct AssetImage {
    name: &'static str,
    image: Image,
    needs_keying: bool,
    keyed: AtomicBool,
}

pub struct Assets {
    _cache: ImageCache,
    images: Vec<AssetImage>,
}

impl Assets {
    pub fn new(waker: rune::Waker) -> Self {
        let cache = ImageCache::new(waker);
        let images = IMAGE_FILES
            .iter()
            .map(|name| AssetImage {
                name,
                image: cache.file(image_path(name), 1024.0, 1.0),
                needs_keying: name.starts_with("hero_")
                    || name.starts_with("enemy_")
                    || name.starts_with("boss_"),
                keyed: AtomicBool::new(false),
            })
            .collect();
        Self {
            _cache: cache,
            images,
        }
    }

    pub fn image(&self, name: &str) -> Option<&Image> {
        self.images
            .iter()
            .find(|entry| entry.name == name)
            .map(|entry| &entry.image)
    }

    /// Processes at most one decoded sprite per poll. Keeping this out of the view
    /// prevents repeated full-image reads and avoids rebuilding pixels during layout.
    pub fn process_pending_transparency(&self) -> bool {
        for entry in &self.images {
            if !entry.needs_keying || entry.keyed.load(Ordering::Relaxed) || !entry.image.is_ready()
            {
                continue;
            }
            let Some((width, height, mut rgba)) = entry.image.pixels().to_rgba() else {
                continue;
            };
            key_out_border_background(width as usize, height as usize, &mut rgba);
            entry.image.pixels().set(width, height, rgba);
            entry.keyed.store(true, Ordering::Relaxed);
            return true;
        }
        false
    }
}

fn is_achromatic(r: u8, g: u8, b: u8) -> bool {
    r.max(g).max(b) - r.min(g).min(b) <= 26
}

/// Removes only the neutral background connected to the four image corners.
/// Enclosed white hair and clothing remain opaque because they are not connected
/// to those seeds. A soft one-pixel edge avoids a hard gray fringe.
fn key_out_border_background(width: usize, height: usize, rgba: &mut [u8]) {
    if width == 0 || height == 0 || rgba.len() != width * height * 4 {
        return;
    }
    let pixel_count = width * height;
    let mut background = vec![false; pixel_count];
    let mut queue = VecDeque::new();
    let corner = (width.min(height) / 12).clamp(2, 16);
    let mut bg_min = u8::MAX;
    let mut bg_max = u8::MIN;

    for (start_x, start_y) in [
        (0, 0),
        (width - corner, 0),
        (0, height - corner),
        (width - corner, height - corner),
    ] {
        for y in start_y..start_y + corner {
            for x in start_x..start_x + corner {
                let index = y * width + x;
                let p = index * 4;
                let (r, g, b) = (rgba[p], rgba[p + 1], rgba[p + 2]);
                if is_achromatic(r, g, b) && !background[index] {
                    background[index] = true;
                    queue.push_back(index);
                    let luminance = ((r as u16 + g as u16 + b as u16) / 3) as u8;
                    bg_min = bg_min.min(luminance);
                    bg_max = bg_max.max(luminance);
                }
            }
        }
    }

    let bg_low = bg_min.saturating_sub(12);
    let bg_high = bg_max.saturating_add(12);
    while let Some(index) = queue.pop_front() {
        let x = index % width;
        let y = index / width;
        let p = index * 4;
        let current_luma = ((rgba[p] as u16 + rgba[p + 1] as u16 + rgba[p + 2] as u16) / 3) as i16;
        for neighbor in [
            y.checked_sub(1).map(|_| index - width),
            (y + 1 < height).then_some(index + width),
            x.checked_sub(1).map(|_| index - 1),
            (x + 1 < width).then_some(index + 1),
        ]
        .into_iter()
        .flatten()
        {
            if background[neighbor] {
                continue;
            }
            let np = neighbor * 4;
            let (r, g, b) = (rgba[np], rgba[np + 1], rgba[np + 2]);
            if !is_achromatic(r, g, b) {
                continue;
            }
            let luminance = ((r as u16 + g as u16 + b as u16) / 3) as u8;
            let smooth = (current_luma - luminance as i16).abs() <= 32;
            let in_corner_range = (bg_low..=bg_high).contains(&luminance);
            if smooth || in_corner_range {
                background[neighbor] = true;
                queue.push_back(neighbor);
            }
        }
    }

    for (index, is_background) in background.into_iter().enumerate() {
        if is_background {
            rgba[index * 4 + 3] = 0;
        }
    }
    if width < 3 || height < 3 {
        return;
    }
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            let index = y * width + x;
            let p = index * 4;
            if rgba[p + 3] == 0 {
                continue;
            }
            let touches_background = rgba[(index - width) * 4 + 3] == 0
                || rgba[(index + width) * 4 + 3] == 0
                || rgba[(index - 1) * 4 + 3] == 0
                || rgba[(index + 1) * 4 + 3] == 0;
            if touches_background && is_achromatic(rgba[p], rgba[p + 1], rgba[p + 2]) {
                rgba[p + 3] = 176;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn border_keying_preserves_enclosed_white_subject() {
        let width = 24;
        let height = 24;
        let mut rgba = vec![0; width * height * 4];
        for y in 0..height {
            for x in 0..width {
                let p = (y * width + x) * 4;
                let gray = if (x + y) % 2 == 0 { 94 } else { 205 };
                rgba[p..p + 4].copy_from_slice(&[gray, gray, gray, 255]);
            }
        }
        for y in 7..17 {
            for x in 7..17 {
                let p = (y * width + x) * 4;
                let value = if x == 7 || x == 16 || y == 7 || y == 16 {
                    20
                } else {
                    250
                };
                rgba[p..p + 4].copy_from_slice(&[value, value, value, 255]);
            }
        }
        key_out_border_background(width, height, &mut rgba);
        assert_eq!(rgba[3], 0);
        let inner = (12 * width + 12) * 4;
        assert_eq!(rgba[inner..inner + 3], [250, 250, 250]);
        assert_eq!(rgba[inner + 3], 255);
    }

    #[test]
    fn border_keying_preserves_colored_subject_connected_to_edge() {
        let width = 8;
        let height = 8;
        let mut rgba = vec![0; width * height * 4];
        for pixel in rgba.chunks_exact_mut(4) {
            pixel.copy_from_slice(&[180, 180, 180, 255]);
        }
        for y in 2..6 {
            let p = (y * width + 3) * 4;
            rgba[p..p + 4].copy_from_slice(&[230, 40, 90, 255]);
        }
        key_out_border_background(width, height, &mut rgba);
        assert_eq!(rgba[(3 * width + 3) * 4 + 3], 255);
        assert_eq!(rgba[3], 0);
    }
}
