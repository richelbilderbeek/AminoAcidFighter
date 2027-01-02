//! The rules of a battle, without how it is shown.
//! See the sections 'World', 'Players', 'Laser' and 'Powers' of the requirements

use crate::amino_acid::AminoAcid;
use crate::player::{Player, SHOT_DURATION};
use crate::power::{ActivePower, PowerType};
use bevy::prelude::Resource;

/// The width and height of the world, in pixels
pub const WORLD_SIZE: f64 = 600.0;

/// The number of frames per second
pub const FRAMES_PER_SECOND: f64 = 60.0;

/// The minimum number of players
pub const MIN_NUMBER_OF_PLAYERS: usize = 2;

/// The maximum number of players
pub const MAX_NUMBER_OF_PLAYERS: usize = 4;

/// What a player can do in a battle
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Accelerate,
    Decelerate,
    TurnLeft,
    TurnRight,
    Shoot,
    UsePower,
}

/// How a battle has ended
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The index of the player that won
    Winner(usize),
    /// The last players died at the same time
    EverybodyLost,
}

/// A battle
#[derive(Clone, Debug, PartialEq, Resource)]
pub struct Battle {
    players: Vec<Player>,
    active_powers: Vec<ActivePower>,
}

impl Battle {
    /// Start a battle, with one player per amino acid.
    ///
    /// # Panics
    ///
    /// Panics if there are too few or too many amino acids
    #[must_use]
    pub fn new(amino_acids: &[AminoAcid]) -> Self {
        assert!(
            (MIN_NUMBER_OF_PLAYERS..=MAX_NUMBER_OF_PLAYERS).contains(&amino_acids.len()),
            "A battle is for {MIN_NUMBER_OF_PLAYERS} to {MAX_NUMBER_OF_PLAYERS} players"
        );
        Self::with_players(create_players(amino_acids))
    }

    /// Start a battle with these players, which can be anywhere and in any condition
    #[must_use]
    pub fn with_players(players: Vec<Player>) -> Self {
        Self {
            players,
            active_powers: Vec::new(),
        }
    }

    #[must_use]
    pub fn players(&self) -> &[Player] {
        &self.players
    }

    /// Is the player using its power?
    #[must_use]
    pub fn is_using_power(&self, player_index: usize) -> bool {
        self.active_powers
            .iter()
            .any(|power| power.player_index == player_index)
    }

    /// Does the player have a shield?
    #[must_use]
    pub fn is_shielded(&self, player_index: usize) -> bool {
        self.active_powers.iter().any(|power| {
            power.player_index == player_index && power.power_type == PowerType::Shield
        })
    }

    /// The indices of the players that use a cease fire
    pub fn cease_fire_users(&self) -> impl Iterator<Item = usize> {
        self.active_powers
            .iter()
            .filter(|power| power.power_type == PowerType::CeaseFire)
            .map(|power| power.player_index)
    }

    /// Can this player shoot?
    /// A cease fire stops all players from shooting, except the player that uses it
    #[must_use]
    pub fn can_shoot(&self, player_index: usize) -> bool {
        self.players[player_index].is_alive()
            && self.cease_fire_users().all(|user| user == player_index)
    }

    /// Let a player do something. Players that are absent or dead do nothing
    pub fn do_action(&mut self, player_index: usize, action: Action) {
        let Some(player) = self
            .players
            .get_mut(player_index)
            .filter(|player| player.is_alive())
        else {
            return;
        };
        match action {
            Action::Accelerate => player.accelerate(),
            Action::Decelerate => player.decelerate(),
            Action::TurnLeft => player.turn_left(),
            Action::TurnRight => player.turn_right(),
            // The laser shoots in the next frame, if it is recharged
            Action::Shoot => player.wants_to_shoot = true,
            Action::UsePower => self.use_power(player_index),
        }
    }

    fn use_power(&mut self, player_index: usize) {
        let player = &mut self.players[player_index];
        let Some(power_type) = player
            .amino_acid
            .power()
            .filter(|_| player.frames_until_power == 0)
        else {
            return;
        };
        if power_type == PowerType::SulphurSwing {
            // This lasts until the player turns it off
            player.toggle_swing();
            return;
        }
        player.frames_until_power = power_type.duration() + power_type.recharge_duration();
        self.active_powers.push(ActivePower {
            player_index,
            power_type,
            frames_left: power_type.duration(),
        });
        match power_type {
            PowerType::MixSpeeds => {
                for player in &mut self.players {
                    std::mem::swap(&mut player.speed_x, &mut player.speed_y);
                }
            }
            PowerType::StopPlayers => self.players.iter_mut().for_each(Player::stop),
            // A cease fire, move sideways and shield have effect while active,
            // the others have no effect yet
            _ => {}
        }
    }

    /// Let one frame pass
    pub fn step(&mut self) {
        for player in &mut self.players {
            player.step(WORLD_SIZE);
        }
        for power in &self.active_powers {
            if power.power_type == PowerType::MoveSideways {
                self.players[power.player_index].move_sideways(WORLD_SIZE);
            }
        }
        for index in 0..self.players.len() {
            let is_allowed_to_shoot = self.can_shoot(index);
            self.players[index].step_laser(is_allowed_to_shoot);
        }
        self.do_damage();
        for power in &mut self.active_powers {
            power.frames_left = power.frames_left.saturating_sub(1);
        }
        self.active_powers.retain(|power| power.frames_left > 0);
    }

    /// Let the lasers do damage to the other players.
    /// All lasers do so at the same time, so that two players can kill each other
    fn do_damage(&mut self) {
        let lasers: Vec<_> = self
            .players
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, shooter)| shooter.is_shooting())
            .flat_map(|(index, shooter)| {
                let damage = shooter.amino_acid.laser_damage() / f64::from(SHOT_DURATION);
                shooter
                    .lasers()
                    .into_iter()
                    .map(move |laser| (index, laser.crosshair, damage))
            })
            .collect();
        let is_shielded: Vec<_> = (0..self.players.len())
            .map(|player_index| self.is_shielded(player_index))
            .collect();
        for (player_index, player) in self.players.iter_mut().enumerate() {
            if is_shielded[player_index] {
                continue;
            }
            for &(shooter_index, crosshair, damage) in &lasers {
                if shooter_index != player_index && player.is_hit_by(crosshair, WORLD_SIZE) {
                    player.hit_points -= damage;
                }
            }
        }
    }

    /// How the battle has ended, if it has
    #[must_use]
    pub fn outcome(&self) -> Option<Outcome> {
        let mut alive = self
            .players
            .iter()
            .enumerate()
            .filter(|(_, player)| player.is_alive())
            .map(|(index, _)| index);
        match (alive.next(), alive.next()) {
            (None, _) => Some(Outcome::EverybodyLost),
            (Some(index), None) => Some(Outcome::Winner(index)),
            (Some(_), Some(_)) => None,
        }
    }
}

/// Create the players at their start positions
#[must_use]
pub fn create_players(amino_acids: &[AminoAcid]) -> Vec<Player> {
    let (low, high) = (WORLD_SIZE * 0.25, WORLD_SIZE * 0.75);
    let positions = [(low, low), (high, low), (low, high), (high, high)];
    amino_acids
        .iter()
        .zip(positions)
        .map(|(&amino_acid, (x, y))| Player::new(amino_acid, x, y))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::LaserLine;

    /// Player 1 has cease fire, player 2 has stop players, player 3 has mix speeds
    fn create_test_battle() -> Battle {
        Battle::new(&[AminoAcid::Alanine, AminoAcid::Glycine, AminoAcid::Serine])
    }

    fn step(battle: &mut Battle, number_of_frames: u32) {
        for _ in 0..number_of_frames {
            battle.step();
        }
    }

    #[test]
    fn players_start_in_the_corners() {
        let players = create_players(&[AminoAcid::Valine; 4]);
        assert_eq!(players.len(), 4);
        assert!(players[0].x < players[1].x);
        assert!(players[0].y < players[2].y);
        assert_eq!((players[3].x, players[3].y), (players[1].x, players[2].y));
    }

    #[test]
    #[should_panic(expected = "A battle is for 2 to 4 players")]
    fn a_battle_with_one_player_is_not_possible() {
        let _ = Battle::new(&[AminoAcid::Alanine]);
    }

    #[test]
    #[should_panic(expected = "A battle is for 2 to 4 players")]
    fn a_battle_with_five_players_is_not_possible() {
        let _ = Battle::new(&[AminoAcid::Alanine; 5]);
    }

    #[test]
    fn a_player_can_shoot() {
        let mut battle = create_test_battle();
        battle.do_action(0, Action::Shoot);
        battle.step();
        assert!(battle.players()[0].is_shooting());
        assert!(!battle.players()[1].is_shooting());
    }

    /// Put a player such that the crosshair of another player is in its weak spot
    fn put_in_crosshair(battle: &mut Battle, player_index: usize, shooter_index: usize) {
        let crosshair = battle.players[shooter_index].lasers()[0].crosshair;
        let weak_spot = battle.players[player_index].weak_spot();
        let player = &mut battle.players[player_index];
        player.x = (player.x + crosshair.0 - weak_spot.0).rem_euclid(WORLD_SIZE);
        player.y = (player.y + crosshair.1 - weak_spot.1).rem_euclid(WORLD_SIZE);
    }

    #[test]
    fn an_absent_player_does_nothing() {
        let mut battle = create_test_battle();
        battle.do_action(3, Action::Shoot);
        assert_eq!(battle, create_test_battle());
    }

    #[test]
    fn a_dead_player_does_nothing() {
        let mut battle = create_test_battle();
        battle.players[0].hit_points = 0.0;
        let before = battle.clone();
        for action in [Action::Accelerate, Action::Shoot, Action::UsePower] {
            battle.do_action(0, action);
        }
        assert_eq!(battle, before);
    }

    #[test]
    fn a_player_can_move_and_turn() {
        let mut battle = create_test_battle();
        battle.do_action(0, Action::Accelerate);
        battle.do_action(1, Action::Decelerate);
        battle.do_action(0, Action::TurnLeft);
        battle.do_action(1, Action::TurnRight);
        battle.step();
        let players = battle.players();
        assert!(players[0].x > WORLD_SIZE * 0.25);
        assert!(players[1].x < WORLD_SIZE * 0.75);
        assert!(players[0].rotation < 0.0);
        assert!(players[1].rotation > 0.0);
    }

    #[test]
    fn players_remain_in_the_world() {
        let mut battle = create_test_battle();
        battle.do_action(0, Action::Accelerate);
        battle.do_action(1, Action::Decelerate);
        for _ in 0..10_000 {
            battle.step();
            for player in battle.players() {
                assert!((0.0..WORLD_SIZE).contains(&player.x));
                assert!((0.0..WORLD_SIZE).contains(&player.y));
            }
        }
    }

    #[test]
    fn a_laser_does_damage_only_in_its_crosshair() {
        let mut battle = create_test_battle();
        put_in_crosshair(&mut battle, 1, 0);
        // Player 3 is halfway the laser
        let LaserLine { start, crosshair } = battle.players[0].lasers()[0];
        let weak_spot = battle.players[2].weak_spot();
        battle.players[2].x += f64::midpoint(start.0, crosshair.0) - weak_spot.0;
        battle.players[2].y += f64::midpoint(start.1, crosshair.1) - weak_spot.1;
        battle.do_action(0, Action::Shoot);
        battle.step();
        let expected_damage = 0.1 * 89.09 / 30.0;
        let damages: Vec<_> = battle
            .players()
            .iter()
            .map(|player| 100.0 - player.hit_points)
            .collect();
        assert!(damages[0].abs() < 1e-9);
        assert!((damages[1] - expected_damage).abs() < 1e-9);
        assert!(damages[2].abs() < 1e-9);
    }

    #[test]
    fn a_laser_that_is_off_does_no_damage() {
        let mut battle = create_test_battle();
        put_in_crosshair(&mut battle, 1, 0);
        battle.step();
        assert!((battle.players()[1].hit_points - 100.0).abs() < 1e-9);
    }

    #[test]
    fn a_player_does_not_damage_itself() {
        for amino_acid in AminoAcid::ALL {
            let mut battle = Battle::new(&[amino_acid; 2]);
            // Player 2 is out of reach
            battle.players[1].hit_points = 0.0;
            for _ in 0..3600 {
                battle.players[0].rotation += 0.1;
                battle.do_action(0, Action::Shoot);
                battle.step();
            }
            assert!((battle.players()[0].hit_points - 100.0).abs() < 1e-9);
        }
    }

    #[test]
    fn a_power_ends() {
        let mut battle = create_test_battle();
        battle.do_action(1, Action::UsePower);
        assert!(battle.is_using_power(1));
        assert!(!battle.is_using_power(0));
        step(&mut battle, PowerType::StopPlayers.duration());
        assert!(!battle.is_using_power(1));
    }

    #[test]
    fn a_cease_fire_stops_the_other_players_from_shooting() {
        let mut battle = create_test_battle();
        battle.do_action(0, Action::UsePower);
        battle.do_action(1, Action::Shoot);
        battle.do_action(2, Action::Shoot);
        battle.step();
        assert!(battle.players().iter().all(|player| !player.is_shooting()));
    }

    #[test]
    fn a_cease_fire_does_not_apply_to_the_player_that_uses_it() {
        let mut battle = create_test_battle();
        battle.do_action(0, Action::UsePower);
        battle.do_action(0, Action::Shoot);
        battle.step();
        assert!(battle.players()[0].is_shooting());
    }

    #[test]
    fn two_cease_fires_stop_everyone_from_shooting() {
        let mut battle = Battle::new(&[AminoAcid::Alanine; 2]);
        battle.do_action(0, Action::UsePower);
        battle.do_action(1, Action::UsePower);
        assert!(!battle.can_shoot(0));
        assert!(!battle.can_shoot(1));
    }

    #[test]
    fn a_cease_fire_ends_after_5_seconds() {
        let mut battle = create_test_battle();
        battle.do_action(0, Action::UsePower);
        step(&mut battle, 299);
        assert!(!battle.can_shoot(1));
        step(&mut battle, 1);
        assert!(battle.can_shoot(1));
    }

    #[test]
    fn a_cease_fire_can_only_be_used_again_10_seconds_after_it_ended() {
        let mut battle = create_test_battle();
        battle.do_action(0, Action::UsePower);
        step(&mut battle, 300 + 599);
        battle.do_action(0, Action::UsePower);
        assert!(!battle.is_using_power(0));
        step(&mut battle, 1);
        battle.do_action(0, Action::UsePower);
        assert!(battle.is_using_power(0));
    }

    #[test]
    fn a_shield_protects_against_lasers_for_5_seconds() {
        let mut battle = Battle::new(&[AminoAcid::Alanine, AminoAcid::Tyrosine]);
        put_in_crosshair(&mut battle, 1, 0);
        battle.do_action(1, Action::UsePower);
        for _ in 0..300 {
            assert!(battle.is_shielded(1));
            assert!(!battle.is_shielded(0));
            battle.do_action(0, Action::Shoot);
            battle.step();
        }
        assert!((battle.players()[1].hit_points - 100.0).abs() < 1e-9);
        assert!(!battle.is_shielded(1));
        for _ in 0..90 {
            battle.do_action(0, Action::Shoot);
            battle.step();
        }
        // In each period of 90 frames, there is one complete shot
        assert!((battle.players()[1].hit_points - (100.0 - 8.909)).abs() < 1e-9);
    }

    #[test]
    fn a_player_can_move_sideways() {
        let mut battle = Battle::new(&[AminoAcid::Lysine; 2]);
        let before = battle.players()[0];
        battle.do_action(0, Action::UsePower);
        step(&mut battle, 30);
        let after = battle.players()[0];
        // The player points to the right, so it moves down
        assert!((after.x - before.x).abs() < 1e-9);
        assert!((after.y - before.y - 60.0).abs() < 1e-9);
        assert_eq!((after.speed_x, after.speed_y), (0.0, 0.0));
    }

    #[test]
    fn a_laser_at_a_side_group_does_damage_too() {
        for amino_acid in [AminoAcid::AsparticAcid, AminoAcid::GlutamicAcid] {
            let mut battle = Battle::new(&[amino_acid, AminoAcid::Alanine]);
            put_in_crosshair(&mut battle, 1, 0);
            // From the crosshair of the main laser to that of the side group
            let lasers = battle.players[0].lasers();
            battle.players[1].x += lasers[1].crosshair.0 - lasers[0].crosshair.0;
            battle.players[1].y += lasers[1].crosshair.1 - lasers[0].crosshair.1;
            battle.do_action(0, Action::Shoot);
            step(&mut battle, SHOT_DURATION);
            let damage = 100.0 - battle.players()[1].hit_points;
            assert!((damage - amino_acid.laser_damage()).abs() < 1e-9);
        }
    }

    #[test]
    fn a_sulphur_swing_lasts_until_it_is_turned_off() {
        let mut battle = Battle::new(&[AminoAcid::Methionine; 2]);
        battle.do_action(0, Action::UsePower);
        step(&mut battle, 1000);
        assert!(battle.players()[0].swing_pivot.is_some());
        assert!(battle.players()[1].swing_pivot.is_none());
        battle.do_action(0, Action::UsePower);
        assert!(battle.players()[0].swing_pivot.is_none());
        // It can be used again at once
        battle.do_action(0, Action::UsePower);
        assert!(battle.players()[0].swing_pivot.is_some());
    }

    #[test]
    fn an_amino_acid_without_a_power_cannot_use_it() {
        let mut battle = Battle::new(&[AminoAcid::Proline; 2]);
        battle.do_action(0, Action::UsePower);
        assert!(!battle.is_using_power(0));
    }

    #[test]
    fn stop_players_stops_all_players() {
        let mut battle = create_test_battle();
        for index in 0..3 {
            battle.do_action(index, Action::Accelerate);
            battle.do_action(index, Action::TurnLeft);
        }
        battle.do_action(1, Action::UsePower);
        for player in battle.players() {
            assert_eq!(
                (player.speed_x, player.speed_y, player.turn_speed),
                (0.0, 0.0, 0.0)
            );
        }
    }

    #[test]
    fn mix_speeds_swaps_the_horizontal_and_vertical_speeds() {
        let mut battle = create_test_battle();
        for index in 0..3 {
            battle.players[index].rotation = 30.0 * index as f64;
            battle.do_action(index, Action::Accelerate);
        }
        let before = battle.players().to_vec();
        battle.do_action(2, Action::UsePower);
        for (before, after) in before.iter().zip(battle.players()) {
            assert_eq!(
                (before.speed_x, before.speed_y),
                (after.speed_y, after.speed_x)
            );
        }
    }

    #[test]
    fn the_last_player_alive_wins() {
        let mut battle = create_test_battle();
        assert_eq!(battle.outcome(), None);
        battle.players[0].hit_points = 0.0;
        assert_eq!(battle.outcome(), None);
        battle.players[2].hit_points = -0.01;
        assert_eq!(battle.outcome(), Some(Outcome::Winner(1)));
    }

    #[test]
    fn everybody_loses_when_the_last_players_die_at_the_same_time() {
        let mut battle = create_test_battle();
        for player in &mut battle.players {
            player.hit_points = 0.0;
        }
        assert_eq!(battle.outcome(), Some(Outcome::EverybodyLost));
    }
}
