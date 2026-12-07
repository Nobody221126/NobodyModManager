from pathlib import Path
from io import BytesIO
import struct
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
SIZES = (16, 20, 24, 32, 48, 64, 128, 256)


def render(size):
    scale = 4
    image = Image.new('RGBA', (size * scale, size * scale), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    def polygon(points, fill):
        draw.polygon([(round(x * size * scale / 100), round(y * size * scale / 100)) for x, y in points], fill=fill)
    # Chamfered dark tile with a single bold, angular M silhouette.
    polygon([(13, 2), (87, 2), (98, 13), (98, 87), (87, 98), (13, 98), (2, 87), (2, 13)], '#bd713a')
    polygon([(15, 6), (85, 6), (94, 15), (94, 85), (85, 94), (15, 94), (6, 85), (6, 15)], '#18120e')
    polygon([(15, 76), (15, 24), (29, 24), (50, 48), (71, 24), (85, 24), (85, 76), (71, 76), (71, 45), (50, 67), (29, 45), (29, 76)], '#ffad60')
    return image.resize((size, size), Image.Resampling.LANCZOS)


def main():
    render(256).save(ROOT / 'frontend' / 'manager-mark.png', optimize=True)
    images = []
    for size in SIZES:
        stream = BytesIO()
        render(size).save(stream, format='PNG', optimize=True)
        images.append(stream.getvalue())
    offset = 6 + 16 * len(images)
    entries = []
    for size, image in zip(SIZES, images):
        entries.append(struct.pack('<BBBBHHII', size % 256, size % 256, 0, 0, 1, 32, len(image), offset))
        offset += len(image)
    (ROOT / 'icons' / 'icon.ico').write_bytes(struct.pack('<HHH', 0, 1, len(images)) + b''.join(entries) + b''.join(images))


if __name__ == '__main__':
    main()
