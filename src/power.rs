//! The powers of the amino acids. See the section 'Powers' of the requirements

/// The powers.
/// Health, slowdown, teleport and turbo boost have no effect yet
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PowerType {
    /// No one can shoot, except the player that uses it
    CeaseFire,
    /// The player gains hit points
    Health,
    /// The horizontal and vertical speed of each player are swapped
    MixSpeeds,
    /// The player moves sideways, without changing its speed
    MoveSideways,
    /// A temporary shield: lasers do no damage to the player
    Shield,
    /// All players stop moving
    Slowdown,
    /// All players stand still at once, including the player that uses it
    StopPlayers,
    /// The player pivots around its sulphur atom, until it turns this off.
    /// This power has no duration
    SulphurSwing,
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
            Self::CeaseFire | Self::Shield => 300,
            // A third of a second
            Self::MoveSideways => 20,
            _ => 10,
        }
    }

    /// The number of frames, after the power has ended,
    /// before the player can use its power again.
    ///
    /// Without this, a cease fire could be repeated forever
    /// and only one player would be able to shoot.
    /// Likewise, a player could be shielded forever, or no player be able to move
    #[must_use]
    pub fn recharge_duration(self) -> u32 {
        match self {
            // 10 seconds
            Self::CeaseFire | Self::Shield | Self::StopPlayers => 600,
            // 1 second
            Self::MoveSideways => 60,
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
