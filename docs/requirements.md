<!-- markdownlint-disable MD013 --><!-- Tables cannot be split up over lines, hence will break 80 characters per line -->

# Requirements

These are the requirements of Amino Acid Fighter.
The status of a requirement is 'Done' or 'To do'.
Its proof links to the code, test, screenshot or GitHub issue that shows this,
or is '-' if there is none yet.

These requirements are not enforced yet, see R1.2.

## 1. Requirements

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R1.1 | All requirements are kept in `docs/requirements.md`, in a table for each section | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/docs/requirements.md) |
| R1.2 | These requirements are not enforced yet: there is no test nor CI script that checks that the requirements are true, nor that each requirement has a test | Done | - |
| R1.3 | The requirements are extracted from the website and the code of [the last C++ version](https://github.com/richelbilderbeek/AminoAcidFighter/tree/9cfa9920b6934541f095b96333e21a7bc2c30810). The proof of most requirements is still the C++ code | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/tree/9cfa9920b6934541f095b96333e21a7bc2c30810) |
| R1.4 | Each requirement has a number, `Ra.b`, where `a` is its section and `b` its place in the section | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/docs/requirements.md) |
| R1.5 | The requirements of the different screens of the game show a screenshot of that screen after its heading and before the requirements | Done | [1](#8-choose-the-number-of-players-screen), [2](#9-choose-the-amino-acids-screen), [3](#10-battle-screen), [4](#11-winner-screen) |

## 2. Game

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R2.1 | Amino Acid Fighter is a game in which amino acids do battle | Done | [1](screenshots/cease_fire_1_0.png) |
| R2.2 | The game is for two, three or four players at the same device | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/menu_test.cpp#L46), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/menu_test.cpp#L59) |
| R2.3 | The goal of a player is to be the last one alive | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/game_sfml.cpp#L184) |
| R2.4 | The game has four screens, in this order: [choose the number of players](#8-choose-the-number-of-players-screen), [choose the amino acids](#9-choose-the-amino-acids-screen), [battle](#10-battle-screen) and [winner](#11-winner-screen) | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/program_state.h#L6) |
| R2.5 | The game goes at 60 frames per second | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/program_sfml.cpp#L31) |

## 3. Amino Acids

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R3.1 | Each player is one of the 20 amino acids or one of the hidden fighters, see R3.7 | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs) |
| R3.2 | Each amino acid has its own image, which is its structural formula | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/sprites_sfml_test.cpp#L5) |
| R3.3 | Each amino acid has one power, see [the powers](#7-powers) | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/player.cpp#L54) |
| R3.4 | Multiple players can be the same amino acid | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/program.cpp#L11) |
| R3.5 | Amino acids are drawn as the 2D representation of the molecule | Done | [1](amino_acids.md), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/scripts/color_sprites.py) |
| R3.6 | The atoms have the following colors: hydrogen is blue, oxygen is red, carbon is black, nitrogen is magenta and sulphur is yellow | Done | [1](amino_acids.md), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/scripts/color_sprites.py) |
| R3.7 | The three DNA triplets that do not code for an amino acid give access to hidden fighters, which are also amino acids | Done | [1](amino_acids.md#hidden-fighters), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/dna.rs) |
| R3.8 | One hidden fighter is GABA. Its DNA triplet is `TAA` | Done | [1](amino_acids.md#hidden-fighters), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/dna.rs) |
| R3.9 | One hidden fighter is pyrrolysine. Its DNA triplet is `TAG`, which codes for it in some microbes | Done | [1](amino_acids.md#hidden-fighters), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/dna.rs) |
| R3.10 | One hidden fighter is selenocysteine. Its DNA triplet is `TGA`, which can code for it in many species, including humans | Done | [1](amino_acids.md#hidden-fighters), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/dna.rs) |
| R3.11 | Do show the hidden fighters for now: these are on the website and at the end of the list of names in the game | Done | [1](amino_acids.md#hidden-fighters), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs) |
| R3.12 | Selenium atoms, which only selenocysteine has, are orange | Done | [1](amino_acids.md#hidden-fighters), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/scripts/color_sprites.py) |

## 4. World

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R4.1 | The world is a square of 600 x 600 pixels | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/program_sfml.cpp#L18) |
| R4.2 | The world has no borders: who leaves at one side, comes back at the opposite side | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/game_test.cpp#L168) |
| R4.3 | A player at the edge of the world is shown at both sides, and so is its laser | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/player_sfml.cpp#L46) |

## 5. Players

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R5.1 | Player 1 starts at the top-left, player 2 at the top-right, player 3 at the bottom-left and player 4 at the bottom-right | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/game_test.cpp#L4) |
| R5.2 | A player starts standing still | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/player_test.cpp#L6) |
| R5.3 | A player starts with 100 hit points | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/player.cpp#L15) |
| R5.4 | A player can accelerate and decelerate in the direction it points to. Decelerating undoes accelerating | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/game_test.cpp#L94), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/game_test.cpp#L124) |
| R5.5 | A player that accelerates keeps moving: there is no friction | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/player.cpp#L82) |
| R5.6 | Accelerating cannot increase the horizontal nor vertical speed when it is 6 pixels per frame or more | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/player.cpp#L30) |
| R5.7 | A player can turn left and right. This changes how fast it spins, so a player keeps spinning until it turns the other way | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/game_test.cpp#L201), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/game_test.cpp#L211) |
| R5.8 | A player without hit points is dead: it is not shown and cannot do anything | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/player_sfml.cpp#L44), [2](https://github.com/richelbilderbeek/AminoAcidFighter/issues/17) |
| R5.9 | Each player has a weak spot, which is a circular area around the alpha-hydrogen atom. The area has a radius of 1 Ångström and is clearly indicated visually | Done | [1](screenshots/battle_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/player.rs) |
| R5.10 | Glycine and GABA have two alpha-hydrogen atoms, of which only one is a weak spot | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs) |
| R5.11 | The weak spot has no fill; it is only an outline | Done | [1](screenshots/battle_1_0.png) |
| R5.12 | The main NH2 group acts as the propulsion of the amino acids | Done | [1](screenshots/battle_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/player.rs) |
| R5.13 | The propulsion is shown as an orange flame at the main NH2 group when a player accelerates | Done | [1](screenshots/battle_1_0.png) |
| R5.14 | Each player has its own color | Done | [1](screenshots/battle_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/tests/play_the_game.rs) |
| R5.15 | This color is seen as the color of its weak spot, the color of its crosshair and the color of its laser | Done | [1](screenshots/battle_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/tests/play_the_game.rs) |

## 6. Laser

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R6.1 | The players damage each other using a laser | Done | [1](screenshots/battle_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs) |
| R6.2 | The laser is aligned with the OH atoms of the main COOH group | Done | [1](screenshots/battle_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/player.rs) |
| R6.3 | The lower molecular mass an amino acid has, the further away the laser | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs) |
| R6.4 | The higher molecular mass an amino acid has, the laser does more damage. Proline is the exception, see R6.6 | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs) |
| R6.5 | The laser is indicated with a crosshair at the end. Only there does the laser do damage | Done | [1](screenshots/battle_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs) |
| R6.6 | Proline, due to its circular nature, has a laser that does 5x more damage and recharges 5x slower | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs) |
| R6.7 | The length of the laser is 22,500 divided by the molecular mass, in pixels | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs) |
| R6.8 | A shot lasts 30 frames, which is half a second. It does a damage of 0.1 times the molecular mass, in hit points, when the weak spot is in the crosshair for the complete shot | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/player.rs) |
| R6.9 | After a shot, the laser recharges for 60 frames, which is 1 second. For proline, this is 300 frames, which is 5 seconds | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs) |
| R6.10 | The laser and its crosshair have the color of the player. The crosshair is always shown, so that a player can aim. It is dark when the laser recharges and absent when the player cannot shoot | Done | [1](screenshots/battle_1_0.png) |
| R6.11 | The laser hits a player only when the crosshair is in the weak spot of that player. A player cannot hit itself | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs) |
| R6.12 | Having a COOH side group means that, as an innate ability, such an amino acid has a laser there too. These are aspartic acid and glutamic acid | Done | [1](screenshots/swing_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs), [3](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs) |
| R6.13 | Both lasers shoot at the same time. Each has the length and damage of the amino acid, and its own crosshair | Done | [1](screenshots/swing_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs) |

## 7. Powers

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R7.1 | A player can use the power of its amino acid | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/game_test.cpp#L245) |
| R7.2 | A power ends after a number of frames, except for a sulphur swing | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs), [2](https://github.com/richelbilderbeek/AminoAcidFighter/issues/30) |
| R7.3 | Alanine has the power 'cease fire': other players cannot shoot | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/power_type_test.cpp#L5) |
| R7.4 | A cease fire lasts 300 frames, which is 5 seconds | Done | [1](screenshots/cease_fire_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/power_type_test.cpp#L24) |
| R7.5 | A cease fire does not apply to the player that uses it | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/issues/28) |
| R7.6 | After a cease fire has ended, the player can use it again after 600 frames, which is 10 seconds. A player can use the other powers again when these have ended | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/pull/32) |
| R7.7 | A cease fire can be seen on the screen: it shows the text 'Cease fire!', in the color of the player that uses it, and the players that cannot shoot have no crosshair | Done | [1](screenshots/cease_fire_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/issues/28) |
| R7.8 | Glycine has the power 'stop players': all players stand still at once, including glycine. It can be used again after 10 seconds | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs) |
| R7.9 | Serine has the power 'mix speeds': the horizontal and vertical speed of each player are swapped | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs), [2](https://github.com/richelbilderbeek/AminoAcidFighter/issues/31) |
| R7.10 | Amino acids that have an NH2 group as a side group, their special power is to move sideways. These are arginine, asparagine, glutamine and lysine | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs) |
| R7.11 | Aspartic acid has the power 'slowdown': all players stop moving | To do | - |
| R7.12 | Having a sulphur atom in the side group, give the power to do a 'sulphur swing'. These are cysteine and methionine | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs) |
| R7.13 | Glutamic acid has the power 'teleport': the player goes to the center of the world | To do | - |
| R7.14 | Moving sideways takes 20 frames, in which the player moves 60 pixels to the right of the direction it points to, without changing its speed. It can be used again after 60 frames, which is 1 second | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/player.rs), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs) |
| R7.15 | Histidine has the power 'turbo boost': all players go faster | To do | - |
| R7.16 | Isoleucine has the power 'health': the player gains hit points | To do | - |
| R7.17 | Amino acids with a benzene ring in their side groups, have a shield effect. These are phenylalanine, tryptophan and tyrosine | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs) |
| R7.18 | The shield is the power of these amino acids: for 300 frames, which is 5 seconds, lasers do no damage to the player. It can be used again after 600 frames, which is 10 seconds | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs) |
| R7.19 | A shield is shown as a hexagon around the player, like a benzene ring | Done | [1](screenshots/battle_1_0.png) |
| R7.20 | Leucine, proline, threonine, valine and the three hidden fighters have a power. It is not chosen yet which | To do | - |
| R7.21 | A sulphur swing is a special power that allows an amino acid to use its sulphur atom as a rotation point, hence being able to pivot around. The powers are to turn it on (and hence, start the swing) and turn it off (ending the swing) | Done | [1](screenshots/swing_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/player.rs), [3](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs) |
| R7.22 | A swing starts as fast as the player moves or turns, whichever is faster, and with at least 3 degrees per frame. Turning and accelerating change how fast it swings | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/player.rs) |
| R7.23 | When a swing is turned off, the player flies away with the speed it had in the swing, with a maximum of 6 pixels per frame. The swing can be turned on again at once | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/player.rs), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/battle.rs) |
| R7.24 | During a swing, there is a white ring around the sulphur atom | Done | [1](screenshots/swing_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/tests/play_the_game.rs) |

## 8. Choose the number of players screen

![The screen to choose the number of players](screenshots/choose_number_of_players_1_0.png)

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R8.1 | This is the first screen | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/program.cpp#L40) |
| R8.2 | It shows the text 'Start Game With' and the number of players, such as '2 Players' | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/choose_n_players_menu_sfml.cpp#L34) |
| R8.3 | The number of players starts at two | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/program.cpp#L11) |
| R8.4 | The up and down arrow keys increase and decrease the number of players, from two to four | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/choose_n_players_menu.h#L12) |
| R8.5 | The text has a different color for each number of players: magenta for two, yellow for three and green for four | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/choose_n_players_menu_sfml.cpp#L92) |
| R8.6 | The space bar goes to [the choose the amino acids screen](#9-choose-the-amino-acids-screen), `Escape` quits. In a web browser, `Escape` goes to the first screen, for all screens | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/choose_n_players_menu_sfml.cpp#L127) |

## 9. Choose the amino acids screen

![The screen to choose the amino acids](screenshots/choose_amino_acids_1_0.png)

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R9.1 | It shows the text 'Choose Your Amino Acid' and, for each player, its number, amino acid, the name of that amino acid, a DNA triplet of that amino acid and its keys | Done | [1](screenshots/choose_amino_acids_1_0.png) |
| R9.2 | Each player has its own text color: magenta, yellow, green and red for player 1, 2, 3 and 4 | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/menu_sfml.cpp#L148) |
| R9.3 | Each player can go to the previous and next amino acid, in alphabetical order, followed by the hidden fighters. The first and last do not wrap around | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/amino_acid.rs) |
| R9.4 | Each player does so with its up and down keys, see [the controls](#16-controls) | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/menus.rs) |
| R9.5 | The space bar goes to [the battle screen](#10-battle-screen), `Escape` quits | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/choose_amino_acids_menu_sfml.cpp#L125) |
| R9.6 | The 'Choose your player' screen has a black background | Done | [1](screenshots/choose_amino_acids_1_0.png) |
| R9.7 | The 'Choose your player' screen allows a player to select an amino acid by the DNA triplet that corresponds to the amino acid | Done | [1](screenshots/choose_amino_acids_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/dna.rs) |
| R9.8 | Each player can select the name or one of the three letters of the DNA triplet, after which it can be changed. Each player does so with its left and right keys, see [the controls](#16-controls) | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/menus.rs) |
| R9.9 | The three stop codons, `TAA`, `TAG` and `TGA`, can be selected too: these give the hidden fighters, see R3.7 | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/dna.rs), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/tests/play_the_game.rs) |
| R9.10 | The controls of the players are shown using symbols/icons of the keys | Done | [1](screenshots/choose_amino_acids_1_0.png) |

## 10. Battle screen

![The battle screen](screenshots/battle_1_0.png)

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R10.1 | It shows the players and their lasers | Done | [1](screenshots/cease_fire_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/issues/20) |
| R10.2 | Each player has a red life bar in its corner, of which the length shows its hit points | Done | [1](screenshots/cease_fire_1_0.png), [2](https://github.com/richelbilderbeek/AminoAcidFighter/issues/4) |
| R10.3 | The weak spot of each player that is alive is shown as a circle in the color of that player | Done | [1](screenshots/cease_fire_1_0.png) |
| R10.4 | Each player can accelerate, decelerate, turn left and turn right with its directional keys, see [the controls](#16-controls) | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/controls.rs) |
| R10.5 | Each player can shoot with its key to shoot and use its power with its first action key, see [the controls](#16-controls) | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/controls.rs) |
| R10.6 | Player 3 and 4 can also use a gamepad: `Y` to accelerate, `A` to decelerate, `X` to turn left, `B` to turn right, the left shoulder button to shoot and the right shoulder button to use their power | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/controls.rs) |
| R10.7 | Multiple keys can be pressed at the same time | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/issues/7) |
| R10.8 | Holding a key repeats its action, except for using a power. Holding the key to shoot, shoots again as soon as the laser is recharged | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/pull/32) |
| R10.9 | The battle ends when at most one player is alive, after which [the winner screen](#11-winner-screen) is shown | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/game_sfml.cpp#L301) |
| R10.10 | The Battle Screen has a completely black background | Done | [1](screenshots/battle_1_0.png) |

## 11. Winner screen

![The winner screen](screenshots/winner_1_0.png)

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R11.1 | It shows which player won, such as 'Player 1 wins!' | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/winner_screen_sfml.cpp#L50) |
| R11.2 | It shows 'Everybody Lost!' when the last players died at the same time | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/winner_screen_sfml.cpp#L45), [2](https://github.com/richelbilderbeek/AminoAcidFighter/issues/19) |
| R11.3 | The space bar starts a new game, at [the choose the number of players screen](#8-choose-the-number-of-players-screen), `Escape` quits | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/winner_screen_sfml.cpp#L84) |

## 12. Music

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R12.1 | The two screens before the battle play the Amino Acid Fighter tune, repeatedly | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/menu_sfml.cpp#L170), [2](https://github.com/richelbilderbeek/AminoAcidFighter/issues/8) |
| R12.2 | The command-line argument `--no_music` turns the music off, after which the sound card is not used | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/issues/22), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/program.cpp#L49) |

## 13. Technical

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R13.1 | The code is at <https://github.com/richelbilderbeek/AminoAcidFighter> | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter) |
| R13.2 | The game logic is separate from the user interface | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/game.h#L5) |
| R13.3 | The command-line argument `--help` shows how to use the game | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/9cfa9920b6934541f095b96333e21a7bc2c30810/program.cpp#L71) |
| R13.4 | The game is written in Rust, using the Bevy game engine, instead of C++ and SFML | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/pull/32) |
| R13.5 | The game can be played in a web browser | Done | [1](play.md) |
| R13.6 | The game is free software, with the GPL 3.0 license | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/LICENSE) |
| R13.7 | The game has 100% code coverage. This excludes `src/main.rs`, which only starts the game | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/.github/workflows/check_build.yaml) |

## 14. Continuous integration

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R14.1 | A CI script checks that the game builds and that its tests pass | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/.github/workflows/check_build.yaml) |
| R14.2 | A CI script checks that the browser version works, by playing it in a browser | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/.github/workflows/check_build.yaml) |
| R14.3 | A CI script checks the style of the code | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/.github/workflows/check_build.yaml) |
| R14.4 | A CI script checks the style of all Markdown files | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/.github/workflows/check_markdown.yaml) |
| R14.5 | A CI script checks the spelling of all Markdown files | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/.github/workflows/check_spelling.yaml) |
| R14.6 | A CI script checks for broken links | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/.github/workflows/check_links.yaml) |
| R14.7 | A CI script checks the code coverage. It fails when this is below 100% | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/.github/workflows/check_build.yaml) |
| R14.8 | The game's code coverage is displayed as a badge in the root `README.md` file | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/README.md#L9) |
| R14.9 | When a version tag, such as `v1.0`, is pushed, a CI script creates a release with the game for Linux, Windows, macOS and web browsers | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/.github/workflows/release.yaml) |
| R14.10 | That CI script also uploads the browser version to itch.io | To do | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/.github/workflows/release.yaml) |

## 15. Website

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R15.1 | There is a Zensical website about the game, that is updated by a CI script | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/.github/workflows/create_zensical_website.yaml) |
| R15.2 | The 'Play' page has the game, playable in the browser, and tells which keys to use | Done | [1](play.md) |
| R15.3 | The 'Screenshots' page has screenshots of the game | Done | [1](screenshots.md) |
| R15.4 | The 'History' page has the history of the game | Done | [1](history.md) |
| R15.5 | The visitors of each page are counted with GoatCounter | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/docs/javascripts/goatcounter.js) |
| R15.6 | The website has a page called 'Amino Acids'. This page shows the sprites of all amino acids, as well as their powers | Done | [1](amino_acids.md) |
| R15.7 | The website has a theme that matches the game and uses in-game sprites | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/docs/stylesheets/theme.css) |
| R15.8 | The website has a 'Misc' section that contains the less important pages | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/zensical.toml) |
| R15.9 | At the website, the amino acids page displays the molecular mass, length of the laser (in pixels) and the damage of the laser per amino acid | Done | [1](amino_acids.md) |

## 16. Controls

| ID | Requirement | Status | Proof |
| ---- | ------------- | -------- | ------- |
| R16.1 | The controls allow to have 4 players play the game on the same keyboard | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/tests/play_the_game.rs) |
| R16.2 | Each player has 9 keys, of which 4 directional keys (e.g. ASDW), 4 action keys (e.g. QEZC) and 1 key to shoot (e.g. X). These keys are arranged in a 3x3 grid on a keyboard | Done | [1](play.md#controls), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/controls.rs) |
| R16.3 | The controls cannot yet be changed | Done | [1](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/controls.rs) |
| R16.4 | The controls are documented on the website | Done | [1](play.md#controls) |
| R16.5 | Player 1 uses the keys QWEASDZXC, player 2 uses RTYFGHVBN, player 3 uses UIOJKLM, comma and dot, and player 4 uses 1 to 9 on the numpad | Done | [1](play.md#controls), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/controls.rs) |
| R16.6 | The first action key, at the top-left, uses the power of the player. The other three action keys do nothing yet | Done | [1](play.md#controls), [2](https://github.com/richelbilderbeek/AminoAcidFighter/blob/main/src/controls.rs) |
| R16.7 | Upon a new release, the devlog post is posted to LinkedIn | To do | [1](https://github.com/richelbilderbeek/AminoAcidFighter/issues/33) |

<!-- markdownlint-enable MD013 -->
