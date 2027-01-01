import math
import os
import struct
import zlib

OUT_DIR = os.path.join(os.path.dirname(__file__), "..", "src-tauri", "icons")
os.makedirs(OUT_DIR, exist_ok=True)


def render_rgba(size: int) -> bytes:
    buf = bytearray(size * size * 4)
    cx = (size - 1) / 2.0
    cy = (size - 1) / 2.0
    r_bg = size * 0.48
    r_corner = size * 0.24
    r_outer = size * 0.29
    r_inner = size * 0.24
    ix = cx + size * 0.11
    iy = cy - size * 0.06
    sx = cx + size * 0.15
    sy = cy - size * 0.13
    sr = size * 0.065

    for y in range(size):
        for x in range(size):
            dx = abs(x - cx) - (r_bg - r_corner)
            dy = abs(y - cy) - (r_bg - r_corner)
            dist_rect = math.hypot(max(dx, 0.0), max(dy, 0.0)) + min(max(dx, dy), 0.0) - r_corner
            if dist_rect > 0.7:
                continue

            alpha_bg = max(0.0, min(1.0, 0.7 - dist_rect))
            col = [20.0, 17.0, 16.0]

            if dist_rect > -max(1.2, size * 0.03):
                col = [253.0 * 0.45 + col[0] * 0.55, 230.0 * 0.45 + col[1] * 0.55, 138.0 * 0.45 + col[2] * 0.55]

            d_out = math.hypot(x - cx, y - cy) - r_outer
            d_in = math.hypot(x - ix, y - iy) - r_inner
            d_moon = max(d_out, -d_in)
            if d_moon < 0.7:
                a = max(0.0, min(1.0, 0.7 - d_moon))
                col = [col[0] * (1 - a) + 253.0 * a, col[1] * (1 - a) + 230.0 * a, col[2] * (1 - a) + 138.0 * a]

            d_star = math.hypot(x - sx, y - sy) - sr
            if d_star < 0.7:
                a = max(0.0, min(1.0, 0.7 - d_star))
                col = [col[0] * (1 - a) + 94.0 * a, col[1] * (1 - a) + 234.0 * a, col[2] * (1 - a) + 212.0 * a]

            idx = (y * size + x) * 4
            buf[idx] = int(round(max(0, min(255, col[0]))))
            buf[idx + 1] = int(round(max(0, min(255, col[1]))))
            buf[idx + 2] = int(round(max(0, min(255, col[2]))))
            buf[idx + 3] = int(round(alpha_bg * 255))
    return bytes(buf)


def png_chunk(chunk_type: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(chunk_type + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + chunk_type + data + struct.pack(">I", crc)


def encode_png(size: int, rgba: bytes) -> bytes:
    raw = bytearray()
    stride = size * 4
    for y in range(size):
        raw.append(0)
        raw.extend(rgba[y * stride : (y + 1) * stride])
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", ihdr) + png_chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + png_chunk(b"IEND", b"")


def write_png(name: str, size: int) -> bytes:
    data = encode_png(size, render_rgba(size))
    with open(os.path.join(OUT_DIR, name), "wb") as f:
        f.write(data)
    return data


def write_ico(name: str, entries: list[tuple[int, bytes]]) -> None:
    header = struct.pack("<HHH", 0, 1, len(entries))
    offset = 6 + 16 * len(entries)
    dirs = bytearray()
    payload = bytearray()
    for size, png in entries:
        dim = 0 if size >= 256 else size
        dirs.extend(struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(png), offset))
        payload.extend(png)
        offset += len(png)
    with open(os.path.join(OUT_DIR, name), "wb") as f:
        f.write(header + bytes(dirs) + bytes(payload))


if __name__ == "__main__":
    p32 = write_png("32x32.png", 32)
    p128 = write_png("128x128.png", 128)
    p256 = write_png("128x128@2x.png", 256)
    with open(os.path.join(OUT_DIR, "icon.png"), "wb") as f:
        f.write(p256)
    write_ico("icon.ico", [(32, p32), (128, p128), (256, p256)])
    print("Generated icons in", OUT_DIR)
