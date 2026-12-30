"""Generate a captioned Price Guard demo video from real RPC snapshots.

Requirements: pillow, numpy, imageio, imageio-ffmpeg.
Run from this directory: python generate_demo.py
"""

from pathlib import Path
import json

import imageio.v2 as imageio
import numpy as np
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).parent
WIDTH, HEIGHT = 1280, 720
BG = "#090b14"
PANEL = "#141828"
LINE = "#343b58"
TEXT = "#f3f5ff"
MUTED = "#9aa5c4"
PURPLE = "#a78bfa"
CYAN = "#67e8f9"
GREEN = "#6ee7b7"
AMBER = "#fbbf24"
RED = "#fb7185"

FONT_DIR = Path("/usr/share/fonts/truetype/dejavu")


def font(size, bold=False, mono=False):
    if mono:
        name = "DejaVuSansMono-Bold.ttf" if bold else "DejaVuSansMono.ttf"
    else:
        name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    path = FONT_DIR / name
    if path.exists():
        return ImageFont.truetype(str(path), size)
    return ImageFont.load_default()


def wrap_text(draw, text, text_font, max_width):
    lines = []
    for paragraph in str(text).split("\n"):
        words = paragraph.split()
        if not words:
            lines.append("")
            continue
        line = words[0]
        for word in words[1:]:
            candidate = line + " " + word
            if draw.textlength(candidate, font=text_font) <= max_width:
                line = candidate
            else:
                lines.append(line)
                line = word
        lines.append(line)
    return lines


def wrapped(draw, text, xy, text_font, fill, max_width, spacing=8):
    x, y = xy
    for line in wrap_text(draw, text, text_font, max_width):
        draw.text((x, y), line, font=text_font, fill=fill)
        y += text_font.size + spacing
    return y


def base_slide(title, kicker="PRICE GUARD · STELLAR TESTNET"):
    image = Image.new("RGB", (WIDTH, HEIGHT), BG)
    draw = ImageDraw.Draw(image)
    draw.rectangle((0, 0, 12, HEIGHT), fill=PURPLE)
    draw.text((64, 38), kicker, font=font(18, bold=True), fill=PURPLE)
    draw.text((64, 82), title, font=font(42, bold=True), fill=TEXT)
    draw.line((64, 154, 1216, 154), fill=LINE, width=2)
    draw.text((64, 680), "Stellar Hacks: Full Orbit · Price Guard", font=font(16), fill=MUTED)
    return image, draw


def format_price(raw):
    text = str(raw)
    negative = text.startswith("-")
    digits = text[1:] if negative else text
    padded = digits.zfill(9)
    whole = padded[:-8] or "0"
    fraction = padded[-8:].rstrip("0")
    grouped = f"{int(whole):,}" if whole.isdigit() else whole
    return f"{'-' if negative else ''}${grouped}{'.' + fraction if fraction else ''}"


def age_text(timestamp, checked_at):
    seconds = max(0, int(checked_at) - int(timestamp))
    if seconds < 3600:
        return f"{seconds // 60}m old"
    return f"{seconds / 3600:.1f}h old"


def title_slide():
    image = Image.new("RGB", (WIDTH, HEIGHT), BG)
    draw = ImageDraw.Draw(image)
    draw.ellipse((820, -180, 1400, 400), fill="#171437")
    draw.rectangle((0, 0, 14, HEIGHT), fill=PURPLE)
    draw.text((64, 54), "STELLAR HACKS: FULL ORBIT", font=font(20, bold=True), fill=PURPLE)
    draw.text((64, 190), "Price Guard", font=font(72, bold=True), fill=TEXT)
    draw.text((64, 290), "Multi-oracle BTC/USD protection", font=font(36, bold=True), fill=CYAN)
    wrapped(
        draw,
        "Reflector + Chainlink + RedStone → median, freshness and dispersion guard on Soroban.",
        (64, 370),
        font(25),
        MUTED,
        900,
    )
    draw.rounded_rectangle((64, 500, 440, 556), radius=18, fill="#1d2940")
    draw.text((88, 516), "REAL TESTNET CONTRACT CALLS", font=font(18, bold=True), fill=GREEN)
    draw.text((64, 650), "Captioned demo · no wallet or real funds required", font=font(18), fill=MUTED)
    return image


def architecture_slide():
    image, draw = base_slide("Three oracles. One guarded decision.")
    providers = ["Reflector", "Chainlink", "RedStone"]
    for index, provider in enumerate(providers):
        y = 200 + index * 112
        draw.rounded_rectangle((64, y, 370, y + 76), radius=16, fill=PANEL, outline=LINE, width=2)
        draw.text((88, y + 22), provider, font=font(25, bold=True), fill=TEXT)
        draw.line((370, y + 38, 500, y + 38), fill=CYAN, width=4)
        draw.polygon([(500, y + 38), (482, y + 28), (482, y + 48)], fill=CYAN)
    draw.rounded_rectangle((500, 250, 790, 430), radius=20, fill="#211b3d", outline=PURPLE, width=3)
    draw.text((530, 280), "Price Guard", font=font(30, bold=True), fill=PURPLE)
    wrapped(draw, "Normalize → median\nDispersion → freshness", (530, 340), font(21), TEXT, 230)
    draw.line((790, 340, 920, 340), fill=GREEN, width=4)
    draw.polygon([(920, 340), (902, 330), (902, 350)], fill=GREEN)
    draw.rounded_rectangle((920, 250, 1216, 430), radius=20, fill="#12332d", outline=GREEN, width=3)
    draw.text((950, 280), "LendingGuard", font=font(28, bold=True), fill=GREEN)
    wrapped(draw, "Returns median only when Safe. Otherwise blocks the operation.", (950, 340), font(20), TEXT, 240)
    wrapped(draw, "On-chain composition for a lending or trading protocol.", (64, 570), font(23), MUTED, 1100)
    return image


def integration_slide():
    image, draw = base_slide("On-chain consumer blocks unsafe prices")
    draw.rounded_rectangle((64, 200, 560, 500), radius=20, fill=PANEL, outline=PURPLE, width=3)
    draw.text((94, 232), "Price Guard", font=font(32, bold=True), fill=PURPLE)
    wrapped(draw, "guard_btc() returns the complete report: quotes, median, dispersion and freshness.", (94, 300), font(22), TEXT, 420)
    draw.line((560, 350, 710, 350), fill=CYAN, width=4)
    draw.polygon([(710, 350), (692, 340), (692, 360)], fill=CYAN)
    draw.rounded_rectangle((710, 200, 1216, 500), radius=20, fill="#12332d", outline=GREEN, width=3)
    draw.text((740, 232), "LendingGuard", font=font(32, bold=True), fill=GREEN)
    wrapped(draw, "safe_median() calls Price Guard on-chain. It returns the median only for Safe; Stale, Dispersion and Invalid return UnsafePrice.", (740, 300), font(22), TEXT, 430)
    draw.text((64, 570), "Example integration for lending, trading and liquidation safeguards.", font=font(22), fill=MUTED)
    return image


def report_slide(capture, title, note, filename):
    report = capture["report"]
    image, draw = base_slide(title)
    status = report["status"]
    status_color = GREEN if status == "Safe" else AMBER if status == "Stale" else RED
    draw.rounded_rectangle((64, 184, 280, 236), radius=18, fill=status_color)
    draw.text((86, 198), status.upper(), font=font(20, bold=True), fill=BG)
    draw.text((64, 268), format_price(report["median_price"]), font=font(50, bold=True), fill=TEXT)
    draw.text((64, 334), "Median BTC/USD · normalized to 8 decimals", font=font(20), fill=MUTED)

    for index, quote in enumerate(report["quotes"]):
        x = 64 + index * 390
        draw.rounded_rectangle((x, 400, x + 360, 574), radius=16, fill=PANEL, outline=LINE, width=2)
        draw.text((x + 20, 420), quote["provider"], font=font(22, bold=True), fill=[PURPLE, CYAN, GREEN][index])
        draw.text((x + 20, 462), format_price(quote["price"]), font=font(25, bold=True), fill=TEXT)
        age = age_text(quote["timestamp"], report["checked_at"])
        draw.text((x + 20, 510), f"{quote['source_decimals']} decimals · {age}", font=font(17), fill=MUTED)
    wrapped(draw, note, (64, 606), font(19), status_color, 1130)
    image.save(ROOT / filename)


def verify_slide():
    image, draw = base_slide("Verify the project")
    lines = [
        "GitHub: https://github.com/ogeth777/price-guard",
        "Price Guard: CBVNBWDFNHOKF7SPWU6WAOEHR54UOEHCXOXS4UL7OUYG7WT5PKA6DGRY",
        "LendingGuard: CDYJMI7MNWRJ4Z57ATKLH6VZCH3MQT4YIIJWSCM623LHIZCVPPUH46OS",
        "Run: npm install && npm start",
        "Tests: cargo test --workspace",
        "CI: GitHub Actions · Testnet only · no real funds",
    ]
    y = 190
    for line in lines:
        y = wrapped(draw, line, (64, y), font(19, mono=True), CYAN if line.startswith(("GitHub", "Run", "Tests")) else TEXT, 1130, spacing=6) + 18
    return image


def main():
    safe = json.loads((ROOT / "safe-report.json").read_text())
    current = json.loads((ROOT / "current-report.json").read_text())
    slides = [
        (title_slide(), 5),
        (architecture_slide(), 5),
    ]
    # Build the report slides through the same renderer used for current data.
    safe_path = ROOT / "_safe_slide.png"
    report_slide(
        safe,
        "Earlier live snapshot: Safe",
        "All three feeds were within the Testnet thresholds. LendingGuard returns the median for Safe reports.",
        safe_path.name,
    )
    slides.append((Image.open(safe_path).convert("RGB"), 5))
    current_path = ROOT / "_current_slide.png"
    report_slide(
        current,
        "Current live snapshot: Stale",
        "Chainlink is older than the 2-hour Testnet threshold. LendingGuard correctly returns UnsafePrice.",
        current_path.name,
    )
    slides.append((Image.open(current_path).convert("RGB"), 5))
    slides.append((integration_slide(), 4))
    slides.append((verify_slide(), 6))

    output = ROOT / "price-guard-demo.mp4"
    fps = 2
    with imageio.get_writer(output, fps=fps, codec="libx264", quality=7, pixelformat="yuv420p") as writer:
        for image, seconds in slides:
            frame = np.asarray(image.convert("RGB"))
            for _ in range(seconds * fps):
                writer.append_data(frame)
    safe_path.unlink(missing_ok=True)
    current_path.unlink(missing_ok=True)
    print(f"Created {output} ({output.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
