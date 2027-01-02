<!-- markdownlint-disable MD013 --><!-- Tables cannot be split up over lines, hence will break 80 characters per line -->

# Amino Acids

These are the 20 amino acids you can play with, and their powers.
There are also [3 hidden fighters](#hidden-fighters).
How to use a power is at [the 'Play' page](play.md#controls).

The colors of the atoms are:
blue for hydrogen, red for oxygen, black for carbon,
magenta for nitrogen, yellow for sulphur and orange for selenium.

You can choose an amino acid by its name or by one of its DNA triplets,
see [the 'Play' page](play.md#menus).

The lighter an amino acid, the longer its laser.
The heavier an amino acid, the more damage its laser does.
The damage is for a weak spot that is in the crosshair for the complete shot.
Proline is special, due to its circular nature:
its laser does 5 times more damage and recharges 5 times slower.

Amino acids with a benzene ring in their side group have a shield:
phenylalanine, tryptophan and tyrosine.

Amino acids with an NH2 group in their side group can move sideways:
arginine, asparagine, glutamine and lysine.

Amino acids with a sulphur atom in their side group can do a sulphur swing:
cysteine and methionine.

Amino acids with a COOH group in their side group have a second laser there:
aspartic acid and glutamic acid.
The length and damage are those of each of their two lasers.

| Amino acid | Sprite | DNA triplets | Molecular mass (g/mol) | Laser length (pixels) | Laser damage (hit points per shot) | Power | What it does | Works already? |
| ---------- | ------ | ------------ | --- | --- | --- | ----- | ------------ | -------------- |
| Alanine | ![Alanine](sprites/alanine.png) | `GCA`, `GCC`, `GCG`, `GCT` | 89.09 | 253 | 8.9 | Cease fire | For 5 seconds, only this player can shoot | Yes |
| Arginine | ![Arginine](sprites/arginine.png) | `AGA`, `AGG`, `CGA`, `CGC`, `CGG`, `CGT` | 174.20 | 129 | 17.4 | Move sideways | This player moves sideways by 60 pixels | Yes |
| Asparagine | ![Asparagine](sprites/asparagine.png) | `AAC`, `AAT` | 132.12 | 170 | 13.2 | Move sideways | This player moves sideways by 60 pixels | Yes |
| Aspartic acid | ![Aspartic acid](sprites/aspartic_acid.png) | `GAC`, `GAT` | 133.10 | 169 | 13.3 | Slowdown | All players stop moving | Not yet |
| Cysteine | ![Cysteine](sprites/cysteine.png) | `TGC`, `TGT` | 121.16 | 186 | 12.1 | Sulphur swing | This player pivots around its sulphur atom, until it turns this off | Yes |
| Glutamic acid | ![Glutamic acid](sprites/glutamic_acid.png) | `GAA`, `GAG` | 147.13 | 153 | 14.7 | Teleport | The player goes to the center of the world | Not yet |
| Glutamine | ![Glutamine](sprites/glutamine.png) | `CAA`, `CAG` | 146.15 | 154 | 14.6 | Move sideways | This player moves sideways by 60 pixels | Yes |
| Glycine | ![Glycine](sprites/glycine.png) | `GGA`, `GGC`, `GGG`, `GGT` | 75.07 | 300 | 7.5 | Stop players | All players stand still at once | Yes |
| Histidine | ![Histidine](sprites/histidine.png) | `CAC`, `CAT` | 155.16 | 145 | 15.5 | Turbo boost | All players go faster | Not yet |
| Isoleucine | ![Isoleucine](sprites/isoleucine.png) | `ATA`, `ATC`, `ATT` | 131.17 | 172 | 13.1 | Health | The player gains hit points | Not yet |
| Leucine | ![Leucine](sprites/leucine.png) | `CTA`, `CTC`, `CTG`, `CTT`, `TTA`, `TTG` | 131.17 | 172 | 13.1 | None yet | - | - |
| Lysine | ![Lysine](sprites/lysine.png) | `AAA`, `AAG` | 146.19 | 154 | 14.6 | Move sideways | This player moves sideways by 60 pixels | Yes |
| Methionine | ![Methionine](sprites/methionine.png) | `ATG` | 149.21 | 151 | 14.9 | Sulphur swing | This player pivots around its sulphur atom, until it turns this off | Yes |
| Phenylalanine | ![Phenylalanine](sprites/phenylalanine.png) | `TTC`, `TTT` | 165.19 | 136 | 16.5 | Shield | For 5 seconds, lasers do no damage to this player | Yes |
| Proline | ![Proline](sprites/proline.png) | `CCA`, `CCC`, `CCG`, `CCT` | 115.13 | 195 | 57.6 | None yet | - | - |
| Serine | ![Serine](sprites/serine.png) | `AGC`, `AGT`, `TCA`, `TCC`, `TCG`, `TCT` | 105.09 | 214 | 10.5 | Mix speeds | The horizontal and vertical speed of each player are swapped | Yes |
| Threonine | ![Threonine](sprites/threonine.png) | `ACA`, `ACC`, `ACG`, `ACT` | 119.12 | 189 | 11.9 | None yet | - | - |
| Tryptophan | ![Tryptophan](sprites/tryptophan.png) | `TGG` | 204.23 | 110 | 20.4 | Shield | For 5 seconds, lasers do no damage to this player | Yes |
| Tyrosine | ![Tyrosine](sprites/tyrosine.png) | `TAC`, `TAT` | 181.19 | 124 | 18.1 | Shield | For 5 seconds, lasers do no damage to this player | Yes |
| Valine | ![Valine](sprites/valine.png) | `GTA`, `GTC`, `GTG`, `GTT` | 117.15 | 192 | 11.7 | None yet | - | - |

## Hidden fighters

Three DNA triplets do not code for one of the 20 amino acids: the stop codons.
Each gives a hidden fighter, which is also an amino acid.

| Amino acid | Sprite | DNA triplet | Molecular mass (g/mol) | Laser length (pixels) | Laser damage (hit points per shot) | Power | What it does | Works already? |
| ---------- | ------ | ------------ | --- | --- | --- | ----- | ------------ | -------------- |
| GABA | ![GABA](sprites/gaba.png) | `TAA` | 103.12 | 218 | 10.3 | None yet | - | - |
| Pyrrolysine | ![Pyrrolysine](sprites/pyrrolysine.png) | `TAG` | 255.32 | 88 | 25.5 | None yet | - | - |
| Selenocysteine | ![Selenocysteine](sprites/selenocysteine.png) | `TGA` | 168.07 | 134 | 16.8 | None yet | - | - |

GABA is an amino acid that is not used to build proteins:
it calms down the nerve cells in your brain.
Its NH2 group, and hence its propulsion, is at the other end of the molecule.

Selenocysteine is amino acid number 21 and pyrrolysine is number 22.
Some microbes really use `TAG` for pyrrolysine.
Many species, including humans, sometimes use `TGA` for selenocysteine.

<!-- markdownlint-enable MD013 -->
