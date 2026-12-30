//! The keys and gamepad buttons for the battle.
//! See the section 'Battle screen' of the requirements

use crate::app_state::AppState;
use crate::battle::{Action, Battle};
use bevy::prelude::*;

/// The number of frames before an action is repeated, when its key is held
const FRAMES_BEFORE_REPEAT: u32 = 30;

/// The number of frames between the repeats
const FRAMES_BETWEEN_REPEATS: u32 = 2;

/// The keys of player 1 and 2: the index of the player, the key and its action
pub const KEYS: [(usize, KeyCode, Action); 12] = [
    (0, KeyCode::ArrowUp, Action::Accelerate),
    (0, KeyCode::ArrowDown, Action::Decelerate),
    (0, KeyCode::ArrowLeft, Action::TurnLeft),
    (0, KeyCode::ArrowRight, Action::TurnRight),
    (0, KeyCode::Space, Action::Shoot),
    (0, KeyCode::ShiftRight, Action::UsePower),
    (1, KeyCode::KeyW, Action::Accelerate),
    (1, KeyCode::KeyS, Action::Decelerate),
    (1, KeyCode::KeyA, Action::TurnLeft),
    (1, KeyCode::KeyD, Action::TurnRight),
    (1, KeyCode::KeyX, Action::Shoot),
    (1, KeyCode::KeyQ, Action::UsePower),
];

/// The buttons of the gamepads of player 3 and 4
pub const BUTTONS: [(GamepadButton, Action); 6] = [
    (GamepadButton::North, Action::Accelerate),
    (GamepadButton::South, Action::Decelerate),
    (GamepadButton::West, Action::TurnLeft),
    (GamepadButton::East, Action::TurnRight),
    (GamepadButton::LeftTrigger, Action::Shoot),
    (GamepadButton::RightTrigger, Action::UsePower),
];

/// The index of the player that uses the first gamepad
pub const FIRST_GAMEPAD_PLAYER: usize = 2;

/// For how many frames is a key or button held?
#[derive(Clone, Copy, Default)]
struct Hold {
    /// Pressed since the last frame, even if it is released already
    is_new: bool,
    is_pressed: bool,
    frames: u32,
}

impl Hold {
    /// Let one frame pass. Returns if the action must be done.
    /// A power is not repeated when holding its key
    fn step(&mut self, action: Action) -> bool {
        let is_new = std::mem::take(&mut self.is_new);
        if is_new || !self.is_pressed {
            self.frames = 0;
            return is_new;
        }
        self.frames += 1;
        action != Action::UsePower
            && self.frames >= FRAMES_BEFORE_REPEAT
            && (self.frames - FRAMES_BEFORE_REPEAT).is_multiple_of(FRAMES_BETWEEN_REPEATS)
    }
}

/// The keys and buttons that are held
#[derive(Default, Resource)]
pub struct Holds {
    keys: [Hold; KEYS.len()],
    buttons: [[Hold; BUTTONS.len()]; 2],
}

/// The gamepads, in the order in which these were connected
#[must_use]
pub fn sort_gamepads<'a>(gamepads: &'a Query<(Entity, &Gamepad)>) -> Vec<&'a Gamepad> {
    let mut gamepads: Vec<_> = gamepads.iter().collect();
    gamepads.sort_by_key(|(entity, _)| entity.index_u32());
    gamepads.into_iter().map(|(_, gamepad)| gamepad).collect()
}

/// Remember the keys and buttons pressed. This is done each time the screen is drawn,
/// so that also a very short press is noticed
fn read_controls(
    mut holds: ResMut<Holds>,
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<(Entity, &Gamepad)>,
) {
    for (hold, (_, key, _)) in holds.keys.iter_mut().zip(KEYS) {
        hold.is_new |= keyboard.just_pressed(key);
        hold.is_pressed = keyboard.pressed(key);
    }
    let gamepads = sort_gamepads(&gamepads);
    for (gamepad_index, button_holds) in holds.buttons.iter_mut().enumerate() {
        let gamepad = gamepads.get(gamepad_index);
        for (hold, (button, _)) in button_holds.iter_mut().zip(BUTTONS) {
            hold.is_new |= gamepad.is_some_and(|gamepad| gamepad.just_pressed(button));
            hold.is_pressed = gamepad.is_some_and(|gamepad| gamepad.pressed(button));
        }
    }
}

/// Let the players do the actions of the keys and buttons
fn do_actions(mut holds: ResMut<Holds>, mut battle: ResMut<Battle>) {
    for (hold, (player_index, _, action)) in holds.keys.iter_mut().zip(KEYS) {
        if hold.step(action) {
            battle.do_action(player_index, action);
        }
    }
    for (gamepad_index, button_holds) in holds.buttons.iter_mut().enumerate() {
        for (hold, (_, action)) in button_holds.iter_mut().zip(BUTTONS) {
            if hold.step(action) {
                battle.do_action(FIRST_GAMEPAD_PLAYER + gamepad_index, action);
            }
        }
    }
}

/// Forget the keys and buttons pressed before the battle
fn reset_holds(mut holds: ResMut<Holds>) {
    *holds = Holds::default();
}

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Holds>()
            .add_systems(OnEnter(AppState::Battle), reset_holds)
            .add_systems(
                PreUpdate,
                read_controls
                    .after(bevy::input::InputSystems)
                    .run_if(in_state(AppState::Battle)),
            )
            .add_systems(
                FixedUpdate,
                do_actions
                    .before(crate::battle_screen::step_battle)
                    .run_if(in_state(AppState::Battle)),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_press_does_the_action_once() {
        let mut hold = Hold {
            is_new: true,
            ..default()
        };
        assert!(hold.step(Action::Shoot));
        assert!(!hold.step(Action::Shoot));
    }

    #[test]
    fn a_held_key_repeats_the_action() {
        let mut hold = Hold {
            is_new: true,
            is_pressed: true,
            frames: 0,
        };
        let actions = (0..60).filter(|_| hold.step(Action::Shoot)).count();
        assert_eq!(actions, 16);
    }

    #[test]
    fn a_held_key_does_not_repeat_the_power() {
        let mut hold = Hold {
            is_new: true,
            is_pressed: true,
            frames: 0,
        };
        let actions = (0..60).filter(|_| hold.step(Action::UsePower)).count();
        assert_eq!(actions, 1);
    }
}
