//! A player. See the section 'Players' of the requirements

use crate::amino_acid::AminoAcid;
use crate::bullet::{Bullet, START_SPEED};

/// The hit points that a player starts with
pub const START_HIT_POINTS: f64 = 100.0;

/// One Ångström, in pixels: the bond between a carbon and hydrogen atom
/// is 1.09 Ångström long and is drawn with a length of 12.83 pixels
const ANGSTROM: f64 = 12.83 / 1.09;

/// The radius of the weak spot, which is the only place where a bullet hits a player,
/// in pixels
pub const WEAK_SPOT_RADIUS: f64 = ANGSTROM;

/// The rotation of the image of an amino acid, for a player with a rotation of zero,
/// in degrees
pub const IMAGE_ROTATION: f64 = 30.0;

/// The hit points lost per frame, for each bullet that hits
const HIT_POINTS_LOST: f64 = 0.05;

/// How much faster a player moves after accelerating once, in pixels per frame
const ACCELERATION: f64 = 0.1;

/// Accelerating does nothing at this horizontal or vertical speed, in pixels per frame
const MAX_SPEED: f64 = 6.0;

/// How much faster a player spins after turning once, in degrees per frame
const TURN_ACCELERATION: f64 = 0.1;

/// The distance between the center of a player and the amino group from which it shoots,
/// in pixels
const SHOOTER_DISTANCE: f64 = 32.0;

/// The angle from the center of a player to its amino group, in degrees
const SHOOTER_ANGLE: f64 = 30.0 + 10.7389;

/// The angle between the direction of the amino group and the direction of a bullet,
/// in degrees
const BULLET_ANGLE: f64 = 18.0;

/// A player
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub amino_acid: AminoAcid,
    pub hit_points: f64,
    pub x: f64,
    pub y: f64,
    /// In pixels per frame
    pub speed_x: f64,
    /// In pixels per frame, positive is down
    pub speed_y: f64,
    /// The rotation in degrees, clockwise
    pub rotation: f64,
    /// How fast the player spins, in degrees per frame, clockwise
    pub turn_speed: f64,
    /// The number of frames until the player can use its power (again)
    pub frames_until_power: u32,
}

impl Player {
    #[must_use]
    pub fn new(amino_acid: AminoAcid, x: f64, y: f64) -> Self {
        Self {
            amino_acid,
            hit_points: START_HIT_POINTS,
            x,
            y,
            speed_x: 0.0,
            speed_y: 0.0,
            rotation: 0.0,
            turn_speed: 0.0,
            frames_until_power: 0,
        }
    }

    #[must_use]
    pub fn is_alive(&self) -> bool {
        self.hit_points > 0.0
    }

    pub fn accelerate(&mut self) {
        let (sine, cosine) = self.rotation.to_radians().sin_cos();
        if self.speed_x < MAX_SPEED {
            self.speed_x += cosine * ACCELERATION;
        }
        if self.speed_y < MAX_SPEED {
            self.speed_y += sine * ACCELERATION;
        }
    }

    pub fn decelerate(&mut self) {
        let (sine, cosine) = self.rotation.to_radians().sin_cos();
        self.speed_x -= cosine * ACCELERATION;
        self.speed_y -= sine * ACCELERATION;
    }

    pub fn turn_left(&mut self) {
        self.turn_speed -= TURN_ACCELERATION;
    }

    pub fn turn_right(&mut self) {
        self.turn_speed += TURN_ACCELERATION;
    }

    pub fn lose_hit_points(&mut self) {
        self.hit_points -= HIT_POINTS_LOST;
    }

    /// Move and turn for one frame, in a square world without borders
    pub fn step(&mut self, world_size: f64) {
        self.x = (self.x + self.speed_x).rem_euclid(world_size);
        self.y = (self.y + self.speed_y).rem_euclid(world_size);
        self.rotation += self.turn_speed;
        self.frames_until_power = self.frames_until_power.saturating_sub(1);
    }

    /// The center of the weak spot: the alpha-hydrogen atom
    #[must_use]
    pub fn weak_spot(&self) -> (f64, f64) {
        let (x, y) = self.amino_acid.image_layout().alpha_hydrogen_from_center();
        let (x, y) = (f64::from(x), f64::from(y));
        let (sine, cosine) = (self.rotation + IMAGE_ROTATION).to_radians().sin_cos();
        (
            self.x + x * cosine - y * sine,
            self.y + x * sine + y * cosine,
        )
    }

    /// Is the bullet in the weak spot, in a square world without borders?
    #[must_use]
    pub fn is_hit_by(&self, bullet: &Bullet, world_size: f64) -> bool {
        let (x, y) = self.weak_spot();
        let get_distance = |a: f64, b: f64| {
            let distance = (a - b).rem_euclid(world_size);
            distance.min(world_size - distance)
        };
        get_distance(x, bullet.x).hypot(get_distance(y, bullet.y)) <= WEAK_SPOT_RADIUS
    }

    /// Create the bullet that this player shoots
    #[must_use]
    pub fn create_bullet(&self) -> Bullet {
        let shooter_angle = self.rotation + SHOOTER_ANGLE;
        let (shooter_sine, shooter_cosine) = shooter_angle.to_radians().sin_cos();
        let (sine, cosine) = (shooter_angle + BULLET_ANGLE).to_radians().sin_cos();
        Bullet::new(
            self.x + SHOOTER_DISTANCE * shooter_cosine,
            self.y + SHOOTER_DISTANCE * shooter_sine,
            START_SPEED * cosine,
            START_SPEED * sine,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_player() -> Player {
        Player::new(AminoAcid::Alanine, 50.0, 60.0)
    }

    #[test]
    fn a_player_starts_standing_still_with_100_hit_points() {
        let player = create_test_player();
        assert_eq!((player.speed_x, player.speed_y), (0.0, 0.0));
        assert!((player.hit_points - 100.0).abs() < 1e-9);
        assert!(player.is_alive());
    }

    #[test]
    fn accelerating_goes_in_the_direction_the_player_points_to() {
        let mut player = create_test_player();
        player.rotation = 90.0;
        player.accelerate();
        assert!(player.speed_x.abs() < 1e-9);
        assert!((player.speed_y - 0.1).abs() < 1e-9);
    }

    #[test]
    fn decelerating_undoes_accelerating() {
        let mut player = create_test_player();
        player.rotation = 30.0;
        player.accelerate();
        assert!(player.speed_x > 0.0);
        player.decelerate();
        assert!(player.speed_x.abs() < 1e-9);
        assert!(player.speed_y.abs() < 1e-9);
    }

    #[test]
    fn accelerating_has_a_maximum_speed() {
        let mut player = create_test_player();
        player.rotation = 45.0;
        for _ in 0..1000 {
            player.accelerate();
        }
        assert!(player.speed_x >= MAX_SPEED);
        assert!(player.speed_x < MAX_SPEED + ACCELERATION);
        assert!(player.speed_y >= MAX_SPEED);
        assert!(player.speed_y < MAX_SPEED + ACCELERATION);
    }

    #[test]
    fn a_player_keeps_spinning_after_turning() {
        let mut player = create_test_player();
        player.turn_right();
        assert!(player.rotation.abs() < 1e-9);
        player.step(600.0);
        player.step(600.0);
        assert!((player.rotation - 0.2).abs() < 1e-9);
        player.turn_left();
        player.step(600.0);
        assert!((player.rotation - 0.2).abs() < 1e-9);
    }

    #[test]
    fn a_bullet_hits_only_in_the_weak_spot() {
        let player = create_test_player();
        let (x, y) = player.weak_spot();
        let is_hit = |x: f64, y: f64| player.is_hit_by(&Bullet::new(x, y, 0.0, 0.0), 600.0);
        assert!(is_hit(x, y));
        assert!(is_hit(x + WEAK_SPOT_RADIUS - 0.1, y));
        assert!(!is_hit(x + WEAK_SPOT_RADIUS + 0.1, y));
        assert!(!is_hit(player.x, player.y));
    }

    #[test]
    fn the_weak_spot_turns_with_the_player() {
        let mut player = create_test_player();
        // Then the image is upright, in which the alpha-hydrogen is at the bottom
        player.rotation = -IMAGE_ROTATION;
        let (x, y) = player.weak_spot();
        assert!((x - player.x).abs() < 1.0);
        assert!((y - player.y - 12.8).abs() < 1.0);
        player.rotation += 90.0;
        let (x, y) = player.weak_spot();
        assert!((x - player.x + 12.8).abs() < 1.0);
        assert!((y - player.y).abs() < 1.0);
    }

    #[test]
    fn a_weak_spot_over_an_edge_can_be_hit_at_the_opposite_edge() {
        let player = Player::new(AminoAcid::Alanine, 50.0, 599.0);
        let (x, y) = player.weak_spot();
        assert!(y > 600.0);
        assert!(player.is_hit_by(&Bullet::new(x, y - 600.0, 0.0, 0.0), 600.0));
    }

    #[test]
    fn a_bullet_starts_outside_of_the_weak_spot_and_moves_away_from_the_player() {
        let player = create_test_player();
        let mut bullet = player.create_bullet();
        let get_distance = |bullet: &Bullet| (bullet.x - player.x).hypot(bullet.y - player.y);
        let distance_before = get_distance(&bullet);
        assert!(!player.is_hit_by(&bullet, 600.0));
        assert!((bullet.speed_x.hypot(bullet.speed_y) - START_SPEED).abs() < 1e-9);
        bullet.step(600.0);
        assert!(get_distance(&bullet) > distance_before);
    }
}
