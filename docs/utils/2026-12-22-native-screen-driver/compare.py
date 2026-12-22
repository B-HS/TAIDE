import argparse
import json
import sys
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

CELL = 25
GAP = 6
LABEL_HEIGHT = 14
DEFAULT_THRESHOLD = 24
MAX_CELLS = 60


def parse_box(text, size):
    if not text:
        return (0, 0, *size)
    x0, y0, x1, y1 = (int(value) for value in text.split(","))
    return (max(0, x0), max(0, y0), min(size[0], x1), min(size[1], y1))


def dominant(image):
    colors = image.getcolors(image.size[0] * image.size[1])
    count, color = max(colors)
    return "#%02x%02x%02x" % color, count


def ink_rows(image, background, threshold):
    base = Image.new("RGB", image.size, background)
    delta = ImageChops.difference(image, base).convert("L").point(lambda value: 255 if value > threshold else 0)
    return delta.getbbox()


def spans(mask, axis):
    width, height = mask.size
    pixels = mask.load()
    outer, inner = (height, width) if axis == "rows" else (width, height)
    found, start = [], None
    for index in range(outer):
        has_ink = any((pixels[cross, index] if axis == "rows" else pixels[index, cross]) for cross in range(inner))
        if has_ink and start is None:
            start = index
        if not has_ink and start is not None:
            found.append((start, index))
            start = None
    if start is not None:
        found.append((start, outer))
    return found


def measure(name, part, box, background, threshold):
    delta = ImageChops.difference(part, Image.new("RGB", part.size, background))
    mask = delta.convert("L").point(lambda value: 255 if value > threshold else 0)
    values = [sum(pixel) / 3 for pixel in delta.getdata()]
    peak = max(values)
    print(json.dumps({
        "image": name,
        "rows": [[start + box[1], end + box[1]] for start, end in spans(mask, "rows")],
        "columns": [[start + box[0], end + box[0]] for start, end in spans(mask, "columns")],
        "ink": round(sum(values) / peak, 1) if peak else 0,
        "peak": round(peak, 1),
    }))


def report(old, new, box, threshold, with_spans):
    old_part, new_part = old.crop(box), new.crop(box)
    mask = ImageChops.difference(old_part, new_part).convert("L").point(lambda value: 255 if value > threshold else 0)
    changed = sum(mask.histogram()[255:])
    total = mask.size[0] * mask.size[1]
    print(json.dumps({"box": box, "changed_pixels": changed, "ratio": round(changed / total, 4), "diff_bbox": mask.getbbox()}))
    for name, part in (("old", old_part), ("new", new_part)):
        color, count = dominant(part)
        rgb = tuple(int(color[index:index + 2], 16) for index in (1, 3, 5))
        ink = ink_rows(part, rgb, threshold)
        absolute = None if ink is None else [ink[0] + box[0], ink[1] + box[1], ink[2] + box[0], ink[3] + box[1]]
        print(json.dumps({"image": name, "background": color, "background_ratio": round(count / total, 3), "ink_bbox": absolute}))
        if with_spans:
            measure(name, part, box, rgb, threshold)
    cells = []
    for top in range(0, mask.size[1], CELL):
        for left in range(0, mask.size[0], CELL):
            part = mask.crop((left, top, min(left + CELL, mask.size[0]), min(top + CELL, mask.size[1])))
            count = sum(part.histogram()[255:])
            if count:
                cells.append((count, left + box[0], top + box[1]))
    cells.sort(reverse=True)
    for count, left, top in cells[:MAX_CELLS]:
        print("cell x=%d y=%d changed=%d" % (left, top, count))
    if len(cells) > MAX_CELLS:
        print("cells omitted: %d" % (len(cells) - MAX_CELLS))


def compose(old, new, box, zoom, out):
    parts = [("original", old.crop(box)), ("native", new.crop(box))]
    width, height = parts[0][1].size
    scaled = (width * zoom, height * zoom)
    stacked = scaled[0] > scaled[1]
    size = (scaled[0], (scaled[1] + LABEL_HEIGHT) * 2 + GAP) if stacked else (scaled[0] * 2 + GAP, scaled[1] + LABEL_HEIGHT)
    canvas = Image.new("RGB", size, "#ff00ff")
    draw = ImageDraw.Draw(canvas)
    for index, (label, part) in enumerate(parts):
        left = 0 if stacked else index * (scaled[0] + GAP)
        top = index * (scaled[1] + LABEL_HEIGHT + GAP) if stacked else 0
        draw.rectangle((left, top, left + scaled[0], top + LABEL_HEIGHT), fill="#000000")
        draw.text((left + 2, top + 1), label, fill="#ffffff")
        canvas.paste(part.resize(scaled, Image.NEAREST), (left, top + LABEL_HEIGHT))
    Path(out).parent.mkdir(parents=True, exist_ok=True)
    canvas.save(out)
    print("wrote %s %dx%d" % (out, *canvas.size))


def main():
    parser = argparse.ArgumentParser(description="Compare one original capture with one native capture.")
    parser.add_argument("old")
    parser.add_argument("new")
    parser.add_argument("--box", help="x0,y0,x1,y1 in points")
    parser.add_argument("--zoom", type=int, default=1)
    parser.add_argument("--spans", action="store_true", help="print ink rows, ink columns and the ink amount of both crops")
    parser.add_argument("--threshold", type=int, default=DEFAULT_THRESHOLD)
    parser.add_argument("--out", help="PNG that shows the original and the native crop together")
    options = parser.parse_args()
    old, new = Image.open(options.old).convert("RGB"), Image.open(options.new).convert("RGB")
    if old.size != new.size:
        sys.exit("size mismatch: %s %s" % (old.size, new.size))
    box = parse_box(options.box, old.size)
    report(old, new, box, options.threshold, options.spans)
    if options.out:
        compose(old, new, box, options.zoom, options.out)


main()
