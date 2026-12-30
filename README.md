# AminoAcidFighter

<!-- markdownlint-disable MD013 --><!-- Badges cannot be split up over lines, hence will break 80 characters per line -->

[![Check build](https://github.com/richelbilderbeek/AminoAcidFighter/actions/workflows/check_build.yaml/badge.svg?branch=main)](https://github.com/richelbilderbeek/AminoAcidFighter/actions/workflows/check_build.yaml)
[![check_links](https://github.com/richelbilderbeek/AminoAcidFighter/actions/workflows/check_links.yaml/badge.svg?branch=main)](https://github.com/richelbilderbeek/AminoAcidFighter/actions/workflows/check_links.yaml)
[![Check Markdown](https://github.com/richelbilderbeek/AminoAcidFighter/actions/workflows/check_markdown.yaml/badge.svg?branch=main)](https://github.com/richelbilderbeek/AminoAcidFighter/actions/workflows/check_markdown.yaml)
[![Check spelling](https://github.com/richelbilderbeek/AminoAcidFighter/actions/workflows/check_spelling.yaml/badge.svg?branch=main)](https://github.com/richelbilderbeek/AminoAcidFighter/actions/workflows/check_spelling.yaml)
[![codecov](https://codecov.io/gh/richelbilderbeek/AminoAcidFighter/branch/main/graph/badge.svg)](https://codecov.io/gh/richelbilderbeek/AminoAcidFighter)
[![Create Zensical website](https://github.com/richelbilderbeek/AminoAcidFighter/actions/workflows/create_zensical_website.yaml/badge.svg?branch=main)](https://github.com/richelbilderbeek/AminoAcidFighter/actions/workflows/create_zensical_website.yaml)

<!-- markdownlint-enable MD013 -->

Game in which amino acids do battle, for two to four players at the same computer.
Written in [Rust](https://www.rust-lang.org/), using the [Bevy](https://bevy.org/) game engine.

![A battle with a cease fire](docs/screenshots/cease_fire_1_0.png)

- [Play it in your browser](https://richelbilderbeek.github.io/AminoAcidFighter/)
- [The controls and powers](docs/play.md)
- [The requirements](docs/requirements.md)

## Run the desktop version

On Linux, first install the libraries that Bevy needs:

```bash
sudo apt install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
```

Then, from the root of this repository:

```bash
cargo run --release
```

To run without music, do `cargo run --release -- --no_music`.

## Files

- `src`: the code
- `tests`: tests that play the game from screen to screen
- `assets`: the images, font and music
- `docs`: the website
- `scripts/build_web.sh`: builds the browser version
- `scripts/play_in_browser.py`: checks the browser version, by playing it
- `scripts/color_sprites.py`: colors the atoms of the amino acids
- `Pictures/AminoAcids/AminoAcidFiles`: the original drawings of the amino acids

## The older C++ version

This game was written in C++ and SFML until December 2026.
That code is still
[in the history of this repository](https://github.com/richelbilderbeek/AminoAcidFighter/tree/9cfa9920b6934541f095b96333e21a7bc2c30810).

![Amino Acid Fighter v0.5](Pictures/AminoAcidFighter_0_5.png)

## License

The game has the [GPL 3.0](LICENSE) license.
The font [Liberation Sans](https://github.com/liberationfonts/liberation-fonts)
has the [SIL Open Font License](assets/fonts/LICENSE).
