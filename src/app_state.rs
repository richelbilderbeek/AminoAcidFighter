//! The screens of the game

use bevy::prelude::*;

/// The screen that is shown
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, States)]
pub enum AppState {
    #[default]
    ChooseNumberOfPlayers,
    ChooseAminoAcids,
    Battle,
    Winner,
}

/// Can the game be quit? A web page cannot
#[derive(Clone, Copy, Debug, Eq, PartialEq, Resource)]
pub struct CanQuit(pub bool);

impl Default for CanQuit {
    fn default() -> Self {
        Self(cfg!(not(target_arch = "wasm32")))
    }
}

/// Leave the game when `Escape` is pressed.
/// If the game cannot be quit, this goes back to the first screen
pub fn quit_with_escape(
    keyboard: Res<ButtonInput<KeyCode>>,
    can_quit: Res<CanQuit>,
    mut exit: MessageWriter<AppExit>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        if can_quit.0 {
            exit.write(AppExit::Success);
        } else {
            next_state.set_if_different(AppState::ChooseNumberOfPlayers);
        }
    }
}
