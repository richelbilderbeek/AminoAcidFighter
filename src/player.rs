//! A player. See the section 'Players' of the requirements

use crate::amino_acid::AminoAcid;

/// The hit points that a player starts with
pub const START_HIT_POINTS: f64 = 100.0;

/// One Ångström, in pixels: the bond between a carbon and hydrogen atom
/// is 1.09 Ångström long and is drawn with a length of 12.83 pixels
const ANGSTROM: f64 = 12.83 / 1.09;

/// The radius of the weak spot, which is the only place where a laser hits a player,
/// in pixels
pub const WEAK_SPOT_RADIUS: f64 = ANGSTROM;

/// The rotation of the image of an amino acid, for a player with a rotation of zero,
/// in degrees
pub const IMAGE_ROTATION: f64 = 30.0;

/// How much faster a player moves after accelerating once, in pixels per frame
const ACCELERATION: f64 = 0.1;

/// How fast a player moves sideways using its power, in pixels per frame
const SIDEWAYS_SPEED: f64 = 3.0;

/// The number of frames that the propulsion is shown after accelerating
const PROPULSION_DURATION: u32 = 10;

/// The nitrogen atom of the main NH2 group, from the center of the amino acid,
/// when the image is upright, in pixels. This is the propulsion:
/// a player accelerates in the opposite direction
pub const PROPULSION_START: (f64, f64) = (-10.9, 6.2);

/// Accelerating does nothing at this horizontal or vertical speed, in pixels per frame
const MAX_SPEED: f64 = 6.0;

/// How much faster a player spins after turning once, in degrees per frame
const TURN_ACCELERATION: f64 = 0.1;

/// The hydrogen atom of the OH of the main COOH group, from the center of the amino acid,
/// when the image is upright, in pixels. This is the same for all amino acids
pub const LASER_START: (f64, f64) = (33.0, 6.2);

/// The direction from the oxygen to the hydrogen atom of that OH,
/// when the image is upright, in degrees, clockwise
pub const LASER_ANGLE: f64 = 28.4;

/// The number of frames that a shot of the laser lasts: half a second
pub const SHOT_DURATION: u32 = 30;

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
    /// The number of frames that the propulsion is still shown
    pub propulsion_frames_left: u32,
    /// Does the player want to fire its laser in the next frame?
    pub wants_to_shoot: bool,
    /// The number of frames that the current shot of the laser still lasts
    pub shot_frames_left: u32,
    /// The number of frames until the laser is recharged
    pub recharge_frames_left: u32,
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
            propulsion_frames_left: 0,
            wants_to_shoot: false,
            shot_frames_left: 0,
            recharge_frames_left: 0,
        }
    }

    #[must_use]
    pub fn is_alive(&self) -> bool {
        self.hit_points > 0.0
    }

    /// The main NH2 group pushes the player forward
    pub fn accelerate(&mut self) {
        self.propulsion_frames_left = PROPULSION_DURATION;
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

    /// Stand still
    pub fn stop(&mut self) {
        self.speed_x = 0.0;
        self.speed_y = 0.0;
        self.turn_speed = 0.0;
        self.propulsion_frames_left = 0;
    }

    /// Move to the right of the direction the player points to, for one frame.
    /// The side group is at the other side
    pub fn move_sideways(&mut self, world_size: f64) {
        let (sine, cosine) = (self.rotation + 90.0).to_radians().sin_cos();
        self.x = (self.x + SIDEWAYS_SPEED * cosine).rem_euclid(world_size);
        self.y = (self.y + SIDEWAYS_SPEED * sine).rem_euclid(world_size);
    }

    /// Move and turn for one frame, in a square world without borders
    pub fn step(&mut self, world_size: f64) {
        self.x = (self.x + self.speed_x).rem_euclid(world_size);
        self.y = (self.y + self.speed_y).rem_euclid(world_size);
        self.rotation += self.turn_speed;
        self.frames_until_power = self.frames_until_power.saturating_sub(1);
        self.propulsion_frames_left = self.propulsion_frames_left.saturating_sub(1);
    }

    /// Convert a place from the center of the upright image to a place in the world
    fn to_world(self, (x, y): (f64, f64)) -> (f64, f64) {
        let (sine, cosine) = (self.rotation + IMAGE_ROTATION).to_radians().sin_cos();
        (
            self.x + x * cosine - y * sine,
            self.y + x * sine + y * cosine,
        )
    }

    /// The center of the weak spot: the alpha-hydrogen atom
    #[must_use]
    pub fn weak_spot(&self) -> (f64, f64) {
        let (x, y) = self.amino_acid.image_layout().alpha_hydrogen_from_center();
        self.to_world((f64::from(x), f64::from(y)))
    }

    /// Is this crosshair in the weak spot, in a square world without borders?
    #[must_use]
    pub fn is_hit_by(&self, crosshair: (f64, f64), world_size: f64) -> bool {
        let (x, y) = self.weak_spot();
        let get_distance = |a: f64, b: f64| {
            let distance = (a - b).rem_euclid(world_size);
            distance.min(world_size - distance)
        };
        get_distance(x, crosshair.0).hypot(get_distance(y, crosshair.1)) <= WEAK_SPOT_RADIUS
    }

    /// Is the laser on?
    #[must_use]
    pub fn is_shooting(&self) -> bool {
        self.shot_frames_left > 0
    }

    /// Let one frame pass for the laser. A shot continues when its key is released,
    /// but is stopped when the player is not allowed to shoot anymore
    pub fn step_laser(&mut self, is_allowed_to_shoot: bool) {
        let wants_to_shoot = std::mem::take(&mut self.wants_to_shoot);
        if self.is_shooting() {
            self.shot_frames_left -= 1;
            if !is_allowed_to_shoot {
                self.shot_frames_left = 0;
            }
            if !self.is_shooting() {
                self.recharge_frames_left = self.amino_acid.laser_recharge_duration();
            }
            return;
        }
        self.recharge_frames_left = self.recharge_frames_left.saturating_sub(1);
        if wants_to_shoot && is_allowed_to_shoot && self.recharge_frames_left == 0 {
            self.shot_frames_left = SHOT_DURATION;
        }
    }

    /// Where the laser starts: the hydrogen atom of the OH of the main COOH group
    #[must_use]
    pub fn laser_start(&self) -> (f64, f64) {
        self.to_world(LASER_START)
    }

    /// The crosshair at the end of the laser, which is the only place where it does damage.
    /// This can be over an edge of the world
    #[must_use]
    pub fn crosshair(&self) -> (f64, f64) {
        let (x, y) = LASER_START;
        let (sine, cosine) = LASER_ANGLE.to_radians().sin_cos();
        let length = self.amino_acid.laser_length();
        self.to_world((x + length * cosine, y + length * sine))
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
    fn a_player_accelerates_away_from_its_main_nh2_group() {
        let mut player = create_test_player();
        player.rotation = 70.0;
        player.accelerate();
        let (x, y) = player.to_world(PROPULSION_START);
        let push = (player.y - y).atan2(player.x - x).to_degrees();
        let movement = player.speed_y.atan2(player.speed_x).to_degrees();
        assert!((push - movement).abs() < 1.0);
    }

    #[test]
    fn the_propulsion_is_shown_shortly_after_accelerating() {
        let mut player = create_test_player();
        player.accelerate();
        assert!(player.propulsion_frames_left > 0);
        for _ in 0..PROPULSION_DURATION {
            player.step(600.0);
        }
        assert_eq!(player.propulsion_frames_left, 0);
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
    fn a_crosshair_hits_only_in_the_weak_spot() {
        let player = create_test_player();
        let (x, y) = player.weak_spot();
        let is_hit = |x: f64, y: f64| player.is_hit_by((x, y), 600.0);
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
        assert!(player.is_hit_by((x, y - 600.0), 600.0));
    }

    #[test]
    fn the_laser_has_the_length_of_the_amino_acid() {
        for amino_acid in AminoAcid::ALL {
            let player = Player::new(amino_acid, 50.0, 60.0);
            let (start, end) = (player.laser_start(), player.crosshair());
            let length = (end.0 - start.0).hypot(end.1 - start.1);
            assert!((length - amino_acid.laser_length()).abs() < 1e-9);
        }
    }

    #[test]
    fn the_laser_turns_with_the_player() {
        let mut player = create_test_player();
        // Then the laser points to the right
        player.rotation = -IMAGE_ROTATION - LASER_ANGLE;
        let (start, end) = (player.laser_start(), player.crosshair());
        assert!((start.1 - end.1).abs() < 1e-9);
        assert!(start.0 > player.x);
        assert!(end.0 > start.0);
    }

    #[test]
    fn a_held_key_shoots_and_recharges() {
        for amino_acid in [AminoAcid::Alanine, AminoAcid::Proline] {
            let mut player = Player::new(amino_acid, 50.0, 60.0);
            let period = SHOT_DURATION + amino_acid.laser_recharge_duration();
            for frame in 0..3 * period {
                player.wants_to_shoot = true;
                player.step_laser(true);
                assert_eq!(player.is_shooting(), frame % period < SHOT_DURATION);
            }
        }
    }

    #[test]
    fn a_shot_stops_when_the_player_is_not_allowed_to_shoot() {
        let mut player = create_test_player();
        player.wants_to_shoot = true;
        player.step_laser(true);
        assert!(player.is_shooting());
        player.step_laser(false);
        assert!(!player.is_shooting());
    }

    #[test]
    fn a_player_can_stop() {
        let mut player = create_test_player();
        player.accelerate();
        player.turn_left();
        player.stop();
        assert_eq!(player, create_test_player());
    }
}
