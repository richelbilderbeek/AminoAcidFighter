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

/// Leave the game when `Escape` is pressed.
/// A web page cannot be quit, so there this goes back to the first screen
pub fn quit_with_escape(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        if cfg!(target_arch = "wasm32") {
            next_state.set_if_different(AppState::ChooseNumberOfPlayers);
        } else {
            exit.write(AppExit::Success);
        }
    }
}
