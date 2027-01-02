//! The 20 amino acids and the 3 hidden fighters. See the section 'Amino acids' of the requirements

use crate::power::PowerType;

/// The amino acids, in alphabetical order, followed by the hidden fighters
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AminoAcid {
    Alanine,
    Arginine,
    Asparagine,
    AsparticAcid,
    Cysteine,
    GlutamicAcid,
    Glutamine,
    Glycine,
    Histidine,
    Isoleucine,
    Leucine,
    Lysine,
    Methionine,
    Phenylalanine,
    Proline,
    Serine,
    Threonine,
    Tryptophan,
    Tyrosine,
    Valine,
    Gaba,
    Pyrrolysine,
    Selenocysteine,
}

/// How to draw the image of an amino acid
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageLayout {
    /// The width and height of the original image, in pixels
    pub original_size: (f32, f32),
    /// The place in the original image around which the amino acid turns, in pixels
    pub center: (f32, f32),
    /// The place of the alpha-hydrogen in the original image, in pixels.
    /// Glycine and GABA have two of these, of which this is the left one
    pub alpha_hydrogen: (f32, f32),
    /// The scale at which the original image is shown
    pub scale: f32,
}

/// Where a laser is on an amino acid, when the image is upright
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Laser {
    /// The hydrogen atom of the OH of a COOH group,
    /// from the center of the amino acid, in pixels. Positive y is down
    pub start: (f64, f64),
    /// The direction from the oxygen to the hydrogen atom of that OH,
    /// in degrees, clockwise
    pub angle: f64,
}

/// The laser at the main COOH group, which is the same for all amino acids
pub const MAIN_LASER: Laser = Laser {
    start: (33.0, 6.2),
    angle: 28.4,
};

impl ImageLayout {
    /// The place of the alpha-hydrogen, from the center of the amino acid,
    /// as shown on the screen when the image is upright, in pixels. Positive y is down
    #[must_use]
    pub fn alpha_hydrogen_from_center(&self) -> (f32, f32) {
        (
            (self.alpha_hydrogen.0 - self.center.0) * self.scale,
            (self.alpha_hydrogen.1 - self.center.1) * self.scale,
        )
    }
}

impl AminoAcid {
    /// All amino acids, in alphabetical order, followed by the hidden fighters
    pub const ALL: [Self; 23] = [
        Self::Alanine,
        Self::Arginine,
        Self::Asparagine,
        Self::AsparticAcid,
        Self::Cysteine,
        Self::GlutamicAcid,
        Self::Glutamine,
        Self::Glycine,
        Self::Histidine,
        Self::Isoleucine,
        Self::Leucine,
        Self::Lysine,
        Self::Methionine,
        Self::Phenylalanine,
        Self::Proline,
        Self::Serine,
        Self::Threonine,
        Self::Tryptophan,
        Self::Tyrosine,
        Self::Valine,
        Self::Gaba,
        Self::Pyrrolysine,
        Self::Selenocysteine,
    ];

    /// The name, as shown to the players
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Alanine => "Alanine",
            Self::Arginine => "Arginine",
            Self::Asparagine => "Asparagine",
            Self::AsparticAcid => "Aspartic acid",
            Self::Cysteine => "Cysteine",
            Self::GlutamicAcid => "Glutamic acid",
            Self::Glutamine => "Glutamine",
            Self::Glycine => "Glycine",
            Self::Histidine => "Histidine",
            Self::Isoleucine => "Isoleucine",
            Self::Leucine => "Leucine",
            Self::Lysine => "Lysine",
            Self::Methionine => "Methionine",
            Self::Phenylalanine => "Phenylalanine",
            Self::Proline => "Proline",
            Self::Serine => "Serine",
            Self::Threonine => "Threonine",
            Self::Tryptophan => "Tryptophan",
            Self::Tyrosine => "Tyrosine",
            Self::Valine => "Valine",
            Self::Gaba => "GABA",
            Self::Pyrrolysine => "Pyrrolysine",
            Self::Selenocysteine => "Selenocysteine",
        }
    }

    /// The path of the image, in the `assets` folder
    #[must_use]
    pub fn image_path(self) -> String {
        let file_name = self.name().to_lowercase().replace(' ', "_");
        format!("amino_acids/{file_name}.png")
    }

    /// The power. Some amino acids have none yet.
    /// Those with a benzene ring in their side group have a shield
    #[must_use]
    pub fn power(self) -> Option<PowerType> {
        match self {
            Self::Alanine => Some(PowerType::CeaseFire),
            // These have an NH2 group in their side group
            Self::Arginine | Self::Asparagine | Self::Glutamine | Self::Lysine => {
                Some(PowerType::MoveSideways)
            }
            Self::Serine => Some(PowerType::MixSpeeds),
            Self::AsparticAcid => Some(PowerType::Slowdown),
            // These have a sulphur atom in their side group
            Self::Cysteine | Self::Methionine => Some(PowerType::SulphurSwing),
            Self::GlutamicAcid => Some(PowerType::Teleport),
            Self::Glycine => Some(PowerType::StopPlayers),
            Self::Histidine => Some(PowerType::TurboBoost),
            Self::Isoleucine => Some(PowerType::Health),
            Self::Phenylalanine | Self::Tryptophan | Self::Tyrosine => Some(PowerType::Shield),
            Self::Leucine
            | Self::Proline
            | Self::Threonine
            | Self::Valine
            | Self::Gaba
            | Self::Pyrrolysine
            | Self::Selenocysteine => None,
        }
    }

    /// The molecular mass, in gram per mole
    #[must_use]
    pub fn molecular_mass(self) -> f64 {
        match self {
            Self::Alanine => 89.09,
            Self::Arginine => 174.20,
            Self::Asparagine => 132.12,
            Self::AsparticAcid => 133.10,
            Self::Cysteine => 121.16,
            Self::GlutamicAcid => 147.13,
            Self::Glutamine => 146.15,
            Self::Glycine => 75.07,
            Self::Histidine => 155.16,
            Self::Isoleucine | Self::Leucine => 131.17,
            Self::Lysine => 146.19,
            Self::Methionine => 149.21,
            Self::Phenylalanine => 165.19,
            Self::Proline => 115.13,
            Self::Serine => 105.09,
            Self::Threonine => 119.12,
            Self::Tryptophan => 204.23,
            Self::Tyrosine => 181.19,
            Self::Valine => 117.15,
            Self::Gaba => 103.12,
            Self::Pyrrolysine => 255.32,
            Self::Selenocysteine => 168.07,
        }
    }

    /// The sulphur atom, from the center of the amino acid, when the image is upright,
    /// in pixels. Most amino acids have none
    #[must_use]
    pub fn sulphur(self) -> Option<(f64, f64)> {
        match self {
            Self::Cysteine => Some((0.0, -25.3)),
            Self::Methionine => Some((0.0, -38.0)),
            _ => None,
        }
    }

    /// The nitrogen atom of the main NH2 group, from the center of the amino acid,
    /// when the image is upright, in pixels. This is the propulsion:
    /// a player accelerates in the opposite direction.
    /// In GABA, it is at the other end of the molecule, yet in the same direction
    #[must_use]
    pub fn propulsion_start(self) -> (f64, f64) {
        if self == Self::Gaba {
            (-32.7, 18.6)
        } else {
            (-10.9, 6.2)
        }
    }

    /// The lasers: one at the main COOH group,
    /// and another one at the COOH group of the side group, if there is one
    #[must_use]
    pub fn lasers(self) -> Vec<Laser> {
        let mut lasers = vec![MAIN_LASER];
        match self {
            Self::AsparticAcid => lasers.push(Laser {
                start: (21.5, -25.0),
                angle: 31.5,
            }),
            Self::GlutamicAcid => lasers.push(Laser {
                start: (21.5, -37.5),
                angle: 31.5,
            }),
            _ => {}
        }
        lasers
    }

    /// The distance between the start of the laser and its crosshair, in pixels.
    /// The lighter the amino acid, the further away
    #[must_use]
    pub fn laser_length(self) -> f64 {
        22_500.0 / self.molecular_mass()
    }

    /// The hit points that a player loses when it is in the crosshair for a complete shot.
    /// The heavier the amino acid, the more damage.
    /// Proline does 5 times more damage, due to its circular nature
    #[must_use]
    pub fn laser_damage(self) -> f64 {
        let factor = if self == Self::Proline { 5.0 } else { 1.0 };
        0.1 * self.molecular_mass() * factor
    }

    /// The number of frames between two shots of the laser.
    /// Proline recharges 5 times slower, due to its circular nature
    #[must_use]
    pub fn laser_recharge_duration(self) -> u32 {
        // 5 seconds and 1 second
        if self == Self::Proline { 300 } else { 60 }
    }

    /// The previous amino acid in the list. The first one has none, so it stays the same
    #[must_use]
    pub fn previous(self) -> Self {
        Self::ALL[(self as usize).saturating_sub(1)]
    }

    /// The next amino acid in the list. The last one has none, so it stays the same
    #[must_use]
    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1).min(Self::ALL.len() - 1)]
    }

    /// How to draw the image: all amino acids are scaled to have atoms of the same size
    #[must_use]
    pub fn image_layout(self) -> ImageLayout {
        // The size of an atom in the original image determines the scale
        let (width, height, center_x, center_y, atom_size, alpha_hydrogen) = match self {
            Self::Alanine => (781.0, 640.0, 326.0, 362.0, 103.0, (325.0, 519.0)),
            Self::Arginine => (543.0, 921.0, 231.0, 730.0, 70.0, (230.0, 837.0)),
            Self::Asparagine => (675.0, 740.0, 286.0, 502.0, 88.0, (286.0, 636.0)),
            Self::AsparticAcid => (743.0, 673.0, 314.0, 411.0, 97.0, (314.0, 559.0)),
            // Selenocysteine has a selenium instead of a sulphur atom
            Self::Cysteine | Self::Selenocysteine => {
                (743.0, 673.0, 315.0, 412.0, 97.0, (314.0, 559.0))
            }
            Self::GlutamicAcid => (674.0, 741.0, 285.0, 504.0, 88.0, (285.0, 637.0)),
            Self::Glutamine => (607.0, 805.0, 249.0, 586.0, 81.0, (249.0, 709.0)),
            Self::Glycine => (792.0, 451.0, 336.0, 172.0, 103.0, (231.0, 51.0)),
            Self::Histidine => (624.0, 801.0, 266.0, 580.0, 81.0, (264.0, 705.0)),
            Self::Isoleucine => (669.0, 746.0, 282.0, 512.0, 87.0, (282.0, 644.0)),
            Self::Leucine => (660.0, 741.0, 272.0, 504.0, 88.0, (271.0, 637.0)),
            Self::Lysine => (578.0, 865.0, 246.0, 663.0, 76.0, (244.0, 776.0)),
            Self::Methionine => (597.0, 838.0, 253.0, 628.0, 78.0, (252.0, 746.0)),
            Self::Phenylalanine => (587.0, 832.0, 243.0, 623.0, 78.0, (242.0, 740.0)),
            Self::Proline => (805.0, 621.0, 384.0, 364.0, 95.0, (383.0, 507.0)),
            Self::Serine => (742.0, 673.0, 315.0, 412.0, 97.0, (314.0, 559.0)),
            Self::Threonine => (745.0, 670.0, 315.0, 408.0, 97.0, (314.0, 556.0)),
            Self::Tryptophan => (673.0, 742.0, 377.0, 560.0, 67.0, (377.0, 662.0)),
            Self::Tyrosine => (568.0, 862.0, 235.0, 657.0, 76.0, (234.0, 772.0)),
            Self::Valine => (745.0, 670.0, 315.0, 409.0, 97.0, (314.0, 556.0)),
            Self::Gaba => (992.0, 583.0, 559.0, 166.0, 97.0, (464.0, 53.0)),
            Self::Pyrrolysine => (893.0, 1716.0, 460.0, 1443.0, 97.0, (460.0, 1591.0)),
        };
        ImageLayout {
            original_size: (width, height),
            center: (center_x, center_y),
            alpha_hydrogen,
            scale: 0.12 * 70.0 / atom_size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn next_on_the_last_hidden_fighter_does_nothing() {
        let last = AminoAcid::Selenocysteine;
        assert_eq!(last.next(), last);
    }

    #[test]
    fn previous_on_alanine_does_nothing() {
        assert_eq!(AminoAcid::Alanine.previous(), AminoAcid::Alanine);
    }

    #[test]
    fn next_and_previous_are_symmetrical() {
        assert_eq!(AminoAcid::Glycine.next().previous(), AminoAcid::Glycine);
    }

    #[test]
    fn amino_acids_are_in_alphabetical_order_without_duplicates() {
        let (amino_acids, hidden_fighters) = AminoAcid::ALL.split_at(20);
        for list in [amino_acids, hidden_fighters] {
            assert!(list.is_sorted_by(|a, b| a.name() < b.name()));
        }
        for pair in AminoAcid::ALL.windows(2) {
            assert_eq!(pair[0].next(), pair[1]);
        }
    }

    #[test]
    fn each_amino_acid_has_an_image_with_its_center_in_it() {
        for amino_acid in AminoAcid::ALL {
            let path = Path::new("assets").join(amino_acid.image_path());
            assert!(path.exists(), "{} does not exist", path.display());
            let layout = amino_acid.image_layout();
            assert!(layout.center.0 < layout.original_size.0);
            assert!(layout.center.1 < layout.original_size.1);
            assert!(layout.scale > 0.0);
        }
    }

    #[test]
    fn the_alpha_hydrogen_is_one_bond_away_from_the_center() {
        for amino_acid in AminoAcid::ALL {
            let (x, y) = amino_acid.image_layout().alpha_hydrogen_from_center();
            assert!((x.hypot(y) - 12.8).abs() < 0.5, "{}", amino_acid.name());
        }
    }

    #[test]
    fn the_theme_of_the_website_uses_the_crosshair_of_the_game() {
        assert_eq!(
            std::fs::read("docs/sprites/crosshair.png").unwrap(),
            std::fs::read("assets/crosshair.png").unwrap()
        );
    }

    #[test]
    fn a_heavier_amino_acid_has_a_shorter_laser_that_does_more_damage() {
        for light in AminoAcid::ALL {
            for heavy in AminoAcid::ALL {
                if light.molecular_mass() < heavy.molecular_mass() {
                    assert!(light.laser_length() > heavy.laser_length());
                    // Proline is special
                    if light != AminoAcid::Proline {
                        assert!(light.laser_damage() < heavy.laser_damage());
                    }
                }
            }
        }
    }

    #[test]
    fn proline_does_5_times_more_damage_and_recharges_5_times_slower() {
        let proline = AminoAcid::Proline;
        assert!((proline.laser_damage() - 0.5 * proline.molecular_mass()).abs() < 1e-9);
        assert_eq!(
            proline.laser_recharge_duration(),
            5 * AminoAcid::Alanine.laser_recharge_duration()
        );
    }

    #[test]
    fn the_website_shows_the_mass_and_laser_of_each_amino_acid() {
        let page = std::fs::read_to_string("docs/amino_acids.md").unwrap();
        for amino_acid in AminoAcid::ALL {
            let row = page
                .lines()
                .find(|line| line.starts_with(&format!("| {} |", amino_acid.name())))
                .unwrap();
            let expected = format!(
                "| {:.2} | {:.0} | {:.1} |",
                amino_acid.molecular_mass(),
                amino_acid.laser_length(),
                amino_acid.laser_damage()
            );
            assert!(row.contains(&expected), "{expected} is absent");
        }
    }

    #[test]
    fn the_website_shows_each_amino_acid_with_the_image_of_the_game() {
        let page = std::fs::read_to_string("docs/amino_acids.md").unwrap();
        for amino_acid in AminoAcid::ALL {
            let image_path = amino_acid.image_path();
            let sprite_path = image_path.replace("amino_acids/", "sprites/");
            let name = amino_acid.name();
            assert!(page.contains(&format!("| {name} | ![{name}]({sprite_path}) |")));
            assert_eq!(
                std::fs::read(Path::new("docs").join(sprite_path)).unwrap(),
                std::fs::read(Path::new("assets").join(image_path)).unwrap()
            );
        }
    }

    #[test]
    fn only_amino_acids_with_a_sulphur_atom_can_swing() {
        for amino_acid in AminoAcid::ALL {
            let can_swing = amino_acid.power() == Some(PowerType::SulphurSwing);
            assert_eq!(amino_acid.sulphur().is_some(), can_swing);
        }
    }

    #[test]
    fn only_amino_acids_with_a_cooh_side_group_have_two_lasers() {
        for amino_acid in AminoAcid::ALL {
            let has_acid_side_group = amino_acid.name().ends_with(" acid");
            let expected = if has_acid_side_group { 2 } else { 1 };
            assert_eq!(amino_acid.lasers().len(), expected);
        }
    }

    #[test]
    fn each_amino_acid_has_its_power() {
        let expected_powers = [
            Some(PowerType::CeaseFire),
            Some(PowerType::MoveSideways),
            Some(PowerType::MoveSideways),
            Some(PowerType::Slowdown),
            Some(PowerType::SulphurSwing),
            Some(PowerType::Teleport),
            Some(PowerType::MoveSideways),
            Some(PowerType::StopPlayers),
            Some(PowerType::TurboBoost),
            Some(PowerType::Health),
            None,
            Some(PowerType::MoveSideways),
            Some(PowerType::SulphurSwing),
            Some(PowerType::Shield),
            None,
            Some(PowerType::MixSpeeds),
            None,
            Some(PowerType::Shield),
            Some(PowerType::Shield),
            None,
            None,
            None,
            None,
        ];
        assert_eq!(AminoAcid::ALL.map(AminoAcid::power), expected_powers);
    }
}
