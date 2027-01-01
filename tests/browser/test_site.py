"""The production build in a real browser: what the native unit tests can't see."""

import functools
import http.server
import threading
from pathlib import Path

import pytest
from playwright.sync_api import Page, expect

SITE = Path(__file__).parents[2] / "target" / "site"

# The same payloads as in src/utils/encrypt_argon2.rs, made with Node's OpenSSL.
STORED = {
    "XChaCha20-Poly1305": (
        "xchacha20poly1305:AACAAAMBAAECAwQFBgcICQoLDA0OD0BBQkNERUZHSElKS0xNTk9QUVJTVFVWV5u"
        "yyM3C27v/VYToUh8yYgX3/fyfGSJ+wSsTjryOrn/uWacPbxDSO7ihWBsV8tJDbubPNPZ3aG/R1025/HJAreh"
        "Nm0UbseRDNzGkCowFWRRabVwLJ9q70u3Q+U6SDFagXduaJmeIuwsPCUDnPC+ojnPfNLmoIXkYozvhwgy2tPT"
        "hZxfDFmeR3bGDBGLLkuplZcyDZflsMzQyn7+w/uoGYIwOQv6Xb7HL900y5wVLsY8NAo4Eg//qIWJyT9UBKw9"
        "78jApDdkRVm2LLGh0cOK4Om299r21qhHIgTZmkwTmL3m/kkMsmKuyVZ2u0krcGdhfopqsEZMIEQULgc1f9LN"
        "IBWV4/EFhEXPZKhlQxsGIpwit"
    ),
    "AES-256-GCM + HKDF": (
        "aes256gcm:AACAAAMBAAECAwQFBgcICQoLDA0OD0BBQkNERUZHSElKS9j+dPVEIck/qfYf6sPhBDi53Ci"
        "a6w1bOQ6QR2kREC+GzMKr44b5CuVLHNifoPchZic2obi5xwHcwoUpIOTfsuI1+cSmg22p7O/hpuWIPoMIPu3"
        "DPt7e6VtNg0kyIxS9Itre58XIrSH4k3ZvSJ2ZLIWPJz/fPgWWjKcSeVdfQZmNxR3mh3VECz4CO5ZBINXuTRP"
        "8u/D7tuAZKxy/MkOKnw8f+akR3nugdKcri2mQmtosU7L5DDg8bfEPi8yWtKty6k6LFrJoR+9s1vndV+rd9wj"
        "1AK2Y+JyH86WgUlzafrs+hWqPp6gxuvoYNWrrmwAFS0puPyBZAatmQ6fTH4nWjgHYKMMhL4L2filPgmqjVyq"
        "y"
    ),
    "AES-256-GCM-SIV": (
        "aes256gcmsiv:AAEAAAMBAAECAwQFBgcICQoLDA0OD0BBQkNERUZHSElKS00NDI5jOVFtkOOS6A4liR+G"
        "pHsr0dvJDyoIj+lvhg1D18WvOKPAQkZln+U6RCCbCrYbPvwECpfDuoI7Sveo1ang376QDCWyQWpTCV/R7V4K"
        "5cZ0XLXxdv4wu9CYIhSHyPP/vDtsGKJRFUrikNv+cz4EN55pV8mfWc5OND/lDqCh9God5jEHcSrpVqaSPwcG"
        "ogAM2y5rPncc8ZP+qKBECS+Spd1NqaxwKAtjhxhwd1iYSU7gBmhIQ5THyD1QTSGDikUQ/f4mmQJPC01Op8/b"
        "Ejaj/6oBdmcel6KMXSFRnsgYgPV9GMdl5vzQCd+4fD/Dj29F3Ri6wCa7jbKDhuNp/as/yq50ygagCth08FsN"
        "tyzt"
    ),
    "Legacy: AES-256-GCM (SHA-256)": (
        "AAECAwQFBgcICQoL-xWenealL/L3RysEmxi1jZr8DokDapx8Xhg5zpxV9StXSE2MRUSTV45qU"
    ),
}


class PagesHandler(http.server.SimpleHTTPRequestHandler):
    """Like GitHub Pages: `/encrypt` is `encrypt.html`, unknown paths get `404.html`."""

    def do_GET(self):
        path = Path(self.translate_path(self.path))
        if path.with_suffix(".html").is_file():
            self.path = f"{self.path}.html"
        super().do_GET()

    def send_error(self, code, message=None, explain=None):
        if code != 404:
            return super().send_error(code, message, explain)
        body = (SITE / "404.html").read_bytes()
        self.send_response(404)
        self.send_header("Content-Type", "text/html")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, *args):
        pass


@pytest.fixture(scope="session")
def base_url():
    assert (SITE / "index.html").is_file(), "run scripts/build.sh first"
    handler = functools.partial(PagesHandler, directory=str(SITE))
    with http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler) as server:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        yield f"http://127.0.0.1:{server.server_port}"
        server.shutdown()


@pytest.fixture(autouse=True)
def no_errors_or_external_requests(page: Page, base_url: str):
    """The site promises that nothing leaves the browser."""
    problems = []
    page.on("pageerror", lambda e: problems.append(f"error: {e}"))
    page.on(
        "console",
        lambda m: problems.append(f"console: {m.text}") if m.type in ("error", "warning") else None,
    )
    page.on(
        "request",
        lambda r: None if r.url.startswith((base_url, "data:")) else problems.append(f"request: {r.url}"),
    )
    yield problems
    assert problems == []


def open_page(page: Page, path: str):
    page.goto(path)
    # Until hydration the page is plain HTML. The home page fills its UUIDs in an Effect, but the
    # others have nothing visible to wait for.
    page.wait_for_load_state("networkidle")


def test_digest(page: Page):
    open_page(page, "/")
    page.locator("textarea").first.fill("abc")
    expect(
        page.get_by_text("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    ).to_be_visible()


def test_argon2_hash_and_verify(page: Page):
    open_page(page, "/pass_hash")
    page.locator("#argon2-hash-password").fill("secret")
    page.get_by_role("button", name="Hash password").click()
    page.get_by_role("button", name="Verify this").click()
    page.locator("#argon2-verify-password").fill("secret")
    page.get_by_role("button", name="Verify password").click()
    expect(page.get_by_text("The password matches this hash")).to_be_visible()


@pytest.mark.parametrize("scheme", STORED)
def test_encrypt_and_decrypt(page: Page, scheme: str):
    open_page(page, "/encrypt")
    # The radio covers its whole card.
    page.get_by_role("radio", name=scheme).check()
    page.locator("#encrypt-text").fill("नमस्ते, world")
    page.locator("#encrypt-key").fill(" pass é")
    page.get_by_role("button", name="Encrypt", exact=True).click()
    page.get_by_role("button", name="Decrypt this").click()
    expect(page.locator("form").get_by_text(scheme)).to_be_visible()

    decrypt = page.get_by_role("button", name="Decrypt", exact=True)
    decrypt.click()
    expect(page.locator("output")).to_have_text("नमस्ते, world")

    page.locator("#encrypt-key").fill("pass é")
    decrypt.click()
    expect(page.get_by_text("Wrong passphrase, or the payload was changed.")).to_be_visible()
    expect(page.locator("output")).to_have_text("")


def test_encryption_settings(page: Page):
    open_page(page, "/encrypt")
    memory, passes, lanes = (page.locator(f"#encrypt-{f}") for f in ("memory", "passes", "lanes"))
    reset = page.get_by_role("button", name="Reset to defaults")
    expect(memory).to_have_value("32")
    expect(reset).to_be_hidden()

    # Every algorithm has its own defaults, and the legacy format has no settings.
    memory.fill("100")
    page.get_by_role("radio", name="AES-256-GCM-SIV").check()
    expect(memory).to_have_value("64")
    page.get_by_role("radio", name="Legacy").check()
    expect(memory).to_be_hidden()
    page.get_by_role("radio", name="XChaCha20-Poly1305").check()
    expect(memory).to_have_value("32")

    # Out of range values are pulled in when leaving the field.
    memory.fill("5")
    memory.blur()
    expect(memory).to_have_value("19")
    reset.click()
    expect(memory).to_have_value("32")

    memory.fill("20")
    passes.fill("2")
    lanes.fill("2")
    page.locator("#encrypt-text").fill("hello")
    page.locator("#encrypt-key").fill("secret")
    page.get_by_role("button", name="Encrypt", exact=True).click()
    page.get_by_role("button", name="Decrypt this").click()
    expect(page.get_by_text("Argon2id · 20 MiB · 2 passes · 2 lanes")).to_be_visible()
    page.get_by_role("button", name="Decrypt", exact=True).click()
    expect(page.locator("output")).to_have_text("hello")


@pytest.mark.parametrize("scheme", STORED)
def test_stored_payloads_still_decrypt(page: Page, scheme: str):
    open_page(page, "/encrypt")
    page.get_by_role("radio", name="Decrypt").check()
    page.locator("#encrypt-text").fill(STORED[scheme])
    expect(page.locator("form").get_by_text(scheme)).to_be_visible()
    page.locator("#encrypt-key").fill("correct horse é ")
    page.get_by_role("button", name="Decrypt", exact=True).click()
    expect(page.locator("output")).to_have_text("नमस्ते, vector")


def test_unknown_address(page: Page, no_errors_or_external_requests: list):
    open_page(page, "/nope")
    expect(page.get_by_role("heading", name="This page doesn't exist")).to_be_visible()
    # Chrome logs the 404 itself.
    no_errors_or_external_requests[:] = [
        p for p in no_errors_or_external_requests if "status of 404" not in p
    ]
