//! Amino Acid Fighter: a game in which amino acids do battle.
//!
//! The rules of the game are in [`amino_acid`], [`battle`], [`bullet`], [`player`]
//! and [`power`]. The other modules show the game, using Bevy

pub mod amino_acid;
pub mod app_state;
pub mod battle;
pub mod battle_screen;
pub mod bullet;
pub mod controls;
pub mod dna;
pub mod drawing;
pub mod menus;
pub mod player;
pub mod power;

use bevy::camera::ScalingMode;
use bevy::prelude::*;

/// Everything of the game, except for its window
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        let font = app
            .world()
            .resource::<AssetServer>()
            .load("fonts/LiberationSans-Regular.ttf");
        app.insert_resource(drawing::GameFont(font))
            .insert_resource(ClearColor(Color::BLACK))
            .init_state::<app_state::AppState>()
            .add_plugins((
                menus::MenusPlugin,
                controls::ControlsPlugin,
                battle_screen::BattleScreenPlugin,
            ))
            .add_systems(Startup, spawn_camera);
    }
}

/// Spawn a camera that shows the complete world, also in a bigger window
fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: battle::WORLD_SIZE as f32,
                min_height: battle::WORLD_SIZE as f32,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}
