//! The screen that shows the battle, and the one that shows the winner

use crate::amino_acid::AminoAcid;
use crate::app_state::AppState;
use crate::battle::{Battle, FRAMES_PER_SECOND, Outcome, WORLD_SIZE};
use crate::drawing::{
    GameFont, create_amino_acid_image, create_text, player_color, to_image_rotation, to_translation,
};
use crate::player::WEAK_SPOT_RADIUS;
use bevy::prelude::*;

/// The width and height of a crosshair, in pixels
const CROSSHAIR_SIZE: f32 = 22.0;

/// How visible the crosshair is when the laser recharges, from 0 (not) to 1 (fully)
const RECHARGING_ALPHA: f32 = 0.35;

/// The distance between the nitrogen atom of the main NH2 group and its flame, in pixels
const FLAME_START: f32 = 3.5;

/// The length of a flame, in pixels
const FLAME_LENGTH: f32 = 26.0;

/// The width of a flame, in pixels
const FLAME_WIDTH: f32 = 12.0;

/// The radius of the ring around the sulphur atom during a swing, in pixels
const SWING_RADIUS: f32 = 7.0;

/// The radius of a shield, in pixels
const SHIELD_RADIUS: f32 = 52.0;

/// The width of a laser, in pixels
const LASER_WIDTH: f32 = 3.0;

/// The thickness of the edge of a weak spot, in pixels
const CIRCLE_THICKNESS: f32 = 2.0;

/// The width of a life bar per hit point, in pixels
const LIFE_BAR_WIDTH_PER_HIT_POINT: f64 = 1.0;

/// The height of a life bar, in pixels
const LIFE_BAR_HEIGHT: f32 = 10.0;

/// The top-left of the life bars
const LIFE_BAR_POSITIONS: [(f64, f64); 4] =
    [(10.0, 10.0), (490.0, 10.0), (10.0, 580.0), (490.0, 580.0)];

/// The world has no borders: a player at an edge is also shown at the opposite edge,
/// and so is its laser. For this, each player is also shown in the eight worlds around
/// this one, of which most are outside of the screen
#[derive(Component)]
pub struct PlayerImage {
    player_index: usize,
    /// The place of the copy, in world sizes
    world_x: i8,
    world_y: i8,
}

/// The circle that shows the weak spot of a player
#[derive(Component)]
pub struct WeakSpotImage(pub usize);

#[derive(Component)]
struct LifeBar(usize);

/// The laser of a player, that is only visible when it shoots
#[derive(Component)]
pub struct LaserImage(pub usize);

/// The crosshair of a player, that is visible when it can shoot.
/// When the laser recharges, it is dark
#[derive(Component)]
pub struct CrosshairImage(pub usize);

/// The flame at the main NH2 group of a player, that is visible when it accelerates
#[derive(Component)]
pub struct PropulsionImage(pub usize);

/// The shield of a player: a hexagon, as its benzene ring
#[derive(Component)]
pub struct ShieldImage(pub usize);

/// The white ring around the sulphur atom of a player, that is visible when it swings
#[derive(Component)]
pub struct SwingImage(pub usize);

/// The text shown during a cease fire
#[derive(Component)]
pub struct CeaseFireText;

/// How the battle has ended, for the winner screen
#[derive(Resource)]
pub struct BattleOutcome(pub Outcome);

/// The shapes around a player, which are the same for all players
struct Shapes {
    weak_spot: Handle<Mesh>,
    shield: Handle<Mesh>,
    shield_material: Handle<ColorMaterial>,
    flame: Handle<Mesh>,
    flame_material: Handle<ColorMaterial>,
    swing: Handle<Mesh>,
    swing_material: Handle<ColorMaterial>,
}

/// Convert a place from the center of an upright amino acid to a place for Bevy
fn to_vec2((x, y): (f64, f64)) -> Vec2 {
    Vec2::new(x as f32, -y as f32)
}

fn create_shapes(meshes: &mut Assets<Mesh>, materials: &mut Assets<ColorMaterial>) -> Shapes {
    let weak_spot = meshes.add(Annulus::new(
        WEAK_SPOT_RADIUS as f32,
        WEAK_SPOT_RADIUS as f32 + CIRCLE_THICKNESS,
    ));
    let shield = meshes.add(
        Annulus::new(SHIELD_RADIUS, SHIELD_RADIUS + CIRCLE_THICKNESS)
            .mesh()
            .resolution(6),
    );
    // From the NH2 group, the flame points away from the center of the amino acid
    let flame_direction = to_vec2(AminoAcid::Alanine.propulsion_start()).normalize();
    let flame_side = flame_direction.perp();
    let flame = meshes.add(Triangle2d::new(
        flame_direction * FLAME_START + flame_side * FLAME_WIDTH / 2.0,
        flame_direction * FLAME_START - flame_side * FLAME_WIDTH / 2.0,
        flame_direction * (FLAME_START + FLAME_LENGTH),
    ));
    let flame_material = materials.add(Color::srgb(1.0, 0.5, 0.0));
    let shield_material = materials.add(Color::srgb(0.0, 1.0, 1.0));
    Shapes {
        weak_spot,
        shield,
        shield_material,
        flame,
        flame_material,
        swing: meshes.add(Annulus::new(SWING_RADIUS, SWING_RADIUS + CIRCLE_THICKNESS)),
        swing_material: materials.add(Color::WHITE),
    }
}

/// Add the lasers and their crosshairs to a player, so that these turn with it
fn spawn_lasers(
    image: &mut EntityCommands,
    player_index: usize,
    amino_acid: AminoAcid,
    asset_server: &AssetServer,
) {
    let length = amino_acid.laser_length() as f32;
    for laser in amino_acid.lasers() {
        let rotation = Quat::from_rotation_z(-laser.angle.to_radians() as f32);
        let to_laser = |distance: f32, z: f32| {
            let start = to_vec2(laser.start).extend(z);
            Transform::from_translation(start + rotation * (Vec3::X * distance))
                .with_rotation(rotation)
        };
        image
            .with_child((
                LaserImage(player_index),
                Sprite::from_color(player_color(player_index), Vec2::new(length, LASER_WIDTH)),
                to_laser(length / 2.0, 10.0),
                Visibility::Hidden,
            ))
            .with_child((
                CrosshairImage(player_index),
                Sprite {
                    image: asset_server.load("crosshair.png"),
                    color: player_color(player_index),
                    custom_size: Some(Vec2::splat(CROSSHAIR_SIZE)),
                    ..default()
                },
                to_laser(length, 11.0),
            ));
    }
}

fn spawn_battle_screen(
    mut commands: Commands,
    battle: Res<Battle>,
    asset_server: Res<AssetServer>,
    font: Res<GameFont>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let on_exit = DespawnOnExit(AppState::Battle);
    let shapes = create_shapes(&mut meshes, &mut materials);
    for (player_index, player) in battle.players().iter().enumerate() {
        let player_material = materials.add(player_color(player_index));
        let (x, y) = player
            .amino_acid
            .image_layout()
            .alpha_hydrogen_from_center();
        for (world_x, world_y) in (-1..=1).flat_map(|x| (-1..=1).map(move |y| (x, y))) {
            let mut image = commands.spawn((
                on_exit.clone(),
                PlayerImage {
                    player_index,
                    world_x,
                    world_y,
                },
                create_amino_acid_image(player.amino_acid, f32::MAX, &asset_server),
            ));
            image
                // The weak spot is drawn on top of the player, and turns with it
                .with_child((
                    WeakSpotImage(player_index),
                    Mesh2d(shapes.weak_spot.clone()),
                    MeshMaterial2d(player_material.clone()),
                    Transform::from_xyz(x, -y, 0.5),
                ))
                .with_child((
                    PropulsionImage(player_index),
                    Mesh2d(shapes.flame.clone()),
                    MeshMaterial2d(shapes.flame_material.clone()),
                    Transform::from_translation(
                        to_vec2(player.amino_acid.propulsion_start()).extend(-0.5),
                    ),
                    Visibility::Hidden,
                ))
                .with_child((
                    ShieldImage(player_index),
                    Mesh2d(shapes.shield.clone()),
                    MeshMaterial2d(shapes.shield_material.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.5),
                    Visibility::Hidden,
                ))
                .with_child((
                    SwingImage(player_index),
                    Mesh2d(shapes.swing.clone()),
                    MeshMaterial2d(shapes.swing_material.clone()),
                    Transform::from_translation(
                        to_vec2(player.amino_acid.sulphur().unwrap_or_default()).extend(0.5),
                    ),
                    Visibility::Hidden,
                ));
            spawn_lasers(&mut image, player_index, player.amino_acid, &asset_server);
        }
        let (x, y) = LIFE_BAR_POSITIONS[player_index];
        commands.spawn((
            on_exit.clone(),
            LifeBar(player_index),
            Sprite::from_color(Color::srgb(1.0, 0.0, 0.0), Vec2::ZERO),
            bevy::sprite::Anchor::TOP_LEFT,
            Transform::from_translation(to_translation(x, y, 1.0)),
        ));
    }
    commands.spawn((
        on_exit,
        CeaseFireText,
        create_text("Cease fire!", (225.0, 5.0), 30.0, Color::WHITE, &font),
        Visibility::Hidden,
    ));
}

/// Let one frame pass in the battle
pub fn step_battle(
    mut commands: Commands,
    mut battle: ResMut<Battle>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if let Some(outcome) = battle.outcome() {
        commands.insert_resource(BattleOutcome(outcome));
        next_state.set(AppState::Winner);
    } else {
        battle.step();
    }
}

fn draw_players(
    battle: Res<Battle>,
    mut images: Query<(&PlayerImage, &mut Transform, &mut Visibility)>,
) {
    for (image, mut transform, mut visibility) in &mut images {
        let player = &battle.players()[image.player_index];
        let x = player.x + f64::from(image.world_x) * WORLD_SIZE;
        let y = player.y + f64::from(image.world_y) * WORLD_SIZE;
        // A later player is drawn on top of an earlier one
        transform.translation = to_translation(x, y, 5.0 + image.player_index as f32);
        transform.rotation = to_image_rotation(player.rotation);
        visibility.set_if_neq(to_visibility(player.is_alive()));
    }
}

fn draw_life_bars(battle: Res<Battle>, mut life_bars: Query<(&LifeBar, &mut Sprite)>) {
    for (life_bar, mut sprite) in &mut life_bars {
        let hit_points = battle.players()[life_bar.0].hit_points.max(0.0);
        let width = (hit_points * LIFE_BAR_WIDTH_PER_HIT_POINT) as f32;
        sprite.custom_size = Some(Vec2::new(width, LIFE_BAR_HEIGHT));
    }
}

/// Something is visible together with what it belongs to, or not at all
fn to_visibility(is_visible: bool) -> Visibility {
    if is_visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Show the lasers of the players that shoot,
/// and the crosshairs of all players that can do so
fn draw_lasers(
    battle: Res<Battle>,
    mut lasers: Query<(&LaserImage, &mut Visibility), Without<CrosshairImage>>,
    mut crosshairs: Query<(&CrosshairImage, &mut Visibility, &mut Sprite), Without<LaserImage>>,
) {
    for (laser, mut visibility) in &mut lasers {
        visibility.set_if_neq(to_visibility(battle.players()[laser.0].is_shooting()));
    }
    for (crosshair, mut visibility, mut sprite) in &mut crosshairs {
        visibility.set_if_neq(to_visibility(battle.can_shoot(crosshair.0)));
        let is_recharging = battle.players()[crosshair.0].recharge_frames_left > 0;
        let alpha = if is_recharging { RECHARGING_ALPHA } else { 1.0 };
        sprite.color = player_color(crosshair.0).with_alpha(alpha);
    }
}

fn draw_propulsions(
    battle: Res<Battle>,
    mut propulsions: Query<(&PropulsionImage, &mut Visibility)>,
) {
    for (propulsion, mut visibility) in &mut propulsions {
        let is_visible = battle.players()[propulsion.0].propulsion_frames_left > 0;
        visibility.set_if_neq(to_visibility(is_visible));
    }
}

fn draw_shields(battle: Res<Battle>, mut shields: Query<(&ShieldImage, &mut Visibility)>) {
    for (shield, mut visibility) in &mut shields {
        visibility.set_if_neq(to_visibility(battle.is_shielded(shield.0)));
    }
}

fn draw_swings(battle: Res<Battle>, mut swings: Query<(&SwingImage, &mut Visibility)>) {
    for (swing, mut visibility) in &mut swings {
        let is_swinging = battle.players()[swing.0].swing_pivot.is_some();
        visibility.set_if_neq(to_visibility(is_swinging));
    }
}

/// Show the cease fire text, in the color of the player that uses it
fn draw_cease_fire(
    battle: Res<Battle>,
    text: Single<(&mut Visibility, &mut TextColor), With<CeaseFireText>>,
) {
    let (mut visibility, mut color) = text.into_inner();
    let mut users = battle.cease_fire_users();
    let (new_visibility, new_color) = match (users.next(), users.next()) {
        (None, _) => (Visibility::Hidden, Color::WHITE),
        (Some(user), None) => (Visibility::Inherited, player_color(user)),
        (Some(_), Some(_)) => (Visibility::Inherited, Color::WHITE),
    };
    visibility.set_if_neq(new_visibility);
    if color.0 != new_color {
        color.0 = new_color;
    }
}

/// The text and font size for how the battle has ended
fn describe_outcome(outcome: Outcome) -> (String, f32) {
    match outcome {
        Outcome::Winner(index) => (format!("Player {} wins!", index + 1), 75.0),
        Outcome::EverybodyLost => ("Everybody Lost!".to_string(), 65.0),
    }
}

fn spawn_winner_screen(mut commands: Commands, outcome: Res<BattleOutcome>, font: Res<GameFont>) {
    let (text, font_size) = describe_outcome(outcome.0);
    let yellow = Color::srgb(1.0, 1.0, 0.0);
    commands.spawn((
        DespawnOnExit(AppState::Winner),
        create_text(text, (70.0, 225.0), font_size, yellow, &font),
    ));
    commands.spawn((
        DespawnOnExit(AppState::Winner),
        create_text("Space: new game", (220.0, 540.0), 20.0, Color::WHITE, &font),
    ));
}

fn leave_winner_screen(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        next_state.set(AppState::ChooseNumberOfPlayers);
    }
}

pub struct BattleScreenPlugin;

impl Plugin for BattleScreenPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(FRAMES_PER_SECOND))
            .add_systems(OnEnter(AppState::Battle), spawn_battle_screen)
            .add_systems(OnEnter(AppState::Winner), spawn_winner_screen)
            .add_systems(FixedUpdate, step_battle.run_if(in_state(AppState::Battle)))
            .add_systems(
                Update,
                (
                    (
                        draw_players,
                        draw_life_bars,
                        draw_lasers,
                        draw_propulsions,
                        draw_shields,
                        draw_swings,
                        draw_cease_fire,
                    )
                        .run_if(in_state(AppState::Battle)),
                    leave_winner_screen.run_if(in_state(AppState::Winner)),
                ),
            );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_winner_screen_tells_who_won() {
        assert_eq!(describe_outcome(Outcome::Winner(0)).0, "Player 1 wins!");
        assert_eq!(
            describe_outcome(Outcome::EverybodyLost).0,
            "Everybody Lost!"
        );
    }
}
