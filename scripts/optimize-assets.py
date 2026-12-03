"""Asset optimizer for KhazanForEazyMode.

Crops, sharpens, and exports GPU-friendly WebP assets for the frontend
and multi-resolution PNG/ICO assets for the Tauri v2 desktop bundle.
"""

from pathlib import Path
from PIL import Image, ImageEnhance, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
SRC_DIR = ROOT / "assets-source"
WEB_ASSETS_DIR = ROOT / "src" / "assets"
TAURI_ICONS_DIR = ROOT / "src-tauri" / "icons"


def optimize_background() -> None:
    src = SRC_DIR / "bg.jpg"
    img = Image.open(src).convert("RGB")
    w, h = img.size

    # Center-crop 32:9 panorama (7680x2160) to 16:10 (3456x2160) so Khazan,
    # the eclipse, and the wings remain centered without horizontal distortion.
    target_ratio = 16 / 10
    crop_w = int(round(h * target_ratio))
    left = max(0, (w - crop_w) // 2)
    right = min(w, left + crop_w)
    cropped = img.crop((left, 0, right, h))

    resized = cropped.resize((1440, 900), Image.Resampling.LANCZOS)
    sharpened = resized.filter(ImageFilter.UnsharpMask(radius=1.2, percent=115, threshold=3))
    polished = ImageEnhance.Contrast(sharpened).enhance(1.04)

    out = WEB_ASSETS_DIR / "bg-launcher.webp"
    polished.save(out, format="WEBP", quality=84, method=6)
    print(f"Saved {out.relative_to(ROOT)} ({out.stat().st_size / 1024:.1f} KB)")


def optimize_icons() -> None:
    src = SRC_DIR / "icon.png"
    img = Image.open(src).convert("RGBA")
    sharpened = img.filter(ImageFilter.UnsharpMask(radius=0.8, percent=105, threshold=2))

    web_out = WEB_ASSETS_DIR / "app-icon.webp"
    sharpened.save(web_out, format="WEBP", quality=90, method=6)
    print(f"Saved {web_out.relative_to(ROOT)} ({web_out.stat().st_size / 1024:.1f} KB)")

    TAURI_ICONS_DIR.mkdir(parents=True, exist_ok=True)
    sizes = {
        "32x32.png": (32, 32),
        "128x128.png": (128, 128),
        "128x128@2x.png": (256, 256),
        "icon.png": (256, 256),
    }
    for name, size in sizes.items():
        resized = sharpened.resize(size, Image.Resampling.LANCZOS)
        out = TAURI_ICONS_DIR / name
        resized.save(out, format="PNG", optimize=True)
        print(f"Saved {out.relative_to(ROOT)} ({out.stat().st_size / 1024:.1f} KB)")

    ico_out = TAURI_ICONS_DIR / "icon.ico"
    sharpened.save(
        ico_out,
        format="ICO",
        sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    print(f"Saved {ico_out.relative_to(ROOT)} ({ico_out.stat().st_size / 1024:.1f} KB)")


def optimize_logo() -> None:
    src = SRC_DIR / "logo.png"
    img = Image.open(src).convert("RGBA")
    sharpened = img.filter(ImageFilter.UnsharpMask(radius=0.7, percent=105, threshold=2))

    out = WEB_ASSETS_DIR / "khazan-logo.webp"
    sharpened.save(out, format="WEBP", lossless=True, method=6)
    print(f"Saved {out.relative_to(ROOT)} ({out.stat().st_size / 1024:.1f} KB)")


def main() -> None:
    WEB_ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    TAURI_ICONS_DIR.mkdir(parents=True, exist_ok=True)
    optimize_background()
    optimize_icons()
    optimize_logo()


if __name__ == "__main__":
    main()
