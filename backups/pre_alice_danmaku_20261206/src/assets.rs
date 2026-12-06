use rune::{Image, ImageCache};

pub const IMAGE_FILES: &[&str] = &[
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
    "bg_card_clockwork.png",
    "bg_mirror_library.png",
    "bg_queen_palace.png",
    "bg_wonderland_abyss.png",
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

pub struct Assets {
    _cache: ImageCache,
    images: Vec<(&'static str, Image)>,
}

impl Assets {
    pub fn new(waker: rune::Waker) -> Self {
        let cache = ImageCache::new(waker);
        let images = IMAGE_FILES
            .iter()
            .map(|name| (*name, cache.file(image_path(name), 1024.0, 1.0)))
            .collect();
        Self {
            _cache: cache,
            images,
        }
    }

    pub fn image(&self, name: &str) -> Option<&Image> {
        self.images
            .iter()
            .find(|(asset, _)| *asset == name)
            .map(|(_, image)| image)
    }
}
