//! Start the game. All game code is in the library, where it is tested

use amino_acid_fighter::GamePlugin;
use bevy::asset::AssetMetaCheck;
use bevy::audio::AudioPlugin;
use bevy::prelude::*;

const HELP: &str = "AMINO ACID FIGHTER
------------------

Usage:

  amino_acid_fighter [arguments]

Without arguments, Amino Acid Fighter starts with default settings.

Arguments are:

  --help      show this text
  --no_music  run without music";

fn main() {
    let has_argument = |argument: &str| std::env::args().any(|a| a == argument);
    if has_argument("--help") {
        println!("{HELP}");
        return;
    }
    let mut plugins = DefaultPlugins
        // There are no '.meta' files, so do not let a web browser look for these
        .set(AssetPlugin {
            meta_check: AssetMetaCheck::Never,
            ..default()
        })
        .set(WindowPlugin {
            primary_window: Some(Window {
                title: "Amino Acid Fighter".to_string(),
                resolution: (600, 600).into(),
                // In a web browser, the game is as big as the page allows
                resizable: cfg!(target_arch = "wasm32"),
                // In a web browser, the game is drawn on this canvas
                canvas: Some("#amino_acid_fighter".to_string()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }),
            ..default()
        });
    if has_argument("--no_music") {
        // Then the sound card is not used at all
        plugins = plugins.disable::<AudioPlugin>();
    }
    App::new()
        .add_plugins(plugins)
        .add_plugins(GamePlugin)
        .run();
}
