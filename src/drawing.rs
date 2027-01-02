//! Helpers to draw things. The world has its origin at the top-left, with y going down,
//! as in the rules of the battle. Bevy has its origin in the center, with y going up

use crate::amino_acid::AminoAcid;
use crate::battle::WORLD_SIZE;
use crate::player::IMAGE_ROTATION;
use bevy::prelude::*;
use bevy::sprite::Anchor;

/// Text is drawn this much bigger, then scaled back, to be sharp in big windows
const TEXT_DETAIL: f32 = 2.0;

/// The font of all text
#[derive(Resource)]
pub struct GameFont(pub Handle<Font>);

/// The color of a player: of its text, weak spot, crosshair and laser
#[must_use]
pub fn player_color(player_index: usize) -> Color {
    [
        Color::srgb(1.0, 0.0, 1.0),
        Color::srgb(1.0, 1.0, 0.0),
        Color::srgb(0.0, 1.0, 0.0),
        Color::srgb(1.0, 0.0, 0.0),
    ][player_index]
}

/// Convert a place in the world to a place for Bevy
#[must_use]
pub fn to_translation(x: f64, y: f64, z: f32) -> Vec3 {
    let half = WORLD_SIZE / 2.0;
    Vec3::new((x - half) as f32, (half - y) as f32, z)
}

/// Convert the rotation of a player to that of its image
#[must_use]
pub fn to_image_rotation(rotation: f64) -> Quat {
    Quat::from_rotation_z((-(rotation + IMAGE_ROTATION).to_radians()) as f32)
}

/// Create text, with its top-left at a place in the world
pub fn create_text(
    text: impl Into<String>,
    (x, y): (f64, f64),
    font_size: f32,
    color: Color,
    font: &GameFont,
) -> impl Bundle {
    (
        Text2d::new(text),
        TextFont {
            font: font.0.clone().into(),
            font_size: (font_size * TEXT_DETAIL).into(),
            ..default()
        },
        TextColor(color),
        Anchor::TOP_LEFT,
        Transform::from_translation(to_translation(x, y, 10.0))
            .with_scale(Vec3::splat(1.0 / TEXT_DETAIL)),
    )
}

/// Create the image of an amino acid, that turns around its center.
/// If it is higher above its center than the maximum height, in pixels, it is made smaller
#[must_use]
pub fn create_amino_acid_image(
    amino_acid: AminoAcid,
    max_height: f32,
    asset_server: &AssetServer,
) -> impl Bundle {
    let layout = amino_acid.image_layout();
    let scale = layout.scale.min(max_height / layout.center.1);
    let (width, height) = layout.original_size;
    let (center_x, center_y) = layout.center;
    (
        Sprite {
            image: asset_server.load(amino_acid.image_path()),
            custom_size: Some(Vec2::new(width, height) * scale),
            ..default()
        },
        Anchor(Vec2::new(center_x / width - 0.5, 0.5 - center_y / height)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_top_left_of_the_world_is_drawn_at_the_top_left() {
        assert_eq!(to_translation(0.0, 0.0, 1.0), Vec3::new(-300.0, 300.0, 1.0));
        assert_eq!(
            to_translation(600.0, 600.0, 1.0),
            Vec3::new(300.0, -300.0, 1.0)
        );
    }

    #[test]
    fn players_turn_clockwise() {
        let direction = to_image_rotation(60.0) * Vec3::X;
        assert!((direction - Vec3::NEG_Y).length() < 1e-6);
    }
}
