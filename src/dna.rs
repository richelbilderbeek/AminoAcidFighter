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
    /// The three stop codons, which have none, give a hidden fighter.
    /// In some species, TAG and TGA do code for these amino acids
    #[must_use]
    pub fn amino_acid(self) -> AminoAcid {
        use Nucleotide::{A, C, G, T};
        match self.0 {
            [G, C, _] => AminoAcid::Alanine,
            [C, G, _] | [A, G, A | G] => AminoAcid::Arginine,
            [A, A, C | T] => AminoAcid::Asparagine,
            [G, A, C | T] => AminoAcid::AsparticAcid,
            [T, G, C | T] => AminoAcid::Cysteine,
            [G, A, A | G] => AminoAcid::GlutamicAcid,
            [C, A, A | G] => AminoAcid::Glutamine,
            [G, G, _] => AminoAcid::Glycine,
            [C, A, C | T] => AminoAcid::Histidine,
            [A, T, A | C | T] => AminoAcid::Isoleucine,
            [C, T, _] | [T, T, A | G] => AminoAcid::Leucine,
            [A, A, A | G] => AminoAcid::Lysine,
            [A, T, G] => AminoAcid::Methionine,
            [T, T, C | T] => AminoAcid::Phenylalanine,
            [C, C, _] => AminoAcid::Proline,
            [T, C, _] | [A, G, C | T] => AminoAcid::Serine,
            [A, C, _] => AminoAcid::Threonine,
            [T, G, G] => AminoAcid::Tryptophan,
            [T, A, C | T] => AminoAcid::Tyrosine,
            [G, T, _] => AminoAcid::Valine,
            [T, A, A] => AminoAcid::Gaba,
            [T, A, G] => AminoAcid::Pyrrolysine,
            [T, G, A] => AminoAcid::Selenocysteine,
        }
    }

    /// The triplets that correspond to an amino acid, in alphabetical order
    pub fn all_of(amino_acid: AminoAcid) -> impl Iterator<Item = Self> {
        Self::all().filter(move |triplet| triplet.amino_acid() == amino_acid)
    }

    /// Change one of the three nucleotides
    #[must_use]
    pub fn change(mut self, position: usize, change: fn(Nucleotide) -> Nucleotide) -> Self {
        self.0[position] = change(self.0[position]);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Nucleotide::{A, C, G, T};

    #[test]
    fn the_genetic_code_is_the_standard_one() {
        // Translation table 1 of the NCBI, in which the nucleotides have the order TCAG.
        // Instead of stars, the stop codons have the letters of the hidden fighters:
        // O for pyrrolysine and U for selenocysteine, and B for GABA, which has no letter
        let letters = "FFLLSSSSYYBOCCUWLLLLPPPPHHQQRRRRIIIMTTTTNNKKSSRRVVVVAAAADDEEGGGG";
        let order = [T, C, A, G];
        for (index, letter) in letters.chars().enumerate() {
            let triplet = Triplet([order[index / 16], order[index / 4 % 4], order[index % 4]]);
            // The letters of the amino acids, in the order of their names
            let expected = "ARNDCEQGHILKMFPSTWYVBOU".find(letter).unwrap();
            let amino_acid = triplet.amino_acid();
            assert_eq!(amino_acid, AminoAcid::ALL[expected], "{triplet:?}");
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
    fn each_stop_codon_gives_a_hidden_fighter() {
        let get_name = |triplet: Triplet| triplet.amino_acid().name();
        assert_eq!(get_name(Triplet([T, A, A])), "GABA");
        assert_eq!(get_name(Triplet([T, A, G])), "Pyrrolysine");
        assert_eq!(get_name(Triplet([T, G, A])), "Selenocysteine");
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
        assert_eq!(reached.len(), 64);
    }
}
