//! A bullet. See the section 'Bullets' of the requirements

/// The number of frames that a bullet lives: 10 seconds
pub const FRAMES_TO_LIVE: u32 = 600;

/// The speed of a new bullet, in pixels per frame
pub const START_SPEED: f64 = 1.5;

/// The speed that a bullet keeps when it slows down
const SPEED_KEPT: f64 = 0.999;

/// A bullet
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bullet {
    pub x: f64,
    pub y: f64,
    /// In pixels per frame
    pub speed_x: f64,
    /// In pixels per frame, positive is down
    pub speed_y: f64,
    pub frames_left: u32,
}

impl Bullet {
    #[must_use]
    pub fn new(x: f64, y: f64, speed_x: f64, speed_y: f64) -> Self {
        Self {
            x,
            y,
            speed_x,
            speed_y,
            frames_left: FRAMES_TO_LIVE,
        }
    }

    /// Move for one frame, in a square world without borders
    pub fn step(&mut self, world_size: f64) {
        self.x = (self.x + self.speed_x).rem_euclid(world_size);
        self.y = (self.y + self.speed_y).rem_euclid(world_size);
        self.frames_left = self.frames_left.saturating_sub(1);
    }

    pub fn slow_down(&mut self) {
        self.speed_x *= SPEED_KEPT;
        self.speed_y *= SPEED_KEPT;
    }

    pub fn stop(&mut self) {
        self.speed_x = 0.0;
        self.speed_y = 0.0;
    }

    #[must_use]
    pub fn is_moving(&self) -> bool {
        self.speed_x != 0.0 || self.speed_y != 0.0
    }

    #[must_use]
    pub fn is_alive(&self) -> bool {
        self.frames_left > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bullet_moves_by_its_speed() {
        let mut bullet = Bullet::new(10.0, 20.0, 1.0, -2.0);
        bullet.step(100.0);
        assert!((bullet.x - 11.0).abs() < 1e-9);
        assert!((bullet.y - 18.0).abs() < 1e-9);
    }

    #[test]
    fn a_bullet_that_leaves_the_world_comes_back_at_the_other_side() {
        let mut bullet = Bullet::new(99.5, 0.5, 1.0, -1.0);
        bullet.step(100.0);
        assert!((bullet.x - 0.5).abs() < 1e-9);
        assert!((bullet.y - 99.5).abs() < 1e-9);
    }

    #[test]
    fn a_bullet_slows_down() {
        let mut bullet = Bullet::new(0.0, 0.0, 1.0, 1.0);
        bullet.slow_down();
        assert!((bullet.speed_x - 0.999).abs() < 1e-9);
        assert!((bullet.speed_y - 0.999).abs() < 1e-9);
    }

    #[test]
    fn a_stopped_bullet_does_not_move() {
        let mut bullet = Bullet::new(0.0, 0.0, 1.0, 1.0);
        assert!(bullet.is_moving());
        bullet.stop();
        assert!(!bullet.is_moving());
    }

    #[test]
    fn a_bullet_lives_600_frames() {
        let mut bullet = Bullet::new(0.0, 0.0, 1.0, 1.0);
        for _ in 0..599 {
            bullet.step(100.0);
        }
        assert!(bullet.is_alive());
        bullet.step(100.0);
        assert!(!bullet.is_alive());
    }
}
