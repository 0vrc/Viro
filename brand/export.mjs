// Generates every icon and installer image from the SVG files in this folder.
// Run `npm run brand` after changing a drawing.
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { inflateSync } from "node:zlib";

const root = join(import.meta.dirname, "..");
const icons = join(root, "src-tauri", "icons");
const installer = join(root, "src-tauri", "windows");
const work = mkdtempSync(join(tmpdir(), "viro-brand-"));

// The colour at the top and at the bottom of an area.
const VIOLET = [[46, 24, 104], [15, 3, 35]];
const WHITE = [[255, 255, 255], [255, 255, 255]];

function render(svg, sizes) {
  const out = mkdtempSync(join(work, "png-"));
  const cli = join(root, "node_modules", "@tauri-apps", "cli", "tauri.js");
  execFileSync(
    process.execPath,
    [cli, "icon", join(import.meta.dirname, svg), "-o", out, "-p", sizes.join(",")],
    { stdio: "pipe" },
  );
  return new Map(sizes.map((size) => [size, readFileSync(join(out, `${size}x${size}.png`))]));
}

function writeIco(path, images) {
  const header = Buffer.alloc(6 + 16 * images.length);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(images.length, 4);
  let offset = header.length;
  images.forEach(([size, png], index) => {
    const entry = 6 + 16 * index;
    header.writeUInt8(size % 256, entry);
    header.writeUInt8(size % 256, entry + 1);
    header.writeUInt16LE(1, entry + 4);
    header.writeUInt16LE(32, entry + 6);
    header.writeUInt32LE(png.length, entry + 8);
    header.writeUInt32LE(offset, entry + 12);
    offset += png.length;
  });
  writeFileSync(path, Buffer.concat([header, ...images.map(([, png]) => png)]));
}

function decodePng(png) {
  const width = png.readUInt32BE(16);
  const height = png.readUInt32BE(20);
  if (png[24] !== 8 || png[25] !== 6 || png[28] !== 0) {
    throw new Error("expected an 8-bit RGBA PNG without interlacing");
  }
  const parts = [];
  for (let at = 8; at < png.length; ) {
    const length = png.readUInt32BE(at);
    if (png.toString("latin1", at + 4, at + 8) === "IDAT") {
      parts.push(png.subarray(at + 8, at + 8 + length));
    }
    at += length + 12;
  }
  const raw = inflateSync(Buffer.concat(parts));
  const stride = width * 4;
  const pixels = Buffer.alloc(stride * height);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (stride + 1)];
    for (let x = 0; x < stride; x++) {
      const left = x >= 4 ? pixels[y * stride + x - 4] : 0;
      const up = y > 0 ? pixels[(y - 1) * stride + x] : 0;
      const corner = x >= 4 && y > 0 ? pixels[(y - 1) * stride + x - 4] : 0;
      const guess = [0, left, up, (left + up) >> 1, paeth(left, up, corner)][filter];
      pixels[y * stride + x] = raw[y * (stride + 1) + 1 + x] + guess;
    }
  }
  return { width, height, pixels };
}

function paeth(a, b, c) {
  const [pa, pb, pc] = [b - c, a - c, a + b - 2 * c].map(Math.abs);
  return pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
}

/** Writes a 24-bit BMP, the only format both installer tools accept. */
function writeBmp(path, { width, height, background, panel, mark, x, y }) {
  const stride = Math.ceil((width * 3) / 4) * 4;
  const bmp = Buffer.alloc(54 + stride * height);
  bmp.write("BM");
  bmp.writeUInt32LE(bmp.length, 2);
  bmp.writeUInt32LE(54, 10);
  bmp.writeUInt32LE(40, 14);
  bmp.writeInt32LE(width, 18);
  bmp.writeInt32LE(height, 22);
  bmp.writeUInt16LE(1, 26);
  bmp.writeUInt16LE(24, 28);
  for (let row = 0; row < height; row++) {
    const fade = ([top, bottom]) => top.map((from, i) => Math.round(from + ((bottom[i] - from) * row) / height));
    for (let column = 0; column < width; column++) {
      let color = fade(panel && column < panel.width ? panel.color : background);
      const [mx, my] = [column - x, row - y];
      if (mx >= 0 && my >= 0 && mx < mark.width && my < mark.height) {
        const at = (my * mark.width + mx) * 4;
        const alpha = mark.pixels[at + 3] / 255;
        color = color.map((base, i) => Math.round(base + (mark.pixels[at + i] - base) * alpha));
      }
      const at = 54 + (height - 1 - row) * stride + column * 3;
      bmp.set([color[2], color[1], color[0]], at);
    }
  }
  writeFileSync(path, bmp);
}

try {
  mkdirSync(icons, { recursive: true });
  const small = render("icon-small.svg", [16, 24, 32]);
  const large = render("icon.svg", [48, 64, 80, 128, 256, 512]);
  writeIco(join(icons, "icon.ico"), [
    ...small,
    ...[48, 64, 256].map((size) => [size, large.get(size)]),
  ]);
  writeFileSync(join(icons, "32x32.png"), small.get(32));
  writeFileSync(join(icons, "128x128.png"), large.get(128));
  writeFileSync(join(icons, "128x128@2x.png"), large.get(256));
  writeFileSync(join(icons, "icon.png"), large.get(512));
  writeFileSync(join(import.meta.dirname, "github-avatar.png"), large.get(512));

  const mark = decodePng(large.get(80));
  const smallMark = decodePng(small.get(32));
  writeBmp(join(installer, "nsis-sidebar.bmp"), {
    width: 164, height: 314, background: VIOLET, mark, x: 42, y: 117,
  });
  writeBmp(join(installer, "nsis-header.bmp"), {
    width: 150, height: 57, background: WHITE, mark: smallMark, x: 106, y: 12,
  });
  writeBmp(join(installer, "msi-dialog.bmp"), {
    width: 493, height: 312, background: WHITE, panel: { width: 164, color: VIOLET }, mark, x: 42, y: 116,
  });
  writeBmp(join(installer, "msi-banner.bmp"), {
    width: 493, height: 58, background: WHITE, mark: smallMark, x: 448, y: 13,
  });
} finally {
  rmSync(work, { recursive: true, force: true });
}
