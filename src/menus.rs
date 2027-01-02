//! The screens to choose the number of players and the amino acids

use crate::amino_acid::AminoAcid;
use crate::app_state::{AppState, CanQuit, quit_with_escape};
use crate::battle::{Action, Battle, MAX_NUMBER_OF_PLAYERS, MIN_NUMBER_OF_PLAYERS, create_players};
use crate::controls::{FIRST_GAMEPAD_PLAYER, KEY_ACTIONS, KEY_LABELS, get_key, sort_gamepads};
use crate::dna::{Nucleotide, Triplet};
use crate::drawing::{
    GameFont, create_amino_acid_image, create_text, player_color, to_image_rotation, to_translation,
};
use bevy::audio::Volume;
use bevy::prelude::*;
use bevy::sprite::Anchor;

/// The number of things a player can select: the name of its amino acid
/// and the three letters of its DNA triplet
const NUMBER_OF_FIELDS: usize = 4;

/// The top-left of the names of the amino acids
const NAME_POSITIONS: [(f64, f64); 4] =
    [(10.0, 50.0), (350.0, 50.0), (10.0, 500.0), (350.0, 500.0)];

/// The top-left of the DNA triplets
const TRIPLET_POSITIONS: [(f64, f64); 4] = [
    (225.0, 130.0),
    (522.0, 130.0),
    (225.0, 430.0),
    (522.0, 430.0),
];

/// The centers of the amino acids
const IMAGE_POSITIONS: [(f64, f64); 4] =
    [(88.0, 144.0), (428.0, 144.0), (88.0, 458.0), (428.0, 458.0)];

/// The rotation of the amino acids in this screen, in degrees.
/// This lays the long ones on their side, so that they fit
const IMAGE_ROTATION_IN_MENU: f64 = 60.0;

/// An amino acid that is longer than this from its center, in pixels,
/// is made smaller, so that it fits. This is only so for pyrrolysine
const MAX_IMAGE_HEIGHT: f32 = 90.0;

/// The top-left of the icons of the keys
const KEY_ICON_POSITIONS: [(f64, f64); 4] =
    [(10.0, 188.0), (350.0, 188.0), (10.0, 340.0), (350.0, 340.0)];

/// The width and height of the icon of a key, in pixels
const KEY_ICON_SIZE: (f64, f64) = (46.0, 23.0);

/// The distance between the icons of the keys, in pixels
const KEY_ICON_GAP: f64 = 2.0;

/// The index of the player that uses the numpad
const NUMPAD_PLAYER: usize = 3;

/// The distance between the letters of a DNA triplet, in pixels
const LETTER_DISTANCE: f64 = 25.0;

/// The amino acids chosen, one per player
#[derive(Clone, Debug, PartialEq, Resource)]
pub struct ChosenAminoAcids(pub Vec<AminoAcid>);

impl Default for ChosenAminoAcids {
    fn default() -> Self {
        Self(vec![AminoAcid::Alanine; MIN_NUMBER_OF_PLAYERS])
    }
}

/// How a player chooses its amino acid
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chooser {
    /// A DNA triplet that corresponds to the amino acid
    pub triplet: Triplet,
    /// What is selected: 0 is the name, 1 to 3 are the letters of the triplet
    field: usize,
}

impl Chooser {
    /// Start with the name selected, and the first triplet of the amino acid
    fn new(amino_acid: AminoAcid) -> Self {
        Self {
            triplet: get_first_triplet(amino_acid),
            field: 0,
        }
    }
}

/// How the players choose their amino acids, one per player
#[derive(Default, Resource)]
pub struct Choosers(pub Vec<Chooser>);

/// What a player can do to choose an amino acid
#[derive(Clone, Copy)]
enum MenuAction {
    /// Go to the previous amino acid or nucleotide
    Previous,
    /// Go to the next amino acid or nucleotide
    Next,
    /// Select what is at the left
    Left,
    /// Select what is at the right
    Right,
}

/// The menu actions, in the order of the buttons
const MENU_ACTIONS: [MenuAction; 4] = [
    MenuAction::Previous,
    MenuAction::Next,
    MenuAction::Left,
    MenuAction::Right,
];

/// The actions in the battle that have the same keys, in the same order
const BATTLE_ACTIONS: [Action; 4] = [
    Action::Accelerate,
    Action::Decelerate,
    Action::TurnLeft,
    Action::TurnRight,
];

/// The gamepad buttons of player 3 and 4 for the menu actions
const MENU_BUTTONS: [GamepadButton; 4] = [
    GamepadButton::North,
    GamepadButton::South,
    GamepadButton::West,
    GamepadButton::East,
];

/// The first DNA triplet of an amino acid, in alphabetical order
fn get_first_triplet(amino_acid: AminoAcid) -> Triplet {
    Triplet::all_of(amino_acid)
        .next()
        .expect("Each amino acid has a DNA triplet")
}

/// The text with the number of players
#[derive(Component)]
struct NumberOfPlayersText;

/// The text with the name of the amino acid of a player
#[derive(Component)]
struct AminoAcidText(usize);

/// A letter of the DNA triplet of a player
#[derive(Component)]
struct TripletText {
    player_index: usize,
    position: usize,
}

/// The line below what a player has selected
#[derive(Component)]
struct SelectionLine(usize);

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

/// The symbol of what a key does
fn get_symbol(action: Action) -> &'static str {
    match action {
        Action::Accelerate => "\u{2191}",
        Action::Decelerate => "\u{2193}",
        Action::TurnLeft => "\u{2190}",
        Action::TurnRight => "\u{2192}",
        Action::Shoot => "\u{253c}",
        Action::UsePower => "\u{263c}",
    }
}

/// Show the keys of a player as icons, in the way these are placed on the keyboard:
/// each has what is printed on the key and a symbol of what it does
fn spawn_key_icons(commands: &mut Commands, player_index: usize, font: &GameFont) {
    let on_exit = DespawnOnExit(AppState::ChooseAminoAcids);
    let (left, top) = KEY_ICON_POSITIONS[player_index];
    let (width, height) = KEY_ICON_SIZE;
    let keys = KEY_LABELS[player_index].into_iter().zip(KEY_ACTIONS);
    for (index, (label, action)) in keys.enumerate() {
        let x = left + (index % 3) as f64 * (width + KEY_ICON_GAP);
        let y = top + (index / 3) as f64 * (height + KEY_ICON_GAP);
        // The keys that do nothing yet are dark
        let (edge, letter) = if action.is_some() {
            (Color::srgb(0.8, 0.8, 0.8), Color::WHITE)
        } else {
            (Color::srgb(0.3, 0.3, 0.3), Color::srgb(0.45, 0.45, 0.45))
        };
        for (margin, color, z) in [(0.0, edge, 1.0), (1.5, Color::srgb(0.1, 0.1, 0.1), 2.0)] {
            commands.spawn((
                on_exit.clone(),
                Sprite::from_color(
                    color,
                    Vec2::new(
                        (width - 2.0 * margin) as f32,
                        (height - 2.0 * margin) as f32,
                    ),
                ),
                Anchor::TOP_LEFT,
                Transform::from_translation(to_translation(x + margin, y + margin, z)),
            ));
        }
        commands.spawn((
            on_exit.clone(),
            create_text(label, (x + 6.0, y + 3.0), 15.0, letter, font),
        ));
        if let Some(action) = action {
            commands.spawn((
                on_exit.clone(),
                create_text(
                    get_symbol(action),
                    (x + 25.0, y + 3.0),
                    15.0,
                    player_color(player_index),
                    font,
                ),
            ));
        }
    }
    let legend = format!(
        "{}{} Move\n{} Laser\n{} Power",
        get_symbol(Action::Accelerate),
        get_symbol(Action::TurnRight),
        get_symbol(Action::Shoot),
        get_symbol(Action::UsePower)
    );
    // Without this, the keys of player 4 can be mistaken for those above the letters
    let place = if player_index == NUMPAD_PLAYER {
        "\n(numpad)"
    } else {
        ""
    };
    commands.spawn((
        on_exit,
        create_text(
            legend + place,
            (left + 3.0 * (width + KEY_ICON_GAP) + 8.0, top + 4.0),
            14.0,
            Color::WHITE,
            font,
        ),
    ));
}

fn spawn_amino_acids_screen(
    mut commands: Commands,
    chosen: Res<ChosenAminoAcids>,
    font: Res<GameFont>,
    asset_server: Res<AssetServer>,
) {
    commands.insert_resource(Choosers(
        chosen.0.iter().copied().map(Chooser::new).collect(),
    ));
    let on_exit = DespawnOnExit(AppState::ChooseAminoAcids);
    commands.spawn((
        on_exit.clone(),
        create_text(
            "Choose Your Amino Acid",
            (140.0, 270.0),
            30.0,
            Color::WHITE,
            &font,
        ),
    ));
    commands.spawn((
        on_exit.clone(),
        create_text(
            "\u{2191}\u{2193}: choose, \u{2190}\u{2192}: name or DNA, space: fight!",
            (115.0, 308.0),
            18.0,
            Color::WHITE,
            &font,
        ),
    ));
    let player_text_positions = [(10.0, 5.0), (350.0, 5.0), (10.0, 545.0), (350.0, 545.0)];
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
                NAME_POSITIONS[index],
                35.0,
                color,
                &font,
            ),
        ));
        spawn_key_icons(&mut commands, index, &font);
        let (image_x, image_y) = IMAGE_POSITIONS[index];
        let (x, y) = TRIPLET_POSITIONS[index];
        for (position, nucleotide) in get_first_triplet(player.amino_acid)
            .0
            .into_iter()
            .enumerate()
        {
            commands.spawn((
                on_exit.clone(),
                TripletText {
                    player_index: index,
                    position,
                },
                create_text(
                    nucleotide.letter(),
                    (x + LETTER_DISTANCE * position as f64, y),
                    28.0,
                    color,
                    &font,
                ),
            ));
        }
        commands.spawn((
            on_exit.clone(),
            SelectionLine(index),
            Sprite::from_color(color, Vec2::ZERO),
            Anchor::TOP_LEFT,
            Transform::default(),
        ));
        commands.spawn((
            on_exit.clone(),
            AminoAcidImage(index),
            create_amino_acid_image(player.amino_acid, MAX_IMAGE_HEIGHT, &asset_server),
            Transform::from_translation(to_translation(image_x, image_y, 5.0))
                .with_rotation(to_image_rotation(IMAGE_ROTATION_IN_MENU)),
        ));
    }
}

/// Read what a player does to choose an amino acid
fn read_menu_actions(
    player_index: usize,
    keyboard: &ButtonInput<KeyCode>,
    gamepads: &[&Gamepad],
) -> Vec<MenuAction> {
    let gamepad = player_index
        .checked_sub(FIRST_GAMEPAD_PLAYER)
        .and_then(|gamepad_index| gamepads.get(gamepad_index));
    let is_pressed = BATTLE_ACTIONS
        .into_iter()
        .zip(MENU_BUTTONS)
        .map(|(action, button)| {
            keyboard.just_pressed(get_key(player_index, action))
                || gamepad.is_some_and(|gamepad| gamepad.just_pressed(button))
        });
    MENU_ACTIONS
        .into_iter()
        .zip(is_pressed)
        .filter_map(|(action, is_pressed)| is_pressed.then_some(action))
        .collect()
}

/// Let a player select the name or a letter of the DNA triplet, or change it
fn do_menu_action(amino_acid: &mut AminoAcid, chooser: &mut Chooser, action: MenuAction) {
    let (change_amino_acid, change_nucleotide): (
        fn(AminoAcid) -> AminoAcid,
        fn(Nucleotide) -> Nucleotide,
    ) = match action {
        MenuAction::Left => {
            chooser.field = chooser.field.saturating_sub(1);
            return;
        }
        MenuAction::Right => {
            chooser.field = (chooser.field + 1).min(NUMBER_OF_FIELDS - 1);
            return;
        }
        MenuAction::Previous => (AminoAcid::previous, Nucleotide::previous),
        MenuAction::Next => (AminoAcid::next, Nucleotide::next),
    };
    let before = *amino_acid;
    if chooser.field == 0 {
        *amino_acid = change_amino_acid(before);
        if *amino_acid != before {
            chooser.triplet = get_first_triplet(*amino_acid);
        }
    } else {
        chooser.triplet = chooser.triplet.change(chooser.field - 1, change_nucleotide);
        *amino_acid = chooser.triplet.amino_acid();
    }
}

fn choose_amino_acids(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<(Entity, &Gamepad)>,
    mut chosen: ResMut<ChosenAminoAcids>,
    mut choosers: ResMut<Choosers>,
    mut next_state: ResMut<NextState<AppState>>,
    asset_server: Res<AssetServer>,
    mut texts: Query<(&AminoAcidText, &mut Text2d)>,
    images: Query<(Entity, &AminoAcidImage)>,
) {
    let gamepads = sort_gamepads(&gamepads);
    for (index, (amino_acid, chooser)) in chosen.0.iter_mut().zip(&mut choosers.0).enumerate() {
        let before = *amino_acid;
        for action in read_menu_actions(index, &keyboard, &gamepads) {
            do_menu_action(amino_acid, chooser, action);
        }
        if *amino_acid != before {
            for (_, mut text) in texts.iter_mut().filter(|(text, _)| text.0 == index) {
                text.0 = amino_acid.name().to_string();
            }
            for (entity, _) in images.iter().filter(|(_, image)| image.0 == index) {
                commands.entity(entity).insert(create_amino_acid_image(
                    *amino_acid,
                    MAX_IMAGE_HEIGHT,
                    &asset_server,
                ));
            }
        }
    }
    if keyboard.just_pressed(KeyCode::Space) {
        commands.insert_resource(Battle::new(&chosen.0));
        next_state.set(AppState::Battle);
    }
}

/// Show the DNA triplets, and a line below what is selected
fn draw_choosers(
    choosers: Res<Choosers>,
    mut letters: Query<(&TripletText, &mut Text2d)>,
    mut lines: Query<(&SelectionLine, &mut Sprite, &mut Transform)>,
) {
    for (letter, mut text) in &mut letters {
        let new_letter = choosers.0[letter.player_index].triplet.0[letter.position].letter();
        if text.0 != new_letter {
            text.0 = new_letter.to_string();
        }
    }
    for (line, mut sprite, mut transform) in &mut lines {
        let (x, y, width) = match choosers.0[line.0].field {
            0 => (
                NAME_POSITIONS[line.0].0,
                NAME_POSITIONS[line.0].1 + 41.0,
                200.0,
            ),
            field => (
                TRIPLET_POSITIONS[line.0].0 + LETTER_DISTANCE * (field - 1) as f64,
                TRIPLET_POSITIONS[line.0].1 + 33.0,
                20.0,
            ),
        };
        sprite.custom_size = Some(Vec2::new(width, 3.0));
        transform.translation = to_translation(x, y, 10.0);
    }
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
            .init_resource::<Choosers>()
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
            .add_systems(OnEnter(AppState::Battle), stop_music)
            .add_systems(
                Update,
                (
                    choose_number_of_players.run_if(in_state(AppState::ChooseNumberOfPlayers)),
                    (choose_amino_acids, draw_choosers)
                        .chain()
                        .run_if(in_state(AppState::ChooseAminoAcids)),
                    quit_with_escape,
                ),
            );
    }
}
