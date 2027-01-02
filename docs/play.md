# Play

Click on the game first, so that it notices the keys you press.

<!-- markdownlint-disable MD033 --><!-- An iframe can only be added with HTML -->

<iframe src="../web/index.html" title="Amino Acid Fighter" style="width: 100%; max-width: 600px; aspect-ratio: 1; border: 0;" allow="autoplay; fullscreen; gamepad"></iframe>

<!-- markdownlint-enable MD033 -->

You can also [play it on the full page](web/index.html).

Amino Acid Fighter is for two to four players at the same computer.
They can all play on the same keyboard.

## Controls

Each player has 9 keys, that form a square on the keyboard.
These have the same function for each player:

| Left | Middle | Right |
| ---- | ------ | ----- |
| ☼ Use power | ↑ Accelerate | Action key, does nothing yet |
| ← Turn left | ↓ Decelerate | → Turn right |
| Action key, does nothing yet | ┼ Shoot the laser | Action key, does nothing yet |

The controls cannot be changed yet.

### Player 1

| Left | Middle | Right |
| ---- | ------ | ----- |
| `Q` | `W` | `E` |
| `A` | `S` | `D` |
| `Z` | `X` | `C` |

### Player 2

| Left | Middle | Right |
| ---- | ------ | ----- |
| `R` | `T` | `Y` |
| `F` | `G` | `H` |
| `V` | `B` | `N` |

### Player 3

| Left | Middle | Right |
| ---- | ------ | ----- |
| `U` | `I` | `O` |
| `J` | `K` | `L` |
| `M` | `,` | `.` |

### Player 4, on the numpad

| Left | Middle | Right |
| ---- | ------ | ----- |
| `7` | `8` | `9` |
| `4` | `5` | `6` |
| `1` | `2` | `3` |

### Gamepad

Does your keyboard have no numpad?
Player 3 and 4 can also use a gamepad:

| What | Button |
| ---- | ------ |
| Accelerate | `Y` |
| Decelerate | `A` |
| Turn left | `X` |
| Turn right | `B` |
| Shoot | Left shoulder button |
| Use power | Right shoulder button |

## Menus

| What | Key |
| ---- | --- |
| Choose the number of players | Up and down arrow keys |
| Continue | Space |
| Choose an amino acid | ↑ and ↓ of each player |
| Select the name or a letter of the DNA triplet | ← and → of each player |
| New game, after a battle | Space |
| Quit, or back to the first screen in a web browser | `Escape` |

When a letter of the DNA triplet is selected,
the keys to choose an amino acid change that letter.
[The 'Amino Acids' page](amino_acids.md) has the DNA triplets of each amino acid
and of the hidden fighters. These fighters are also at the end of the list of names.

## Battle

The last player alive wins.

Your main NH2 group is your propulsion: you accelerate away from it.

You damage the other players with your laser.
It only does damage in the crosshair at its end,
and only in the weak spot of a player:
the circle around one of its atoms, the alpha-hydrogen.
Your weak spot, crosshair and laser have your own color.

A shot lasts half a second, after which the laser recharges for 1 second.
Meanwhile, your crosshair is dark.
Hold the key to shoot again as soon as possible.

Aspartic acid and glutamic acid have two lasers, that shoot at the same time.

Each amino acid has a laser of a different length and damage,
see [the 'Amino Acids' page](amino_acids.md).

## Powers

| Amino acid | Power |
| ---------- | ----- |
| Alanine | Cease fire: for 5 seconds, only you can shoot |
| Arginine, asparagine, glutamine and lysine | Move sideways: you quickly move 60 pixels to your right |
| Cysteine and methionine | Sulphur swing: you pivot around your sulphur atom, until you use your power again |
| Serine | Mix speeds: the horizontal and vertical speed of each player are swapped |
| Glycine | Stop players: all players stand still at once, including you |
| Phenylalanine, tryptophan and tyrosine | Shield: for 5 seconds, lasers do no damage to you |

You can use a cease fire, stop players and shield again after 10 seconds,
and move sideways again after 1 second.
The other amino acids have no working power yet.

A sulphur swing starts as fast as you move or turn.
During the swing, you can turn and accelerate to swing faster or slower.
When you turn it off, you fly away.
