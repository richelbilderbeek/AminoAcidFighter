"""Check that the browser version works, by playing it in a browser.

Usage, from the root of the repository, after running scripts/build_web.sh:

    pip install playwright
    python3 scripts/play_in_browser.py

This uses the Google Chrome that is installed already.
The screenshots are put in the folder 'browser_screenshots'
"""

import functools
import http.server
import pathlib
import threading

from playwright.sync_api import sync_playwright

SCREENSHOTS = pathlib.Path("browser_screenshots")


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


def take_screenshot(page, name):
    """Take a screenshot, returns its bytes"""
    page.wait_for_timeout(1500)
    return page.screenshot(path=SCREENSHOTS / f"{name}.png")


def press(page, key, number_of_times=1):
    """Press a key long enough for the game to notice"""
    for _ in range(number_of_times):
        page.keyboard.press(key, delay=150)
        page.wait_for_timeout(150)


def play(page):
    """Play the game, returns a screenshot of each screen"""
    screens = [take_screenshot(page, "1_number_of_players")]
    press(page, "Space")
    press(page, "KeyS", 7)
    screens.append(take_screenshot(page, "2_amino_acids"))
    press(page, "Space")
    screens.append(take_screenshot(page, "3_battle"))
    press(page, "KeyX", 3)
    press(page, "ShiftRight")
    screens.append(take_screenshot(page, "4_cease_fire"))
    press(page, "Escape")
    screens.append(take_screenshot(page, "5_first_screen_again"))
    return screens


def main():
    """Play the game, fails if there are errors or if nothing happens"""
    SCREENSHOTS.mkdir(exist_ok=True)
    errors = []
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch(
            channel="chrome",
            args=["--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
        )
        page = browser.new_page(viewport={"width": 600, "height": 600})
        page.on("console", lambda m: errors.append(m.text) if m.type == "error" else None)
        page.on("requestfailed", lambda request: errors.append(request.url))
        page.goto(start_web_server())
        page.wait_for_function(
            "document.getElementById('status').textContent === ''", timeout=120_000
        )
        page.wait_for_timeout(5000)
        screens = play(page)
        status = page.locator("#status").text_content()
        browser.close()
    assert not status, f"The page shows: {status}"
    assert not errors, f"There were errors: {errors}"
    assert len(set(screens[:4])) == 4, "The screens must be different"
    print("The browser version works")


if __name__ == "__main__":
    main()
