//! The 20 amino acids. See the section 'Amino acids' of the requirements

use crate::power::PowerType;

/// The amino acids, in alphabetical order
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
}

/// How to draw the image of an amino acid
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImageLayout {
    /// The width and height of the original image, in pixels
    pub original_size: (f32, f32),
    /// The place in the original image around which the amino acid turns, in pixels
    pub center: (f32, f32),
    /// The place of the alpha-hydrogen in the original image, in pixels.
    /// Glycine has two of these, of which this is the left one
    pub alpha_hydrogen: (f32, f32),
    /// The scale at which the original image is shown
    pub scale: f32,
}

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
    /// All amino acids, in alphabetical order
    pub const ALL: [Self; 20] = [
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
        }
    }

    /// The path of the image, in the `assets` folder
    #[must_use]
    pub fn image_path(self) -> String {
        let file_name = self.name().to_lowercase().replace(' ', "_");
        format!("amino_acids/{file_name}.png")
    }

    /// The power
    #[must_use]
    pub fn power(self) -> PowerType {
        match self {
            Self::Alanine => PowerType::CeaseFire,
            Self::Arginine | Self::Serine => PowerType::MixSpeeds,
            Self::Asparagine => PowerType::ReverseSpeed,
            Self::AsparticAcid => PowerType::Slowdown,
            Self::Cysteine => PowerType::SwitchPlayers,
            Self::GlutamicAcid => PowerType::Teleport,
            Self::Glutamine => PowerType::Kamikaze,
            Self::Glycine => PowerType::StopBullets,
            Self::Histidine => PowerType::TurboBoost,
            Self::Isoleucine => PowerType::Health,
            Self::Leucine
            | Self::Lysine
            | Self::Methionine
            | Self::Phenylalanine
            | Self::Proline
            | Self::Threonine
            | Self::Tryptophan
            | Self::Tyrosine
            | Self::Valine => PowerType::Shield,
        }
    }

    /// The previous amino acid in the alphabet. The first one has none, so it stays the same
    #[must_use]
    pub fn previous(self) -> Self {
        Self::ALL[(self as usize).saturating_sub(1)]
    }

    /// The next amino acid in the alphabet. The last one has none, so it stays the same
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
            Self::Cysteine => (743.0, 673.0, 315.0, 412.0, 97.0, (314.0, 559.0)),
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
    fn next_on_valine_does_nothing() {
        assert_eq!(AminoAcid::Valine.next(), AminoAcid::Valine);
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
        for pair in AminoAcid::ALL.windows(2) {
            assert!(pair[0].name() < pair[1].name());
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
    fn the_theme_of_the_website_uses_the_bullet_of_the_game() {
        assert_eq!(
            std::fs::read("docs/sprites/bullet.png").unwrap(),
            std::fs::read("assets/bullet.png").unwrap()
        );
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
    fn each_amino_acid_has_its_power() {
        let expected_powers = [
            PowerType::CeaseFire,
            PowerType::MixSpeeds,
            PowerType::ReverseSpeed,
            PowerType::Slowdown,
            PowerType::SwitchPlayers,
            PowerType::Teleport,
            PowerType::Kamikaze,
            PowerType::StopBullets,
            PowerType::TurboBoost,
            PowerType::Health,
            PowerType::Shield,
            PowerType::Shield,
            PowerType::Shield,
            PowerType::Shield,
            PowerType::Shield,
            PowerType::MixSpeeds,
            PowerType::Shield,
            PowerType::Shield,
            PowerType::Shield,
            PowerType::Shield,
        ];
        assert_eq!(AminoAcid::ALL.map(AminoAcid::power), expected_powers);
    }
}
