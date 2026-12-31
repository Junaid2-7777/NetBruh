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

const sizes = [16, 20, 24, 28, 32, 40, 48, 64, 96, 128, 256];
const header = Buffer.alloc(6 + 16 * sizes.length);
header.writeUInt16LE(1, 2); // ICO
header.writeUInt16LE(sizes.length, 4);
const images = [header];
let offset = header.length;
for (const [index, size] of sizes.entries()) {
  const png = await frame("NetBruh-compact.png", size);
  const position = 6 + index * 16;
  header[position] = header[position + 1] = size % 256;
  header.writeUInt16LE(1, position + 4);
  header.writeUInt16LE(32, position + 6);
  header.writeUInt32LE(png.length, position + 8);
  header.writeUInt32LE(offset, position + 12);
  offset += png.length;
  images.push(png);
}
const portrait = await frame("NetBruh-portrait.png", 480);
await writeFile(file("../assets/NetBruh.ico"), Buffer.concat(images));
await writeFile(file("../assets/portrait.png"), portrait);
console.log("Windows icon", offset, "bytes | in-app portrait", portrait.length, "bytes");
