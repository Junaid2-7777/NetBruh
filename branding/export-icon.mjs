// Developer-only packaging. Rust builds consume the two checked-in resources.
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import { writeFile } from "node:fs/promises";

const sharp = createRequire(new URL("../target/icons/", import.meta.url))("sharp");
const file = name => new URL(name, import.meta.url);

// Reduce the palette before lossless RGBA encoding. Shell icons must retain
// smooth alpha at 100%, 125%, 150%, 200% and larger desktop scales.
async function frame(name, size) {
  const png = await sharp(fileURLToPath(file(name)))
    .resize(size, size, { kernel: "lanczos3" })
    .png({ palette: true, quality: size <= 48 ? 88 : 62, dither: 0, effort: 9 })
    .toBuffer();
  return sharp(png).ensureAlpha().png({ palette: false, compressionLevel: 9 }).toBuffer();
}

// Let Windows load the common small sizes directly without starting a PNG
// decoder in the resident tray process. ICO stores BGRA rows bottom-up, then
// a DWORD-aligned 1-bit transparency mask for non-alpha icon consumers.
async function iconDib(png, size) {
  const rgba = await sharp(png).ensureAlpha().raw().toBuffer();
  const mask = 40 + rgba.length;
  const stride = Math.ceil(size / 32) * 4;
  const dib = Buffer.alloc(mask + stride * size);
  dib.writeUInt32LE(40);
  dib.writeInt32LE(size, 4);
  dib.writeInt32LE(size * 2, 8);
  dib.writeUInt16LE(1, 12);
  dib.writeUInt16LE(32, 14);
  dib.writeUInt32LE(rgba.length, 20);
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const i = 4 * ((size - 1 - y) * size + x);
      const p = 40 + 4 * (y * size + x);
      dib[p] = rgba[i + 2];
      dib[p + 1] = rgba[i + 1];
      dib[p + 2] = rgba[i];
      dib[p + 3] = rgba[i + 3];
      if (!dib[p + 3]) dib[mask + stride * y + (x >> 3)] |= 128 >> (x & 7);
    }
  }
  return dib;
}

// The next run byte usually repeats one of a few values after each
// palette index. Give the top 15 a four-bit code. Code 15 consumes a
// literal byte from the tail. The decoder can stream directly into GDI.
function packRuns(runs) {
  const frequency = Array.from({ length: 32 }, () => new Uint32Array(256));
  let previous = 0;
  for (const byte of runs) {
    frequency[previous & 31][byte]++;
    previous = byte;
  }
  const dictionary = frequency.map(count => Array.from(count.keys())
    .sort((a, b) => count[b] - count[a] || a - b).slice(0, 15));
  const header = Buffer.alloc(4);
  header.writeUInt32LE(runs.length);
  const codes = Buffer.alloc(Math.ceil(runs.length / 2));
  const extra = [];
  previous = 0;
  for (const [i, byte] of runs.entries()) {
    const rank = dictionary[previous & 31].indexOf(byte);
    codes[i >> 1] |= (rank < 0 ? 15 : rank) << ((i & 1) * 4);
    if (rank < 0) extra.push(byte);
    previous = byte;
  }
  return Buffer.concat([header, Buffer.from(dictionary.flat()), codes, Buffer.from(extra)]);
}

// One fixed-size, 64-entry BGRA palette and compact runs for the in-app
// portrait. Each byte stores a palette index in six bits and length minus
// one in two. Runs of 4..259 pixels use one more byte for length minus four.
async function portraitRuns(png) {
  const rgba = await sharp(png).ensureAlpha().raw().toBuffer();
  const palette = Buffer.alloc(64 * 4);
  const colors = new Map();
  const runs = [];
  for (let i = 0; i < rgba.length;) {
    const color = rgba.readUInt32LE(i);
    if (!colors.has(color)) {
      const next = colors.size;
      if (next >= 64) throw new Error("Portrait exceeds the 64-color palette");
      colors.set(color, next);
      palette.set([rgba[i + 2], rgba[i + 1], rgba[i], rgba[i + 3]], next * 4);
    }
    let end = i + 4;
    while (end < rgba.length && end - i < 259 * 4 && rgba.readUInt32LE(end) === color) end += 4;
    const length = (end - i) / 4;
    runs.push(colors.get(color) | (Math.min(length - 1, 3) << 6));
    if (length >= 4) runs.push(length - 4);
    i = end;
  }
  return Buffer.concat([palette, packRuns(runs)]);
}

const sizes = [16, 20, 24, 28, 32, 40, 48, 64, 96, 128, 256];
const header = Buffer.alloc(6 + 16 * sizes.length);
header.writeUInt16LE(1, 2); // ICO
header.writeUInt16LE(sizes.length, 4);
const images = [header];
let offset = header.length;
for (const [index, size] of sizes.entries()) {
  const png = await frame("NetBruh-compact.png", size);
  const frameData = size <= 48 ? await iconDib(png, size) : png;
  const position = 6 + index * 16;
  header[position] = header[position + 1] = size % 256;
  header.writeUInt16LE(1, position + 4);
  header.writeUInt16LE(32, position + 6);
  header.writeUInt32LE(frameData.length, position + 8);
  header.writeUInt32LE(offset, position + 12);
  offset += frameData.length;
  images.push(frameData);
}
const portrait = await frame("NetBruh-portrait.png", 480);
await writeFile(file("../assets/NetBruh.ico"), Buffer.concat(images));
await writeFile(file("../assets/portrait.png"), portrait);
const runs = await portraitRuns(portrait);
await writeFile(file("../assets/portrait.rle"), runs);
console.log("Windows icon", offset, "bytes | in-app portrait", runs.length, "bytes");
