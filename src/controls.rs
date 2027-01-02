//! The keys and gamepad buttons for the battle.
//! See the section 'Controls' of the requirements

use crate::app_state::AppState;
use crate::battle::{Action, Battle, MAX_NUMBER_OF_PLAYERS};
use bevy::prelude::*;

/// The number of frames before an action is repeated, when its key is held
const FRAMES_BEFORE_REPEAT: u32 = 30;

/// The number of frames between the repeats
const FRAMES_BETWEEN_REPEATS: u32 = 2;

/// The number of keys of a player, which form a square on the keyboard
pub const NUMBER_OF_KEYS: usize = 9;

/// The keys of the four players, per player from left to right, then from top to bottom
pub const KEYS: [[KeyCode; NUMBER_OF_KEYS]; MAX_NUMBER_OF_PLAYERS] = [
    [
        KeyCode::KeyQ,
        KeyCode::KeyW,
        KeyCode::KeyE,
        KeyCode::KeyA,
        KeyCode::KeyS,
        KeyCode::KeyD,
        KeyCode::KeyZ,
        KeyCode::KeyX,
        KeyCode::KeyC,
    ],
    [
        KeyCode::KeyR,
        KeyCode::KeyT,
        KeyCode::KeyY,
        KeyCode::KeyF,
        KeyCode::KeyG,
        KeyCode::KeyH,
        KeyCode::KeyV,
        KeyCode::KeyB,
        KeyCode::KeyN,
    ],
    [
        KeyCode::KeyU,
        KeyCode::KeyI,
        KeyCode::KeyO,
        KeyCode::KeyJ,
        KeyCode::KeyK,
        KeyCode::KeyL,
        KeyCode::KeyM,
        KeyCode::Comma,
        KeyCode::Period,
    ],
    [
        KeyCode::Numpad7,
        KeyCode::Numpad8,
        KeyCode::Numpad9,
        KeyCode::Numpad4,
        KeyCode::Numpad5,
        KeyCode::Numpad6,
        KeyCode::Numpad1,
        KeyCode::Numpad2,
        KeyCode::Numpad3,
    ],
];

/// What is printed on the keys of the four players. Those of player 4 are on the numpad
pub const KEY_LABELS: [[&str; NUMBER_OF_KEYS]; MAX_NUMBER_OF_PLAYERS] = [
    ["Q", "W", "E", "A", "S", "D", "Z", "X", "C"],
    ["R", "T", "Y", "F", "G", "H", "V", "B", "N"],
    ["U", "I", "O", "J", "K", "L", "M", ",", "."],
    ["7", "8", "9", "4", "5", "6", "1", "2", "3"],
];

/// What the keys of a player do, in the same order.
/// The keys in the corners are the action keys, of which only the first has an effect yet
pub const KEY_ACTIONS: [Option<Action>; NUMBER_OF_KEYS] = [
    Some(Action::UsePower),
    Some(Action::Accelerate),
    None,
    Some(Action::TurnLeft),
    Some(Action::Decelerate),
    Some(Action::TurnRight),
    None,
    Some(Action::Shoot),
    None,
];

/// The key of a player that does an action
///
/// # Panics
///
/// Panics if an action has no key, which a test checks
#[must_use]
pub fn get_key(player_index: usize, action: Action) -> KeyCode {
    let position = KEY_ACTIONS
        .iter()
        .position(|key_action| *key_action == Some(action))
        .expect("Each action has a key");
    KEYS[player_index][position]
}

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
    /// When holding its key, a laser shoots as soon as it is recharged
    /// and a power is not repeated
    fn step(&mut self, action: Action) -> bool {
        let is_new = std::mem::take(&mut self.is_new);
        if is_new || !self.is_pressed {
            self.frames = 0;
            return is_new;
        }
        if action == Action::Shoot {
            return true;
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
    keys: [[Hold; NUMBER_OF_KEYS]; MAX_NUMBER_OF_PLAYERS],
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
    for (hold, key) in holds
        .keys
        .iter_mut()
        .flatten()
        .zip(KEYS.into_iter().flatten())
    {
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
    for (player_index, key_holds) in holds.keys.iter_mut().enumerate() {
        for (hold, action) in key_holds.iter_mut().zip(KEY_ACTIONS) {
            if let Some(action) = action.filter(|action| hold.step(*action)) {
                battle.do_action(player_index, action);
            }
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
    use std::collections::HashSet;

    #[test]
    fn no_key_is_used_by_two_players() {
        let keys: HashSet<_> = KEYS.into_iter().flatten().collect();
        assert_eq!(keys.len(), MAX_NUMBER_OF_PLAYERS * NUMBER_OF_KEYS);
    }

    #[test]
    fn player_1_uses_the_keys_of_the_requirements() {
        assert_eq!(get_key(0, Action::Accelerate), KeyCode::KeyW);
        assert_eq!(get_key(0, Action::TurnLeft), KeyCode::KeyA);
        assert_eq!(get_key(0, Action::Decelerate), KeyCode::KeyS);
        assert_eq!(get_key(0, Action::TurnRight), KeyCode::KeyD);
        assert_eq!(get_key(0, Action::Shoot), KeyCode::KeyX);
        assert_eq!(get_key(0, Action::UsePower), KeyCode::KeyQ);
    }

    #[test]
    fn the_website_shows_the_keys_of_each_player() {
        let page = std::fs::read_to_string("docs/play.md").unwrap();
        for labels in KEY_LABELS {
            for row in labels.chunks(3) {
                let row = format!("| `{}` | `{}` | `{}` |", row[0], row[1], row[2]);
                assert!(page.contains(&row), "{row} is absent");
            }
        }
    }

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
        let actions = (0..60).filter(|_| hold.step(Action::TurnLeft)).count();
        assert_eq!(actions, 16);
    }

    #[test]
    fn a_held_key_shoots_each_frame() {
        let mut hold = Hold {
            is_new: true,
            is_pressed: true,
            frames: 0,
        };
        assert!((0..60).all(|_| hold.step(Action::Shoot)));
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
