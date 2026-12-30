//! The powers of the amino acids. See the section 'Powers' of the requirements

/// The powers.
/// Only cease fire, mix speeds and stop bullets have an effect yet
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerType {
    /// No one can shoot, except the player that uses it
    CeaseFire,
    /// The player gains hit points
    Health,
    /// All players lose hit points
    Kamikaze,
    /// The horizontal and vertical speed of each player are swapped
    MixSpeeds,
    /// All players move in the opposite direction
    ReverseSpeed,
    /// A temporary shield
    Shield,
    /// All players stop moving
    Slowdown,
    /// All bullets stop moving
    StopBullets,
    /// All players switch places
    SwitchPlayers,
    /// The player goes to the center of the world
    Teleport,
    /// All players go faster
    TurboBoost,
}

impl PowerType {
    /// The number of frames that the power lasts
    #[must_use]
    pub fn duration(self) -> u32 {
        match self {
            // 5 seconds
            Self::CeaseFire => 300,
            _ => 10,
        }
    }

    /// The number of frames, after the power has ended,
    /// before the player can use its power again.
    ///
    /// Without this, a cease fire could be repeated forever
    /// and only one player would be able to shoot
    #[must_use]
    pub fn recharge_duration(self) -> u32 {
        match self {
            // 10 seconds
            Self::CeaseFire => 600,
            _ => 0,
        }
    }
}

/// A power that is in use
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivePower {
    /// The index of the player that uses the power
    pub player_index: usize,
    pub power_type: PowerType,
    /// The number of frames until the power ends
    pub frames_left: u32,
}
