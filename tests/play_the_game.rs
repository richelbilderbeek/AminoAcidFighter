//! Play the game from screen to screen, without a window

use amino_acid_fighter::GamePlugin;
use amino_acid_fighter::amino_acid::AminoAcid;
use amino_acid_fighter::app_state::{AppState, CanQuit};
use amino_acid_fighter::battle::{Action, Battle, Outcome};
use amino_acid_fighter::battle_screen::{
    BattleOutcome, CeaseFireText, CrosshairImage, LaserImage, PropulsionImage, ShieldImage,
    SwingImage, WeakSpotImage,
};
use amino_acid_fighter::controls::{KEY_LABELS, KEYS, get_key};
use amino_acid_fighter::dna::Nucleotide;
use amino_acid_fighter::drawing::player_color;
use amino_acid_fighter::menus::{Choosers, ChosenAminoAcids, Music};
use bevy::input::gamepad::{
    GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent, RawGamepadEvent,
};
use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
use bevy::input::{ButtonState, InputPlugin};
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

/// A game without a window, in which each update is one frame of the battle
fn create_app() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        InputPlugin,
        AssetPlugin::default(),
    ))
    .init_asset::<Image>()
    .init_asset::<Font>()
    .init_asset::<AudioSource>()
    .init_asset::<Mesh>()
    .init_asset::<ColorMaterial>()
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / 60.0,
    )))
    .add_plugins(GamePlugin);
    // The first update starts the clock
    app.update();
    app.update();
    app
}

fn state(app: &App) -> AppState {
    *app.world().resource::<State<AppState>>().get()
}

/// Send a key to the game, as a keyboard does, then let one frame pass
fn send_key(app: &mut App, key_code: KeyCode, state: ButtonState) {
    app.world_mut().write_message(KeyboardInput {
        key_code,
        logical_key: Key::Unidentified(NativeKey::Unidentified),
        state,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    app.update();
}

/// Press and release a key
fn press(app: &mut App, key: KeyCode) {
    send_key(app, key, ButtonState::Pressed);
    send_key(app, key, ButtonState::Released);
    app.update();
}

fn connect_gamepad(app: &mut App) -> Entity {
    let gamepad = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(GamepadConnectionEvent::new(
        gamepad,
        GamepadConnection::Connected {
            name: "Test gamepad".to_string(),
            vendor_id: None,
            product_id: None,
        },
    ));
    app.update();
    gamepad
}

/// Press and release a button of a gamepad
fn press_button(app: &mut App, gamepad: Entity, button: GamepadButton) {
    for value in [1.0, 0.0] {
        app.world_mut()
            .write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
                gamepad, button, value,
            )));
        app.update();
    }
    app.update();
}

fn count<T: Component>(app: &mut App) -> usize {
    let mut query = app.world_mut().query_filtered::<(), With<T>>();
    query.iter(app.world()).count()
}

fn chosen(app: &App) -> &[AminoAcid] {
    &app.world().resource::<ChosenAminoAcids>().0
}

fn battle(app: &App) -> &Battle {
    app.world().resource::<Battle>()
}

/// Is this text on the screen?
fn has_text(app: &mut App, text: &str) -> bool {
    let mut query = app.world_mut().query::<&Text2d>();
    query.iter(app.world()).any(|t| t.0 == text)
}

fn start_battle(app: &mut App) {
    press(app, KeyCode::Space);
    press(app, KeyCode::Space);
    assert_eq!(state(app), AppState::Battle);
}

#[test]
fn the_number_of_players_goes_from_two_to_four() {
    let mut app = create_app();
    assert_eq!(state(&app), AppState::ChooseNumberOfPlayers);
    assert!(has_text(&mut app, "Start Game With"));
    assert!(has_text(&mut app, "2 Players"));
    for expected in ["3 Players", "4 Players", "4 Players"] {
        press(&mut app, KeyCode::ArrowUp);
        assert!(has_text(&mut app, expected));
    }
    for expected in ["3 Players", "2 Players", "2 Players"] {
        press(&mut app, KeyCode::ArrowDown);
        assert!(has_text(&mut app, expected));
    }
}

#[test]
fn player_1_and_2_choose_their_amino_acid_with_the_keyboard() {
    let mut app = create_app();
    press(&mut app, KeyCode::Space);
    assert_eq!(state(&app), AppState::ChooseAminoAcids);
    press(&mut app, KeyCode::KeyS);
    press(&mut app, KeyCode::KeyS);
    press(&mut app, KeyCode::KeyW);
    press(&mut app, KeyCode::KeyG);
    press(&mut app, KeyCode::KeyG);
    assert_eq!(chosen(&app), [AminoAcid::Arginine, AminoAcid::Asparagine]);
    assert!(has_text(&mut app, "Asparagine"));
    press(&mut app, KeyCode::KeyT);
    assert_eq!(chosen(&app), [AminoAcid::Arginine, AminoAcid::Arginine]);
}

#[test]
fn the_screen_to_choose_the_amino_acids_has_a_black_background() {
    let mut app = create_app();
    press(&mut app, KeyCode::Space);
    assert_eq!(state(&app), AppState::ChooseAminoAcids);
    assert_eq!(app.world().resource::<ClearColor>().0, Color::BLACK);
}

/// The DNA triplet of a player, as letters
fn triplet(app: &App, player_index: usize) -> String {
    let triplet = app.world().resource::<Choosers>().0[player_index].triplet;
    triplet.0.map(Nucleotide::letter).concat()
}

#[test]
fn players_choose_their_amino_acid_by_dna_triplet() {
    let mut app = create_app();
    press(&mut app, KeyCode::Space);
    assert_eq!(triplet(&app, 0), "GCA");
    // Player 1 changes the second letter to G, then the third to T
    press(&mut app, KeyCode::KeyD);
    press(&mut app, KeyCode::KeyD);
    press(&mut app, KeyCode::KeyS);
    assert_eq!(triplet(&app, 0), "GGA");
    assert_eq!(chosen(&app)[0], AminoAcid::Glycine);
    assert!(has_text(&mut app, "Glycine"));
    press(&mut app, KeyCode::KeyD);
    press(&mut app, KeyCode::KeyW);
    assert_eq!(triplet(&app, 0), "GGT");
    assert!(has_text(&mut app, "T"));
    // Player 2 changes the first letter to T, then goes back to choosing by name
    press(&mut app, KeyCode::KeyH);
    press(&mut app, KeyCode::KeyG);
    assert_eq!(triplet(&app, 1), "TCA");
    assert_eq!(chosen(&app)[1], AminoAcid::Serine);
    press(&mut app, KeyCode::KeyF);
    press(&mut app, KeyCode::KeyG);
    assert_eq!(chosen(&app)[1], AminoAcid::Threonine);
    assert_eq!(triplet(&app, 1), "ACA");
    press(&mut app, KeyCode::Space);
    let players = battle(&app).players();
    assert_eq!(players[0].amino_acid, AminoAcid::Glycine);
    assert_eq!(players[1].amino_acid, AminoAcid::Threonine);
}

#[test]
fn player_3_and_4_use_a_gamepad() {
    let mut app = create_app();
    let gamepad_3 = connect_gamepad(&mut app);
    let gamepad_4 = connect_gamepad(&mut app);
    press(&mut app, KeyCode::ArrowUp);
    press(&mut app, KeyCode::ArrowUp);
    press(&mut app, KeyCode::Space);
    press_button(&mut app, gamepad_3, GamepadButton::South);
    press_button(&mut app, gamepad_4, GamepadButton::South);
    press_button(&mut app, gamepad_4, GamepadButton::South);
    press_button(&mut app, gamepad_4, GamepadButton::South);
    press_button(&mut app, gamepad_4, GamepadButton::North);
    assert_eq!(
        chosen(&app)[2..],
        [AminoAcid::Arginine, AminoAcid::Asparagine]
    );
    press(&mut app, KeyCode::Space);
    press_button(&mut app, gamepad_3, GamepadButton::North);
    assert!(battle(&app).players()[2].speed_x > 0.0);
    app.world_mut()
        .write_message(RawGamepadEvent::Button(RawGamepadButtonChangedEvent::new(
            gamepad_4,
            GamepadButton::LeftTrigger,
            1.0,
        )));
    app.update();
    app.update();
    assert!(battle(&app).players()[3].is_shooting());
}

#[test]
fn the_music_plays_until_the_battle() {
    let mut app = create_app();
    assert_eq!(count::<Music>(&mut app), 1);
    press(&mut app, KeyCode::Space);
    assert_eq!(count::<Music>(&mut app), 1);
    press(&mut app, KeyCode::Space);
    assert_eq!(count::<Music>(&mut app), 0);
}

#[test]
fn the_battle_has_a_black_background() {
    let mut app = create_app();
    start_battle(&mut app);
    assert_eq!(app.world().resource::<ClearColor>().0, Color::BLACK);
}

#[test]
fn four_players_can_play_on_the_same_keyboard() {
    let mut app = create_app();
    press(&mut app, KeyCode::ArrowUp);
    press(&mut app, KeyCode::ArrowUp);
    press(&mut app, KeyCode::Space);
    // Player 3 and 4 go to the second and third amino acid
    press(&mut app, KeyCode::KeyK);
    press(&mut app, KeyCode::Numpad5);
    press(&mut app, KeyCode::Numpad5);
    assert_eq!(
        chosen(&app)[2..],
        [AminoAcid::Arginine, AminoAcid::Asparagine]
    );
    press(&mut app, KeyCode::Space);
    // All players shoot and accelerate at the same time
    for player_index in 0..4 {
        for action in [Action::Shoot, Action::Accelerate] {
            send_key(
                &mut app,
                get_key(player_index, action),
                ButtonState::Pressed,
            );
        }
    }
    app.update();
    let players = battle(&app).players();
    assert!(players.iter().all(|p| p.is_shooting() && p.speed_x > 0.0));
}

#[test]
fn the_keys_are_shown_when_choosing_the_amino_acids() {
    let mut app = create_app();
    press(&mut app, KeyCode::ArrowUp);
    press(&mut app, KeyCode::ArrowUp);
    press(&mut app, KeyCode::Space);
    for label in KEY_LABELS.into_iter().flatten() {
        assert!(has_text(&mut app, label), "{label} is not shown");
    }
}

/// The players of which the lasers, or crosshairs, are visible
fn visible<T: Component>(app: &mut App, get_index: fn(&T) -> usize) -> Vec<usize> {
    let mut query = app.world_mut().query::<(&T, &Visibility)>();
    let mut indices: Vec<_> = query
        .iter(app.world())
        .filter(|(_, visibility)| **visibility != Visibility::Hidden)
        .map(|(image, _)| get_index(image))
        .collect();
    indices.sort_unstable();
    indices.dedup();
    indices
}

#[test]
fn each_player_has_its_own_color() {
    let mut app = create_app();
    press(&mut app, KeyCode::ArrowUp);
    press(&mut app, KeyCode::ArrowUp);
    start_battle(&mut app);
    let world = app.world_mut();
    let mut weak_spots = world.query::<(&WeakSpotImage, &MeshMaterial2d<ColorMaterial>)>();
    let mut crosshairs = world.query::<(&CrosshairImage, &Sprite)>();
    let mut lasers = world.query::<(&LaserImage, &Sprite)>();
    let materials = world.resource::<Assets<ColorMaterial>>();
    for (weak_spot, material) in weak_spots.iter(world) {
        let color = materials.get(&material.0).unwrap().color;
        assert_eq!(color, player_color(weak_spot.0));
    }
    for (crosshair, sprite) in crosshairs.iter(world) {
        assert_eq!(sprite.color, player_color(crosshair.0));
    }
    for (laser, sprite) in lasers.iter(world) {
        assert_eq!(sprite.color, player_color(laser.0));
    }
    for index in 1..4 {
        assert!((0..index).all(|other| player_color(other) != player_color(index)));
    }
}

#[test]
fn a_laser_is_shown_when_shooting() {
    let mut app = create_app();
    start_battle(&mut app);
    app.update();
    let get_laser = |laser: &LaserImage| laser.0;
    let get_crosshair = |crosshair: &CrosshairImage| crosshair.0;
    assert_eq!(visible(&mut app, get_laser), [0; 0]);
    assert_eq!(visible(&mut app, get_crosshair), [0, 1]);
    press(&mut app, KeyCode::KeyX);
    assert_eq!(visible(&mut app, get_laser), [0]);
    for _ in 0..30 {
        app.update();
    }
    assert_eq!(visible(&mut app, get_laser), [0; 0]);
    // In a cease fire, only the player that uses it has a crosshair
    press(&mut app, KeyCode::KeyQ);
    assert_eq!(visible(&mut app, get_crosshair), [0]);
}

#[test]
fn the_propulsion_is_shown_when_accelerating() {
    let mut app = create_app();
    start_battle(&mut app);
    let get_propulsion = |propulsion: &PropulsionImage| propulsion.0;
    assert_eq!(visible(&mut app, get_propulsion), [0; 0]);
    press(&mut app, KeyCode::KeyT);
    assert_eq!(visible(&mut app, get_propulsion), [1]);
}

#[test]
fn a_hidden_fighter_is_chosen_by_its_dna_triplet() {
    let mut app = create_app();
    press(&mut app, KeyCode::Space);
    // From GCA to TCA to TAA
    press(&mut app, KeyCode::KeyD);
    press(&mut app, KeyCode::KeyS);
    press(&mut app, KeyCode::KeyD);
    press(&mut app, KeyCode::KeyW);
    assert_eq!(triplet(&app, 0), "TAA");
    assert_eq!(chosen(&app)[0], AminoAcid::Gaba);
    assert!(has_text(&mut app, "GABA"));
}

#[test]
fn a_swing_is_shown_until_it_is_turned_off() {
    let mut app = create_app();
    app.world_mut().resource_mut::<ChosenAminoAcids>().0[0] = AminoAcid::Cysteine;
    start_battle(&mut app);
    let get_swing = |swing: &SwingImage| swing.0;
    assert_eq!(visible(&mut app, get_swing), [0; 0]);
    press(&mut app, KeyCode::KeyQ);
    assert_eq!(visible(&mut app, get_swing), [0]);
    press(&mut app, KeyCode::KeyQ);
    assert_eq!(visible(&mut app, get_swing), [0; 0]);
}

#[test]
fn a_shield_is_shown() {
    let mut app = create_app();
    press(&mut app, KeyCode::Space);
    // Player 1 goes to phenylalanine
    for _ in 0..13 {
        press(&mut app, KeyCode::KeyS);
    }
    assert_eq!(chosen(&app)[0], AminoAcid::Phenylalanine);
    press(&mut app, KeyCode::Space);
    let get_shield = |shield: &ShieldImage| shield.0;
    assert_eq!(visible(&mut app, get_shield), [0; 0]);
    press(&mut app, KeyCode::KeyQ);
    assert_eq!(visible(&mut app, get_shield), [0]);
}

#[test]
fn a_cease_fire_is_shown() {
    let mut app = create_app();
    start_battle(&mut app);
    let get_visibility = |app: &mut App| {
        *app.world_mut()
            .query_filtered::<&Visibility, With<CeaseFireText>>()
            .single(app.world())
            .unwrap()
    };
    assert_eq!(get_visibility(&mut app), Visibility::Hidden);
    press(&mut app, KeyCode::KeyQ);
    assert_eq!(get_visibility(&mut app), Visibility::Inherited);
    for _ in 0..300 {
        app.update();
    }
    assert_eq!(get_visibility(&mut app), Visibility::Hidden);
}

#[test]
fn the_cease_fire_text_has_the_color_of_the_player_that_uses_it() {
    let mut app = create_app();
    press(&mut app, KeyCode::Space);
    assert_eq!(chosen(&app), [AminoAcid::Alanine; 2]);
    press(&mut app, KeyCode::Space);
    let get_color = |app: &mut App| {
        app.world_mut()
            .query_filtered::<&TextColor, With<CeaseFireText>>()
            .single(app.world())
            .unwrap()
            .0
    };
    press(&mut app, KeyCode::KeyR);
    assert_eq!(get_color(&mut app), player_color(1));
    // When both players use a cease fire, the text belongs to neither
    press(&mut app, KeyCode::KeyQ);
    assert_eq!(get_color(&mut app), Color::WHITE);
}

#[test]
fn a_battle_can_be_won_and_a_new_game_started() {
    let mut app = create_app();
    start_battle(&mut app);
    // Player 1 shoots at the weak spot of player 2, that is almost dead
    let mut players = battle(&app).players().to_vec();
    let (crosshair_x, crosshair_y) = players[0].lasers()[0].crosshair;
    let (weak_spot_x, weak_spot_y) = players[1].weak_spot();
    players[1].x += crosshair_x - weak_spot_x;
    players[1].y += crosshair_y - weak_spot_y;
    players[1].hit_points = 0.01;
    app.insert_resource(Battle::with_players(players));
    app.update();
    assert_eq!(state(&app), AppState::Battle);
    press(&mut app, KeyCode::KeyX);
    app.update();
    assert_eq!(state(&app), AppState::Winner);
    assert_eq!(
        app.world().resource::<BattleOutcome>().0,
        Outcome::Winner(0)
    );
    app.update();
    assert!(has_text(&mut app, "Player 1 wins!"));
    assert_eq!(count::<LaserImage>(&mut app), 0);
    // The keys of the players do not skip the winner screen
    for key in KEYS.into_iter().flatten() {
        press(&mut app, key);
    }
    assert_eq!(state(&app), AppState::Winner);
    press(&mut app, KeyCode::Space);
    assert_eq!(state(&app), AppState::ChooseNumberOfPlayers);
    assert_eq!(count::<Music>(&mut app), 1);
}

#[test]
fn escape_quits() {
    let mut app = create_app();
    send_key(&mut app, KeyCode::Escape, ButtonState::Pressed);
    assert_eq!(app.should_exit(), Some(AppExit::Success));
}

#[test]
fn escape_goes_to_the_first_screen_in_a_web_browser() {
    let mut app = create_app();
    app.insert_resource(CanQuit(false));
    start_battle(&mut app);
    press(&mut app, KeyCode::Escape);
    assert_eq!(state(&app), AppState::ChooseNumberOfPlayers);
    assert_eq!(app.should_exit(), None);
}
