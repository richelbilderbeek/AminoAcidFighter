//! The screen that shows the battle, and the one that shows the winner

use crate::app_state::AppState;
use crate::battle::{Battle, Outcome, WORLD_SIZE};
use crate::drawing::{
    GameFont, create_amino_acid_image, create_text, player_color, to_image_rotation, to_translation,
};
use crate::player::WEAK_SPOT_RADIUS;
use bevy::prelude::*;

/// The width and height of a bullet on the screen, in pixels
const BULLET_SIZE: f64 = 96.0 * 0.12 * 70.0 / 96.0;

/// The thickness of the edge of a weak spot, in pixels
const CIRCLE_THICKNESS: f32 = 2.0;

/// The width of a life bar per hit point, in pixels
const LIFE_BAR_WIDTH_PER_HIT_POINT: f64 = 1.0;

/// The height of a life bar, in pixels
const LIFE_BAR_HEIGHT: f32 = 10.0;

/// The top-left of the life bars
const LIFE_BAR_POSITIONS: [(f64, f64); 4] =
    [(10.0, 10.0), (490.0, 10.0), (10.0, 580.0), (490.0, 580.0)];

/// The world has no borders: a player at an edge is also shown at the opposite edge.
/// For this, each player is shown four times, of which most are outside of the screen
#[derive(Component)]
pub struct PlayerImage {
    player_index: usize,
    is_copy_in_x: bool,
    is_copy_in_y: bool,
}

/// The circle that shows the weak spot of a player
#[derive(Component)]
struct WeakSpotImage(usize);

#[derive(Component)]
struct LifeBar(usize);

#[derive(Component)]
pub struct BulletImage;

/// The text shown during a cease fire
#[derive(Component)]
pub struct CeaseFireText;

/// The colors of the weak spots
#[derive(Resource)]
struct WeakSpotMaterials {
    can_shoot: Handle<ColorMaterial>,
    cannot_shoot: Handle<ColorMaterial>,
}

/// How the battle has ended, for the winner screen
#[derive(Resource)]
pub struct BattleOutcome(pub Outcome);

fn spawn_battle_screen(
    mut commands: Commands,
    battle: Res<Battle>,
    asset_server: Res<AssetServer>,
    font: Res<GameFont>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let on_exit = DespawnOnExit(AppState::Battle);
    let circle = meshes.add(Annulus::new(
        WEAK_SPOT_RADIUS as f32,
        WEAK_SPOT_RADIUS as f32 + CIRCLE_THICKNESS,
    ));
    let area = meshes.add(Circle::new(WEAK_SPOT_RADIUS as f32));
    let area_material = materials.add(Color::srgba(1.0, 0.85, 0.0, 0.75));
    let weak_spot_materials = WeakSpotMaterials {
        can_shoot: materials.add(Color::srgb(0.3, 0.6, 1.0)),
        cannot_shoot: materials.add(Color::srgb(1.0, 0.0, 0.0)),
    };
    for (player_index, player) in battle.players().iter().enumerate() {
        let (x, y) = player
            .amino_acid
            .image_layout()
            .alpha_hydrogen_from_center();
        for (is_copy_in_x, is_copy_in_y) in
            [(false, false), (true, false), (false, true), (true, true)]
        {
            commands
                .spawn((
                    on_exit.clone(),
                    PlayerImage {
                        player_index,
                        is_copy_in_x,
                        is_copy_in_y,
                    },
                    create_amino_acid_image(player.amino_acid, &asset_server),
                ))
                // The weak spot is drawn behind the player, and turns with it
                .with_child((
                    WeakSpotImage(player_index),
                    Mesh2d(circle.clone()),
                    MeshMaterial2d(weak_spot_materials.can_shoot.clone()),
                    Transform::from_xyz(x, -y, -0.4),
                ))
                .with_child((
                    Mesh2d(area.clone()),
                    MeshMaterial2d(area_material.clone()),
                    Transform::from_xyz(x, -y, -0.5),
                ));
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
    commands.insert_resource(weak_spot_materials);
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

/// The place of the copy of something, at the other side of the world
fn get_copy(coordinate: f64) -> f64 {
    if coordinate < WORLD_SIZE / 2.0 {
        coordinate + WORLD_SIZE
    } else {
        coordinate - WORLD_SIZE
    }
}

fn draw_players(
    battle: Res<Battle>,
    mut images: Query<(&PlayerImage, &mut Transform, &mut Visibility)>,
) {
    for (image, mut transform, mut visibility) in &mut images {
        let player = &battle.players()[image.player_index];
        let x = if image.is_copy_in_x {
            get_copy(player.x)
        } else {
            player.x
        };
        let y = if image.is_copy_in_y {
            get_copy(player.y)
        } else {
            player.y
        };
        // A later player is drawn on top of an earlier one
        transform.translation = to_translation(x, y, 5.0 + image.player_index as f32);
        transform.rotation = to_image_rotation(player.rotation);
        visibility.set_if_neq(if player.is_alive() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

fn draw_weak_spots(
    battle: Res<Battle>,
    materials: Res<WeakSpotMaterials>,
    mut weak_spots: Query<(&WeakSpotImage, &mut MeshMaterial2d<ColorMaterial>)>,
) {
    for (weak_spot, mut material) in &mut weak_spots {
        let new_material = if battle.can_shoot(weak_spot.0) {
            &materials.can_shoot
        } else {
            &materials.cannot_shoot
        };
        if material.0 != *new_material {
            material.0 = new_material.clone();
        }
    }
}

fn draw_life_bars(battle: Res<Battle>, mut life_bars: Query<(&LifeBar, &mut Sprite)>) {
    for (life_bar, mut sprite) in &mut life_bars {
        let hit_points = battle.players()[life_bar.0].hit_points.max(0.0);
        let width = (hit_points * LIFE_BAR_WIDTH_PER_HIT_POINT) as f32;
        sprite.custom_size = Some(Vec2::new(width, LIFE_BAR_HEIGHT));
    }
}

/// Where to draw something small: at an edge of the world, also at the opposite edge
fn get_places(coordinate: f64) -> impl Iterator<Item = f64> + Clone {
    let half = BULLET_SIZE / 2.0;
    let is_at_edge = coordinate < half || coordinate > WORLD_SIZE - half;
    std::iter::once(coordinate).chain(is_at_edge.then(|| get_copy(coordinate)))
}

/// Draw the bullets, using the images that are there already
fn draw_bullets(
    mut commands: Commands,
    battle: Res<Battle>,
    asset_server: Res<AssetServer>,
    mut images: Query<(Entity, &mut Transform), With<BulletImage>>,
) {
    let mut places = battle.bullets().iter().flat_map(|bullet| {
        let ys = get_places(bullet.y);
        get_places(bullet.x).flat_map(move |x| {
            ys.clone()
                .map(move |y| to_translation(x, y, 3.0))
                .collect::<Vec<_>>()
        })
    });
    for (entity, mut transform) in &mut images {
        if let Some(place) = places.next() {
            transform.translation = place;
        } else {
            commands.entity(entity).despawn();
        }
    }
    for place in places {
        commands.spawn((
            DespawnOnExit(AppState::Battle),
            BulletImage,
            Sprite {
                image: asset_server.load("bullet.png"),
                custom_size: Some(Vec2::splat(BULLET_SIZE as f32)),
                ..default()
            },
            Transform::from_translation(place),
        ));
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
        create_text("N: new game", (240.0, 540.0), 20.0, Color::WHITE, &font),
    ));
}

fn leave_winner_screen(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::KeyN) {
        next_state.set(AppState::ChooseNumberOfPlayers);
    }
}

pub struct BattleScreenPlugin;

impl Plugin for BattleScreenPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(60.0))
            .add_systems(OnEnter(AppState::Battle), spawn_battle_screen)
            .add_systems(OnEnter(AppState::Winner), spawn_winner_screen)
            .add_systems(FixedUpdate, step_battle.run_if(in_state(AppState::Battle)))
            .add_systems(
                Update,
                (
                    (
                        draw_players,
                        draw_weak_spots,
                        draw_life_bars,
                        draw_bullets,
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
    fn something_at_an_edge_is_also_shown_at_the_opposite_edge() {
        assert_eq!(get_places(300.0).collect::<Vec<_>>(), [300.0]);
        assert_eq!(get_places(1.0).collect::<Vec<_>>(), [1.0, 601.0]);
        assert_eq!(get_places(599.0).collect::<Vec<_>>(), [599.0, -1.0]);
    }

    #[test]
    fn the_winner_screen_tells_who_won() {
        assert_eq!(describe_outcome(Outcome::Winner(0)).0, "Player 1 wins!");
        assert_eq!(
            describe_outcome(Outcome::EverybodyLost).0,
            "Everybody Lost!"
        );
    }
}
