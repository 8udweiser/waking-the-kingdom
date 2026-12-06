mod assets;
mod audio;
mod i18n;
mod model;
mod save;
mod sim;
mod state;
mod ui;

use rune::{AppSpec, KeyEvent, Tx};

use state::GameState;

fn setup(state: &mut GameState, waker: rune::Waker) {
    state.setup(waker);
}

fn poll(state: &mut GameState, now: f64, tx: &mut Tx) -> bool {
    state.poll(now, tx)
}

fn on_key(state: &mut GameState, event: &KeyEvent, tx: &mut Tx) -> bool {
    state.key_down(event, tx)
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {
    let mut spec = AppSpec::new(
        "Waking the Kingdom",
        (540.0, 960.0),
        GameState::default,
        ui::view,
    );
    spec.min_size = Some((360.0, 640.0));
    spec.setup = Some(setup);
    spec.poll = Some(poll);
    spec.on_key = Some(on_key);

    #[cfg(target_arch = "wasm32")]
    {
        if let Err(error) = rune::App::new(spec)
            .canvas_id("game-canvas")
            .font_url("assets/fonts/NotoSansJP-VF.ttf")
            .modifier_keys()
            .full_viewport()
            .try_run()
        {
            wasm_bindgen::throw_str(&format!("Waking the Kingdom failed to start: {error}"));
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        rune::App::new(spec)
            .font_url(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/fonts/NotoSansJP-VF.ttf"
            ))
            .modifier_keys()
            .run();
    }
}
