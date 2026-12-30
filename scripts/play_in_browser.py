"""Check that the browser version works, by playing it in a browser.

Usage, from the root of the repository, after running scripts/build_web.sh:

    pip install pillow playwright
    python3 scripts/play_in_browser.py

This uses the Google Chrome that is installed already.
The screenshots are put in the folder 'browser_screenshots'
"""

import functools
import http.server
import pathlib
import threading

from PIL import Image
from playwright.sync_api import sync_playwright

SCREENSHOTS = pathlib.Path("browser_screenshots")

BLACK = (0, 0, 0)
GRAY = (128, 128, 128)
MAGENTA = (255, 0, 255)
RED = (255, 0, 0)
WHITE = (255, 255, 255)
YELLOW = (255, 255, 0)

# The colors that each screen must have, with the minimum number of pixels
EXPECTED_COLORS = {
    # A black background and '2 Players' in magenta
    "1_number_of_players": {BLACK: 300_000, MAGENTA: 1000},
    # A gray background, 'Player 1' in magenta and 'Player 2' in yellow
    "2_amino_acids": {GRAY: 250_000, MAGENTA: 500, YELLOW: 500},
    # A black background and two life bars of 100 x 10 pixels
    "3_battle": {BLACK: 300_000, RED: 1900},
    # The text 'Cease fire!' in magenta, a red circle around player 2 and white bullets
    "4_cease_fire": {BLACK: 300_000, RED: 2050, MAGENTA: 200, WHITE: 60},
    "5_first_screen_again": {BLACK: 300_000, MAGENTA: 1000},
}


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    """A web server that does not write each request to the screen"""

    def log_message(self, *_):
        pass


def start_web_server():
    """Serve the browser version, at a port that is free"""
    handler = functools.partial(QuietHandler, directory="docs/web")
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f"http://127.0.0.1:{server.server_port}/index.html"


def check_screen(page, name):
    """Take a screenshot, then check that it has the colors expected"""
    page.wait_for_timeout(1500)
    path = SCREENSHOTS / f"{name}.png"
    page.screenshot(path=path)
    pixels = list(Image.open(path).convert("RGB").getdata())
    for color, minimum in EXPECTED_COLORS[name].items():
        number = sum(
            all(abs(a - b) <= 3 for a, b in zip(pixel, color)) for pixel in pixels
        )
        print(f"{name}: {number} pixels have color {color}")
        assert number >= minimum, f"{name} must have {minimum} pixels of color {color}"


def press(page, key, number_of_times=1):
    """Press a key long enough for the game to notice"""
    for _ in range(number_of_times):
        page.keyboard.press(key, delay=150)
        page.wait_for_timeout(150)


def play(page):
    """Play the game, checks each screen"""
    check_screen(page, "1_number_of_players")
    press(page, "Space")
    press(page, "KeyS", 7)
    check_screen(page, "2_amino_acids")
    press(page, "Space")
    check_screen(page, "3_battle")
    press(page, "KeyX", 3)
    press(page, "ShiftRight")
    check_screen(page, "4_cease_fire")
    press(page, "Escape")
    check_screen(page, "5_first_screen_again")


def main():
    """Play the game, fails if there are errors or if a screen is wrong"""
    SCREENSHOTS.mkdir(exist_ok=True)
    errors = []
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(
            channel="chrome",
            args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
        )
        page = browser.new_page(viewport={"width": 600, "height": 600})
        page.on("console", lambda m: errors.append(m.text) if m.type == "error" else None)
        page.on(
            "response",
            lambda r: errors.append(f"{r.status}: {r.url}") if r.status >= 400 else None,
        )
        page.on("requestfailed", lambda request: errors.append(request.url))
        page.goto(start_web_server())
        page.wait_for_function(
            "document.getElementById('status').textContent === ''", timeout=120_000
        )
        page.wait_for_timeout(5000)
        play(page)
        status = page.locator("#status").text_content()
        browser.close()
    assert not status, f"The page shows: {status}"
    assert not errors, f"There were errors: {errors}"
    print("The browser version works")


if __name__ == "__main__":
    main()
