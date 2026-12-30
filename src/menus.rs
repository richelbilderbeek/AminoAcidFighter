//! The screens to choose the number of players and the amino acids

use crate::amino_acid::AminoAcid;
use crate::app_state::{AppState, CanQuit, quit_with_escape};
use crate::battle::{Battle, MAX_NUMBER_OF_PLAYERS, MIN_NUMBER_OF_PLAYERS, create_players};
use crate::controls::{FIRST_GAMEPAD_PLAYER, sort_gamepads};
use crate::drawing::{
    GameFont, create_amino_acid_image, create_text, player_color, to_image_rotation, to_translation,
};
use bevy::audio::Volume;
use bevy::prelude::*;

/// The background of the screen to choose the amino acids.
/// The bonds in the images are black, hence would be invisible on black
const AMINO_ACIDS_BACKGROUND: Color = Color::srgb(0.5, 0.5, 0.5);

/// The amino acids chosen, one per player
#[derive(Clone, Debug, PartialEq, Resource)]
pub struct ChosenAminoAcids(pub Vec<AminoAcid>);

impl Default for ChosenAminoAcids {
    fn default() -> Self {
        Self(vec![AminoAcid::Alanine; MIN_NUMBER_OF_PLAYERS])
    }
}

/// The text with the number of players
#[derive(Component)]
struct NumberOfPlayersText;

/// The text with the name of the amino acid of a player
#[derive(Component)]
struct AminoAcidText(usize);

/// The image of the amino acid of a player
#[derive(Component)]
struct AminoAcidImage(usize);

/// The Amino Acid Fighter tune
#[derive(Component)]
pub struct Music;

/// The text for a number of players
fn describe_number_of_players(number_of_players: usize) -> String {
    format!("{number_of_players} Players")
}

fn spawn_number_of_players_screen(
    mut commands: Commands,
    chosen: Res<ChosenAminoAcids>,
    font: Res<GameFont>,
) {
    let on_exit = DespawnOnExit(AppState::ChooseNumberOfPlayers);
    let number_of_players = chosen.0.len();
    commands.spawn((
        on_exit.clone(),
        create_text("Start Game With", (75.0, 150.0), 60.0, Color::WHITE, &font),
    ));
    commands.spawn((
        on_exit.clone(),
        NumberOfPlayersText,
        create_text(
            describe_number_of_players(number_of_players),
            (200.0, 250.0),
            50.0,
            player_color(number_of_players - MIN_NUMBER_OF_PLAYERS),
            &font,
        ),
    ));
    commands.spawn((
        on_exit,
        create_text(
            "Up and down: choose, space: continue",
            (130.0, 540.0),
            20.0,
            Color::WHITE,
            &font,
        ),
    ));
}

fn choose_number_of_players(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut chosen: ResMut<ChosenAminoAcids>,
    mut next_state: ResMut<NextState<AppState>>,
    text: Single<(&mut Text2d, &mut TextColor), With<NumberOfPlayersText>>,
) {
    let mut number_of_players = chosen.0.len();
    if keyboard.just_pressed(KeyCode::ArrowUp) {
        number_of_players = (number_of_players + 1).min(MAX_NUMBER_OF_PLAYERS);
    }
    if keyboard.just_pressed(KeyCode::ArrowDown) {
        number_of_players = (number_of_players - 1).max(MIN_NUMBER_OF_PLAYERS);
    }
    if number_of_players != chosen.0.len() {
        chosen.0.resize(number_of_players, AminoAcid::Alanine);
        let (mut text, mut color) = text.into_inner();
        text.0 = describe_number_of_players(number_of_players);
        color.0 = player_color(number_of_players - MIN_NUMBER_OF_PLAYERS);
    }
    if keyboard.just_pressed(KeyCode::Space) {
        next_state.set(AppState::ChooseAminoAcids);
    }
}

/// The keys of a player, to choose an amino acid and in the battle
fn describe_controls(player_index: usize) -> &'static str {
    match player_index {
        0 => "Choose: up and down\nMove: arrow keys\nShoot: space\nPower: right shift",
        1 => "Choose: W and S\nMove: W, A, S and D\nShoot: X\nPower: Q",
        _ => {
            "Choose: Y and A on a gamepad\nMove: Y, A, X and B\nShoot: left shoulder\nPower: right shoulder"
        }
    }
}

fn spawn_amino_acids_screen(
    mut commands: Commands,
    chosen: Res<ChosenAminoAcids>,
    font: Res<GameFont>,
    asset_server: Res<AssetServer>,
    mut background: ResMut<ClearColor>,
) {
    background.0 = AMINO_ACIDS_BACKGROUND;
    let on_exit = DespawnOnExit(AppState::ChooseAminoAcids);
    commands.spawn((
        on_exit.clone(),
        create_text(
            "Choose Your Amino Acid",
            (140.0, 265.0),
            30.0,
            Color::WHITE,
            &font,
        ),
    ));
    commands.spawn((
        on_exit.clone(),
        create_text("Space: fight!", (243.0, 305.0), 20.0, Color::WHITE, &font),
    ));
    let player_text_positions = [(10.0, 5.0), (350.0, 5.0), (10.0, 545.0), (350.0, 545.0)];
    let name_positions = [(10.0, 50.0), (350.0, 50.0), (10.0, 500.0), (350.0, 500.0)];
    let controls_positions = [(10.0, 185.0), (350.0, 185.0), (10.0, 350.0), (350.0, 350.0)];
    for (index, player) in create_players(&chosen.0).iter().enumerate() {
        let color = player_color(index);
        commands.spawn((
            on_exit.clone(),
            create_text(
                format!("Player {}", index + 1),
                player_text_positions[index],
                35.0,
                color,
                &font,
            ),
        ));
        commands.spawn((
            on_exit.clone(),
            AminoAcidText(index),
            create_text(
                player.amino_acid.name(),
                name_positions[index],
                35.0,
                color,
                &font,
            ),
        ));
        commands.spawn((
            on_exit.clone(),
            create_text(
                describe_controls(index),
                controls_positions[index],
                15.0,
                Color::WHITE,
                &font,
            ),
        ));
        commands.spawn((
            on_exit.clone(),
            AminoAcidImage(index),
            create_amino_acid_image(player.amino_acid, &asset_server),
            Transform::from_translation(to_translation(player.x, player.y, 5.0))
                .with_rotation(to_image_rotation(player.rotation)),
        ));
    }
}

fn choose_amino_acids(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<(Entity, &Gamepad)>,
    mut chosen: ResMut<ChosenAminoAcids>,
    mut next_state: ResMut<NextState<AppState>>,
    asset_server: Res<AssetServer>,
    mut texts: Query<(&AminoAcidText, &mut Text2d)>,
    images: Query<(Entity, &AminoAcidImage)>,
) {
    let gamepads = sort_gamepads(&gamepads);
    for (index, amino_acid) in chosen.0.iter_mut().enumerate() {
        let (go_previous, go_next) = match index {
            0 => (
                keyboard.just_pressed(KeyCode::ArrowUp),
                keyboard.just_pressed(KeyCode::ArrowDown),
            ),
            1 => (
                keyboard.just_pressed(KeyCode::KeyW),
                keyboard.just_pressed(KeyCode::KeyS),
            ),
            _ => gamepads
                .get(index - FIRST_GAMEPAD_PLAYER)
                .map_or((false, false), |gamepad| {
                    (
                        gamepad.just_pressed(GamepadButton::North),
                        gamepad.just_pressed(GamepadButton::South),
                    )
                }),
        };
        let before = *amino_acid;
        if go_previous {
            *amino_acid = amino_acid.previous();
        }
        if go_next {
            *amino_acid = amino_acid.next();
        }
        if *amino_acid != before {
            for (_, mut text) in texts.iter_mut().filter(|(text, _)| text.0 == index) {
                text.0 = amino_acid.name().to_string();
            }
            for (entity, _) in images.iter().filter(|(_, image)| image.0 == index) {
                commands
                    .entity(entity)
                    .insert(create_amino_acid_image(*amino_acid, &asset_server));
            }
        }
    }
    if keyboard.just_pressed(KeyCode::Space) {
        commands.insert_resource(Battle::new(&chosen.0));
        next_state.set(AppState::Battle);
    }
}

fn reset_background(mut background: ResMut<ClearColor>) {
    background.0 = Color::BLACK;
}

/// Start the music, if it does not play already
fn start_music(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    music: Query<(), With<Music>>,
) {
    if music.is_empty() {
        commands.spawn((
            Music,
            AudioPlayer::new(asset_server.load("amino_acid_fighter_tune.ogg")),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.5)),
        ));
    }
}

fn stop_music(mut commands: Commands, music: Query<Entity, With<Music>>) {
    for entity in &music {
        commands.entity(entity).despawn();
    }
}

pub struct MenusPlugin;

impl Plugin for MenusPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ChosenAminoAcids>()
            .init_resource::<CanQuit>()
            .add_systems(
                OnEnter(AppState::ChooseNumberOfPlayers),
                (
                    spawn_number_of_players_screen,
                    // Without a sound card in use, there is no music to start
                    start_music.run_if(resource_exists::<Assets<AudioSource>>),
                ),
            )
            .add_systems(
                OnEnter(AppState::ChooseAminoAcids),
                spawn_amino_acids_screen,
            )
            .add_systems(OnExit(AppState::ChooseAminoAcids), reset_background)
            .add_systems(OnEnter(AppState::Battle), stop_music)
            .add_systems(
                Update,
                (
                    choose_number_of_players.run_if(in_state(AppState::ChooseNumberOfPlayers)),
                    choose_amino_acids.run_if(in_state(AppState::ChooseAminoAcids)),
                    quit_with_escape,
                ),
            );
    }
}
