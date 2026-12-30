//! The DNA triplets, also called codons, that correspond to the amino acids.
//! See the section 'Choose the amino acids screen' of the requirements

use crate::amino_acid::AminoAcid;

/// The nucleotides of DNA, in alphabetical order
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nucleotide {
    A,
    C,
    G,
    T,
}

impl Nucleotide {
    /// All nucleotides, in alphabetical order
    pub const ALL: [Self; 4] = [Self::A, Self::C, Self::G, Self::T];

    /// The letter, as shown to the players
    #[must_use]
    pub fn letter(self) -> &'static str {
        ["A", "C", "G", "T"][self as usize]
    }

    /// The next nucleotide in the alphabet. After the last one comes the first one
    #[must_use]
    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % 4]
    }

    /// The previous nucleotide in the alphabet. Before the first one comes the last one
    #[must_use]
    pub fn previous(self) -> Self {
        Self::ALL[(self as usize + 3) % 4]
    }
}

/// A DNA triplet, on the coding strand
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Triplet(pub [Nucleotide; 3]);

impl Triplet {
    /// All triplets, in alphabetical order
    pub fn all() -> impl Iterator<Item = Self> {
        Nucleotide::ALL.into_iter().flat_map(|first| {
            Nucleotide::ALL
                .into_iter()
                .flat_map(move |second| Nucleotide::ALL.map(|third| Self([first, second, third])))
        })
    }

    /// The amino acid that corresponds to this triplet, in the standard genetic code.
    /// The three stop codons have none
    #[must_use]
    pub fn amino_acid(self) -> Option<AminoAcid> {
        use Nucleotide::{A, C, G, T};
        match self.0 {
            [G, C, _] => Some(AminoAcid::Alanine),
            [C, G, _] | [A, G, A | G] => Some(AminoAcid::Arginine),
            [A, A, C | T] => Some(AminoAcid::Asparagine),
            [G, A, C | T] => Some(AminoAcid::AsparticAcid),
            [T, G, C | T] => Some(AminoAcid::Cysteine),
            [G, A, A | G] => Some(AminoAcid::GlutamicAcid),
            [C, A, A | G] => Some(AminoAcid::Glutamine),
            [G, G, _] => Some(AminoAcid::Glycine),
            [C, A, C | T] => Some(AminoAcid::Histidine),
            [A, T, A | C | T] => Some(AminoAcid::Isoleucine),
            [C, T, _] | [T, T, A | G] => Some(AminoAcid::Leucine),
            [A, A, A | G] => Some(AminoAcid::Lysine),
            [A, T, G] => Some(AminoAcid::Methionine),
            [T, T, C | T] => Some(AminoAcid::Phenylalanine),
            [C, C, _] => Some(AminoAcid::Proline),
            [T, C, _] | [A, G, C | T] => Some(AminoAcid::Serine),
            [A, C, _] => Some(AminoAcid::Threonine),
            [T, G, G] => Some(AminoAcid::Tryptophan),
            [T, A, C | T] => Some(AminoAcid::Tyrosine),
            [G, T, _] => Some(AminoAcid::Valine),
            [T, A, A | G] | [T, G, A] => None,
        }
    }

    /// The triplets that correspond to an amino acid, in alphabetical order
    pub fn all_of(amino_acid: AminoAcid) -> impl Iterator<Item = Self> {
        Self::all().filter(move |triplet| triplet.amino_acid() == Some(amino_acid))
    }

    /// Change one of the three nucleotides, where stop codons are skipped
    #[must_use]
    pub fn change(mut self, position: usize, change: fn(Nucleotide) -> Nucleotide) -> Self {
        loop {
            self.0[position] = change(self.0[position]);
            if self.amino_acid().is_some() {
                return self;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Nucleotide::{A, C, G, T};

    #[test]
    fn the_genetic_code_is_the_standard_one() {
        // Translation table 1 of the NCBI, in which the nucleotides have the order TCAG
        let letters = "FFLLSSSSYY**CC*WLLLLPPPPHHQQRRRRIIIMTTTTNNKKSSRRVVVVAAAADDEEGGGG";
        let order = [T, C, A, G];
        for (index, letter) in letters.chars().enumerate() {
            let triplet = Triplet([order[index / 16], order[index / 4 % 4], order[index % 4]]);
            // The letters of the amino acids, in the order of their names
            let expected = "ARNDCEQGHILKMFPSTWYV"
                .find(letter)
                .map(|index| AminoAcid::ALL[index]);
            assert_eq!(triplet.amino_acid(), expected, "{triplet:?}");
        }
    }

    #[test]
    fn each_amino_acid_has_a_triplet() {
        for amino_acid in AminoAcid::ALL {
            assert!(Triplet::all_of(amino_acid).next().is_some());
        }
    }

    #[test]
    fn the_website_shows_the_triplets_of_each_amino_acid() {
        let page = std::fs::read_to_string("docs/amino_acids.md").unwrap();
        for amino_acid in AminoAcid::ALL {
            let triplets: Vec<_> = Triplet::all_of(amino_acid)
                .map(|triplet| format!("`{}`", triplet.0.map(Nucleotide::letter).concat()))
                .collect();
            let row = page
                .lines()
                .find(|line| line.starts_with(&format!("| {} |", amino_acid.name())))
                .unwrap();
            assert!(row.contains(&format!("| {} |", triplets.join(", "))));
        }
    }

    #[test]
    fn next_and_previous_nucleotide_are_symmetrical() {
        for nucleotide in Nucleotide::ALL {
            assert_eq!(nucleotide.next().previous(), nucleotide);
        }
        assert_eq!(T.next(), A);
    }

    #[test]
    fn stop_codons_are_skipped() {
        // TGA is a stop codon
        assert_eq!(
            Triplet([T, G, T]).change(2, Nucleotide::next),
            Triplet([T, G, C])
        );
        assert_eq!(
            Triplet([T, G, C]).change(2, Nucleotide::previous),
            Triplet([T, G, T])
        );
    }

    #[test]
    fn all_triplets_can_be_reached() {
        let mut reached = vec![Triplet([A, A, A])];
        let mut index = 0;
        while index < reached.len() {
            for position in 0..3 {
                let triplet = reached[index].change(position, Nucleotide::next);
                if !reached.contains(&triplet) {
                    reached.push(triplet);
                }
            }
            index += 1;
        }
        assert_eq!(reached.len(), 61);
    }
}
