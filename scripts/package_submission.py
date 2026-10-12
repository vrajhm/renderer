"""Package source files and the five final images without the project directory."""
from pathlib import Path
import shutil
import struct
import zipfile

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "submission"
NAMES = ["01_lambert", "02_blinn_phong", "03_warm_cool", "04_shininess", "05_evening"]


def main():
    images = [ROOT / "renders" / "stage2" / f"{name}.png" for name in NAMES]
    # Check dimensions before producing a package; previews are not submissions.
    for image in images:
        data = image.read_bytes()
        if data[:8] != b"\x89PNG\r\n\x1a\n" or struct.unpack(">II", data[16:24]) != (1024, 768):
            raise ValueError(f"Expected a 1024x768 PNG: {image}")
    OUTPUT.mkdir(exist_ok=True)
    manifest = (ROOT / "Cargo.toml").read_text()
    manifest += '\n[lib]\npath = "lib.rs"\n\n[[bin]]\nname = "renderer"\npath = "main.rs"\n'
    with zipfile.ZipFile(OUTPUT / "source_code.zip", "w", zipfile.ZIP_DEFLATED) as archive:
        for source in sorted((ROOT / "src").glob("*.rs")):
            archive.write(source, source.name)
        archive.writestr("Cargo.toml", manifest)
        archive.write(ROOT / "Cargo.lock", "Cargo.lock")
        archive.writestr("BUILD.md", "Extract these files together, then run `cargo test` and `cargo run --release`.\nRequires Rust with edition 2024 support and the dependencies in Cargo.lock.\nThe five PNGs are generated in renders/stage2/.\n")
    for image in images:
        shutil.copy2(image, OUTPUT / image.name)
    shutil.copy2(ROOT / "docs" / "video-script.md", OUTPUT / "video-script.md")
    print(f"Packaged source, five PNGs, and recording script in {OUTPUT}")
    print("Add your recorded three-minute video before submitting.")


if __name__ == "__main__":
    main()
