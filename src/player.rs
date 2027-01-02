//! A player. See the section 'Players' of the requirements

use crate::amino_acid::{AminoAcid, Laser};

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

/// Accelerating does nothing at this horizontal or vertical speed, in pixels per frame
const MAX_SPEED: f64 = 6.0;

/// How much faster a player spins after turning once, in degrees per frame
const TURN_ACCELERATION: f64 = 0.1;

/// A player that turns on its sulphur swing, turns at least this fast,
/// in degrees per frame
const MIN_SWING_SPEED: f64 = 3.0;

/// The number of frames that a shot of the laser lasts: half a second
pub const SHOT_DURATION: u32 = 30;

/// Where a laser is in the world
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LaserLine {
    pub start: (f64, f64),
    pub crosshair: (f64, f64),
}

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
    /// The place of the sulphur atom that the player swings around, if it does so
    pub swing_pivot: Option<(f64, f64)>,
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
            swing_pivot: None,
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
        if self.swing_pivot.is_some() {
            // The sulphur atom cannot move, so that accelerating changes the swing
            self.turn_speed += self.to_swing_speed();
            (self.speed_x, self.speed_y) = (0.0, 0.0);
        }
        self.x += self.speed_x;
        self.y += self.speed_y;
        self.rotation += self.turn_speed;
        if let Some((pivot_x, pivot_y)) = self.swing_pivot {
            let (x, y) = self.swing_lever();
            (self.x, self.y) = (pivot_x + x, pivot_y + y);
        }
        self.x = self.x.rem_euclid(world_size);
        self.y = self.y.rem_euclid(world_size);
        self.frames_until_power = self.frames_until_power.saturating_sub(1);
        self.propulsion_frames_left = self.propulsion_frames_left.saturating_sub(1);
    }

    /// From the sulphur atom to the center of the player.
    /// This is zero for an amino acid without a sulphur atom
    fn swing_lever(&self) -> (f64, f64) {
        let sulphur = self.amino_acid.sulphur().unwrap_or_default();
        let (x, y) = self.to_world(sulphur);
        (self.x - x, self.y - y)
    }

    /// How fast the player would turn around its sulphur atom with its current speed,
    /// in degrees per frame, clockwise
    fn to_swing_speed(self) -> f64 {
        let (x, y) = self.swing_lever();
        let swing_speed = (x * self.speed_y - y * self.speed_x) / (x * x + y * y);
        swing_speed.to_degrees()
    }

    /// Turn the sulphur swing on or off.
    ///
    /// When turned on, the sulphur atom stays at its place and the player pivots around it.
    /// The player swings as fast as it moved or turned, whichever is faster.
    /// When turned off, the player flies away with the speed it had in the swing
    pub fn toggle_swing(&mut self) {
        let (x, y) = self.swing_lever();
        if self.swing_pivot.take().is_some() {
            let swing_speed = self.turn_speed.to_radians();
            let speed = swing_speed.abs() * x.hypot(y);
            let factor = swing_speed * (MAX_SPEED / speed.max(MAX_SPEED));
            (self.speed_x, self.speed_y) = (-y * factor, x * factor);
        } else {
            self.swing_pivot = Some((self.x - x, self.y - y));
            let swing_speed = self.to_swing_speed();
            if swing_speed.abs() > self.turn_speed.abs() {
                self.turn_speed = swing_speed;
            }
            let speed = self.turn_speed.abs().max(MIN_SWING_SPEED);
            self.turn_speed = speed.copysign(self.turn_speed);
            (self.speed_x, self.speed_y) = (0.0, 0.0);
        }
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

    /// Where each laser starts and where it has its crosshair.
    /// The crosshair is the only place where a laser does damage.
    /// These can be over an edge of the world
    #[must_use]
    pub fn lasers(&self) -> Vec<LaserLine> {
        let length = self.amino_acid.laser_length();
        let to_line = |Laser { start, angle }| {
            let (sine, cosine) = angle.to_radians().sin_cos();
            LaserLine {
                start: self.to_world(start),
                crosshair: self.to_world((start.0 + length * cosine, start.1 + length * sine)),
            }
        };
        self.amino_acid.lasers().into_iter().map(to_line).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::amino_acid::MAIN_LASER;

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
        for amino_acid in [AminoAcid::Alanine, AminoAcid::Gaba] {
            let mut player = Player::new(amino_acid, 50.0, 60.0);
            player.rotation = 70.0;
            player.accelerate();
            let (x, y) = player.to_world(player.amino_acid.propulsion_start());
            let push = (player.y - y).atan2(player.x - x).to_degrees();
            let movement = player.speed_y.atan2(player.speed_x).to_degrees();
            assert!((push - movement).abs() < 1.0);
        }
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
            for LaserLine { start, crosshair } in player.lasers() {
                let length = (crosshair.0 - start.0).hypot(crosshair.1 - start.1);
                assert!((length - amino_acid.laser_length()).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn the_laser_turns_with_the_player() {
        let mut player = create_test_player();
        // Then the laser points to the right
        player.rotation = -IMAGE_ROTATION - MAIN_LASER.angle;
        let LaserLine { start, crosshair } = player.lasers()[0];
        assert!((start.1 - crosshair.1).abs() < 1e-9);
        assert!(start.0 > player.x);
        assert!(crosshair.0 > start.0);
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

    fn get_sulphur(player: &Player) -> (f64, f64) {
        player.to_world(player.amino_acid.sulphur().unwrap())
    }

    #[test]
    fn a_player_pivots_around_its_sulphur_atom() {
        for amino_acid in [AminoAcid::Cysteine, AminoAcid::Methionine] {
            let mut player = Player::new(amino_acid, 300.0, 300.0);
            let before = get_sulphur(&player);
            player.toggle_swing();
            // A player that stands still starts to swing too
            for _ in 0..60 {
                player.step(600.0);
                let after = get_sulphur(&player);
                assert!((after.0 - before.0).hypot(after.1 - before.1) < 1e-9);
            }
            // Halfway the circle, the player is at the other side of the sulphur atom
            assert!((player.rotation - 180.0).abs() < 1e-9);
            assert!((player.x - (2.0 * before.0 - 300.0)).abs() < 1e-9);
            assert!((player.y - (2.0 * before.1 - 300.0)).abs() < 1e-9);
        }
    }

    #[test]
    fn a_fast_player_swings_fast_and_flies_away_as_fast() {
        let mut player = Player::new(AminoAcid::Cysteine, 300.0, 300.0);
        // At this rotation, the sulphur atom is straight above the center
        player.rotation = -IMAGE_ROTATION;
        player.speed_x = -4.0;
        player.toggle_swing();
        assert!(player.turn_speed > MIN_SWING_SPEED);
        player.step(600.0);
        assert!(player.speed_x.abs() < 1e-9);
        player.toggle_swing();
        assert!((player.speed_x.hypot(player.speed_y) - 4.0).abs() < 1e-9);
        // It continues in the direction of the swing
        assert!(player.speed_x < 0.0);
        assert!(player.speed_y < 0.0);
    }

    #[test]
    fn a_player_flies_away_with_at_most_the_maximum_speed() {
        let mut player = Player::new(AminoAcid::Methionine, 300.0, 300.0);
        player.turn_speed = -90.0;
        player.toggle_swing();
        player.step(600.0);
        player.toggle_swing();
        assert!((player.speed_x.hypot(player.speed_y) - MAX_SPEED).abs() < 1e-9);
    }

    #[test]
    fn accelerating_changes_the_swing() {
        let mut player = Player::new(AminoAcid::Cysteine, 300.0, 300.0);
        player.toggle_swing();
        player.decelerate();
        player.step(600.0);
        assert!(player.turn_speed > MIN_SWING_SPEED);
        player.accelerate();
        player.accelerate();
        player.step(600.0);
        assert!(player.turn_speed < MIN_SWING_SPEED);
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
