"""Color the atoms and bonds in the sprites of the amino acids.

Usage, from the root of the repository:

    pip install numpy pillow scipy
    python3 scripts/color_sprites.py

This uses the original images, as stored in the history of the repository.
It checks that each sprite has the atoms of the real molecule.

The hidden fighters have no original image: GABA and pyrrolysine are drawn,
selenocysteine is a cysteine with a selenium instead of a sulphur atom
"""

import io
import itertools
import math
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
    "Se": (255, 140, 0),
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


# The sizes in a drawn image, in pixels in the game
SCALE = 0.12 * 70 / 97  # Pixels in the game per pixel in the image
ATOM_RADIUS = 4.1
BOND_WIDTH = 1.8
HYDROGEN_BOND = 12.8

# The atoms of the drawn amino acids, without most of the hydrogen atoms: the element,
# its place from the alpha-carbon (positive y is down), the index of its neighbor
# and the directions of its hydrogen atoms, in degrees, clockwise from the right.
# The COOH group is at the same place as in the other amino acids
GABA = [
    ("C", 0, 0, None, [-50, -130]),
    ("C", 10.7, 6.2, 0, []),
    ("O", 21.6, 0, 1, [28.4]),
    ("O", 11, 18.6, 1, []),
    ("C", -10.9, 6.2, 0, [60, 240]),
    ("C", -21.8, 12.4, 4, [60, 240]),
    ("N", -32.7, 18.6, 5, [90, 210]),
]
PYRROLYSINE = [
    ("C", 0, 0, None, [90]),
    ("C", 10.7, 6.2, 0, []),
    ("O", 21.6, 0, 1, [28.4]),
    ("O", 11, 18.6, 1, []),
    ("N", -10.9, 6.2, 0, [90, 210]),
    ("C", 0, -12.6, 0, [0, 180]),
    ("C", 0, -25.2, 5, [0, 180]),
    ("C", 0, -37.8, 6, [0, 180]),
    ("C", 0, -50.4, 7, [0, 180]),
    ("N", 0, -63, 8, [180]),
    ("C", 0, -75.6, 9, []),
    ("O", 11.4, -70.3, 10, []),
    # The ring
    ("C", 0, -88.2, 10, [17]),
    ("N", 10.2, -95.6, 12, []),
    ("C", 6.3, -107.6, 13, [-54]),
    ("C", -6.3, -107.6, 14, [-86, -166]),
    ("C", -10.2, -95.6, 15, [115]),
    ("C", -22.6, -93.4, 16, [100, 170, 250]),
]
# The molecules, with the indices of the two atoms that close the ring, if there is one,
# and the number of C, H, N, O and S atoms
DRAWN = {
    "gaba": (GABA, [], (4, 9, 1, 2, 0)),
    "pyrrolysine": (PYRROLYSINE, [(12, 16)], (12, 21, 3, 3, 0)),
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


def paint_atoms(pixels, atoms):
    """Paint the atoms as balls"""
    ys, xs = np.indices(pixels.shape[:2])
    for element, x, y, radius in atoms:
        distance = np.hypot(xs - x, ys - y)
        paint(pixels, OUTLINE_COLOR, radius + 1.5 - distance)
        color = np.asarray(ATOM_COLORS[element])
        paint(pixels, color, radius * (1 - OUTLINE_WIDTH) - distance)
        # A small highlight at the top-left, to look like a ball
        from_highlight = np.hypot(xs - x + radius * 0.3, ys - y + radius * 0.3)
        paint(pixels, (255, 255, 255), 0.6 * (1 - from_highlight / (radius * 0.35)))


def check_formula(name, atoms, formula):
    """Check that the atoms are those of the real molecule"""
    elements = [element for element, *_ in atoms]
    found = tuple(elements.count(element) for element in "CHNOS")
    assert found == formula, f"{name} has {found}, not {formula}"


def to_sprite(pixels):
    """Convert the pixels to a sprite"""
    image = Image.fromarray(pixels.round().astype(np.uint8))
    size = (round(image.width / 3), round(image.height / 3))
    return image.resize(size, Image.Resampling.LANCZOS)


def color_sprite(name, replace=None):
    """Create a sprite from an original image, where elements can be replaced"""
    pixels = read_original(name)
    atoms = find_atoms(pixels)
    check_formula(name, atoms, FORMULAS[name])
    atoms = [((replace or {}).get(atom[0], atom[0]), *atom[1:]) for atom in atoms]
    # What is not covered by an atom, is a bond
    pixels[..., :3] = BOND_COLOR
    paint_atoms(pixels, atoms)
    return to_sprite(pixels)


def draw_sprite(name):
    """Create a sprite without an original image"""
    molecule, ring_bonds, formula = DRAWN[name]
    atoms = [(element, x, y) for element, x, y, *_ in molecule]
    bonds = [(index, atom[3]) for index, atom in enumerate(molecule) if index > 0]
    bonds += ring_bonds
    for index, (_, x, y, _, angles) in enumerate(molecule):
        for angle in map(math.radians, angles):
            bonds.append((index, len(atoms)))
            to_x = x + HYDROGEN_BOND * math.cos(angle)
            to_y = y + HYDROGEN_BOND * math.sin(angle)
            atoms.append(("H", to_x, to_y))
    check_formula(name, atoms, formula)
    for a, b in itertools.combinations(atoms, 2):
        assert math.dist(a[1:], b[1:]) > 2 * ATOM_RADIUS, f"{a} and {b} overlap"
    # From pixels in the game to pixels in the image
    left, top = (min(atom[i] for atom in atoms) - ATOM_RADIUS - 0.5 for i in (1, 2))
    right, bottom = (max(atom[i] for atom in atoms) + ATOM_RADIUS + 0.5 for i in (1, 2))
    places = [((x - left) / SCALE, (y - top) / SCALE) for _, x, y in atoms]
    size = (math.ceil((bottom - top) / SCALE), math.ceil((right - left) / SCALE))
    pixels = np.zeros((*size, 4))
    ys, xs = np.indices(size)
    for a, b in bonds:
        (x1, y1), (x2, y2) = places[a], places[b]
        length = math.dist(places[a], places[b])
        along = ((xs - x1) * (x2 - x1) + (ys - y1) * (y2 - y1)) / length**2
        along = np.clip(along, 0, 1)
        distance = np.hypot(xs - x1 - along * (x2 - x1), ys - y1 - along * (y2 - y1))
        paint(pixels, BOND_COLOR, BOND_WIDTH / 2 / SCALE - distance)
    radius = ATOM_RADIUS / SCALE
    paint_atoms(pixels, [(a[0], *place, radius) for a, place in zip(atoms, places)])
    center = tuple(round(value) for value in places[0])
    print(f"{name}: width {size[1]}, height {size[0]}, center {center}")
    return to_sprite(pixels)


def main():
    """Create the sprites of all amino acids"""
    sprites = {name: color_sprite(name) for name in FORMULAS}
    sprites["selenocysteine"] = color_sprite("cysteine", {"S": "Se"})
    sprites.update({name: draw_sprite(name) for name in DRAWN})
    for name, sprite in sprites.items():
        for folder in FOLDERS:
            sprite.save(folder / f"{name}.png", optimize=True)
        print(f"{name}: OK")


if __name__ == "__main__":
    main()
