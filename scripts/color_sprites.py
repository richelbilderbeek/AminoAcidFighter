"""Color the atoms and bonds in the sprites of the amino acids.

Usage, from the root of the repository:

    pip install numpy pillow scipy
    python3 scripts/color_sprites.py

This uses the original images, as stored in the history of the repository.
It checks that each sprite has the atoms of the real molecule
"""

import io
import pathlib
import subprocess

import numpy as np
from PIL import Image
from scipy import ndimage

# The commit that has the original images
ORIGINALS = "9cfa9920b6934541f095b96333e21a7bc2c30810:Pictures/AminoAcids"
FOLDERS = [pathlib.Path("assets/amino_acids"), pathlib.Path("docs/sprites")]

# The colors of the atoms, see the section 'Amino Acids' of the requirements
ATOM_COLORS = {
    "H": (40, 80, 255),
    "O": (255, 0, 0),
    "C": (0, 0, 0),
    "N": (255, 0, 255),
    "S": (255, 255, 0),
}

# The colors of the edges of the atoms in the original images.
# Carbon is absent, as it has different shades of gray
ORIGINAL_COLORS = {
    "H": (216, 255, 196),
    "O": (255, 197, 160),
    "N": (255, 157, 235),
    "S": (196, 196, 255),
}

# Carbon is black, as is the background of the battle:
# hence, the bonds and the outlines of the atoms are light
BOND_COLOR = (190, 190, 190)
OUTLINE_COLOR = (225, 225, 225)
OUTLINE_WIDTH = 0.16  # As a fraction of the radius of an atom

# The number of C, H, N, O and S atoms
FORMULAS = {
    "alanine": (3, 7, 1, 2, 0),
    "arginine": (6, 14, 4, 2, 0),
    "asparagine": (4, 8, 2, 3, 0),
    "aspartic_acid": (4, 7, 1, 4, 0),
    "cysteine": (3, 7, 1, 2, 1),
    "glutamic_acid": (5, 9, 1, 4, 0),
    "glutamine": (5, 10, 2, 3, 0),
    "glycine": (2, 5, 1, 2, 0),
    "histidine": (6, 9, 3, 2, 0),
    "isoleucine": (6, 13, 1, 2, 0),
    "leucine": (6, 13, 1, 2, 0),
    "lysine": (6, 14, 2, 2, 0),
    "methionine": (5, 11, 1, 2, 1),
    "phenylalanine": (9, 11, 1, 2, 0),
    "proline": (5, 9, 1, 2, 0),
    "serine": (3, 7, 1, 3, 0),
    "threonine": (4, 9, 1, 3, 0),
    "tryptophan": (11, 12, 2, 2, 0),
    "tyrosine": (9, 11, 1, 3, 0),
    "valine": (5, 11, 1, 2, 0),
}


def read_original(name):
    """Read the original image, as numbers from 0 to 255"""
    path = f"{ORIGINALS}/{name.capitalize()}.png"
    data = subprocess.run(["git", "show", path], check=True, capture_output=True)
    return np.array(Image.open(io.BytesIO(data.stdout)).convert("RGBA")).astype(float)


def find_element(color):
    """Find the element that has this color in the original images"""
    if color.max() - color.min() < 25:
        return "C"
    return min(
        ORIGINAL_COLORS,
        key=lambda element: np.abs(color - ORIGINAL_COLORS[element]).sum(),
    )


def find_atoms(pixels):
    """Find the element, center and radius of each atom"""
    # The bonds are black, the atoms are not
    is_atom = (pixels[..., 3] > 128) & (pixels[..., :3].max(axis=2) > 60)
    # Separate the atoms that touch each other
    distance = ndimage.distance_transform_edt(is_atom)
    labels, number = ndimage.label(ndimage.binary_erosion(is_atom, iterations=12))
    atoms = []
    for label in range(1, number + 1):
        y, x = ndimage.center_of_mass(labels == label)
        radius = distance[labels == label].max()
        ys, xs = np.indices(is_atom.shape)
        from_center = np.hypot(ys - y, xs - x) / radius
        edge = np.median(pixels[(from_center > 0.8) & (from_center < 0.9)], axis=0)
        element = find_element(edge[:3])
        atoms.append((element, x, y, radius))
    return atoms


def paint(pixels, color, cover):
    """Paint a color over the pixels, where cover is from 0 (nothing) to 1 (all)"""
    cover = np.clip(cover, 0, 1)[..., np.newaxis]
    old_cover = pixels[..., 3:] / 255 * (1 - cover)
    new_cover = cover + old_cover
    mixed = np.asarray(color) * cover + pixels[..., :3] * old_cover
    pixels[..., :3] = mixed / np.maximum(new_cover, 1e-9)
    pixels[..., 3:] = new_cover * 255


def color_sprite(name):
    """Create the sprite of an amino acid"""
    pixels = read_original(name)
    atoms = find_atoms(pixels)
    elements = [element for element, *_ in atoms]
    found = tuple(elements.count(element) for element in "CHNOS")
    assert found == FORMULAS[name], f"{name} has {found}, not {FORMULAS[name]}"
    # What is not covered by an atom, is a bond
    pixels[..., :3] = BOND_COLOR
    ys, xs = np.indices(pixels.shape[:2])
    for element, x, y, radius in atoms:
        distance = np.hypot(xs - x, ys - y)
        paint(pixels, OUTLINE_COLOR, radius + 1.5 - distance)
        color = np.asarray(ATOM_COLORS[element])
        paint(pixels, color, radius * (1 - OUTLINE_WIDTH) - distance)
        # A small highlight at the top-left, to look like a ball
        from_highlight = np.hypot(xs - x + radius * 0.3, ys - y + radius * 0.3)
        paint(pixels, (255, 255, 255), 0.6 * (1 - from_highlight / (radius * 0.35)))
    image = Image.fromarray(pixels.round().astype(np.uint8))
    size = (round(image.width / 3), round(image.height / 3))
    return image.resize(size, Image.Resampling.LANCZOS)


def main():
    """Create the sprites of all amino acids"""
    for name in FORMULAS:
        sprite = color_sprite(name)
        for folder in FOLDERS:
            sprite.save(folder / f"{name}.png", optimize=True)
        print(f"{name}: OK")


if __name__ == "__main__":
    main()
