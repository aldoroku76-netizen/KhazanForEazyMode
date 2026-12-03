"""Asset optimizer for KhazanForEazyMode (Pure Native Desktop).

Crops, sharpens, and exports VRAM-friendly WebP/PNG/ICO assets embedded
directly into the standalone native executable.
"""

from pathlib import Path
from PIL import Image, ImageEnhance, ImageFilter

ROOT = Path(__file__).resolve().parent.parent
SRC_DIR = ROOT / "assets-source"
ASSETS_DIR = ROOT / "assets"


def optimize_background() -> None:
    src = SRC_DIR / "bg.jpg"
    img = Image.open(src).convert("RGB")
    w, h = img.size

    # Center-crop 32:9 panorama (7680x2160) to 16:10 (3456x2160) so Khazan,
    # the eclipse, and the wings remain centered without horizontal squishing.
    target_ratio = 16 / 10
    crop_w = int(round(h * target_ratio))
    left = max(0, (w - crop_w) // 2)
    right = min(w, left + crop_w)
    cropped = img.crop((left, 0, right, h))

    resized = cropped.resize((1280, 800), Image.Resampling.LANCZOS)
    sharpened = resized.filter(ImageFilter.UnsharpMask(radius=1.2, percent=115, threshold=3))
    polished = ImageEnhance.Contrast(sharpened).enhance(1.04)

    out = ASSETS_DIR / "bg-launcher.webp"
    polished.save(out, format="WEBP", quality=82, method=6)
    print(f"Saved {out.relative_to(ROOT)} ({out.stat().st_size / 1024:.1f} KB)")


def optimize_icons() -> None:
    src = SRC_DIR / "icon.png"
    img = Image.open(src).convert("RGBA")
    sharpened = img.filter(ImageFilter.UnsharpMask(radius=0.8, percent=105, threshold=2))

    webp_out = ASSETS_DIR / "app-icon.webp"
    sharpened.save(webp_out, format="WEBP", quality=90, method=6)
    print(f"Saved {webp_out.relative_to(ROOT)} ({webp_out.stat().st_size / 1024:.1f} KB)")

    png_out = ASSETS_DIR / "icon.png"
    sharpened.resize((256, 256), Image.Resampling.LANCZOS).save(
        png_out, format="PNG", optimize=True
    )
    print(f"Saved {png_out.relative_to(ROOT)} ({png_out.stat().st_size / 1024:.1f} KB)")

    ico_out = ASSETS_DIR / "icon.ico"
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

    out = ASSETS_DIR / "khazan-logo.webp"
    sharpened.save(out, format="WEBP", lossless=True, method=6)
    print(f"Saved {out.relative_to(ROOT)} ({out.stat().st_size / 1024:.1f} KB)")


def main() -> None:
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    optimize_background()
    optimize_icons()
    optimize_logo()


if __name__ == "__main__":
    main()
