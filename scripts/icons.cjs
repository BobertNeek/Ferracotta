// Optional source-art workflow for the terminal icon. The Cargo build uses the
// checked-in ICOs. For the Studio icon, edit art/studio.png and run
// `python scripts/pack_studio_icon.py`.
// npm install --no-save --no-package-lock @resvg/resvg-js@2.6.2
// node scripts/icons.cjs
const fs = require("node:fs");
const { Resvg } = require("@resvg/resvg-js");

const sizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256];
function raster(svg, width) {
  return new Resvg(svg, { fitTo: { mode: "width", value: width }, font: { loadSystemFonts: false } }).render().asPng();
}

fs.mkdirSync("crates/ferracotta/icons", { recursive: true });
for (const name of ["terminal"]) {
  const source = fs.readFileSync("art/" + name + ".svg");
  const small = fs.readFileSync("art/" + name + "-small.svg");
  const header = Buffer.alloc(6 + 16 * sizes.length);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(sizes.length, 4);
  let offset = header.length;
  const images = sizes.map((width, i) => {
    const image = raster(width <= 20 ? small : source, width);
    const entry = 6 + 16 * i;
    header[entry] = header[entry + 1] = width % 256;
    header.writeUInt16LE(1, entry + 4);
    header.writeUInt16LE(32, entry + 6);
    header.writeUInt32LE(image.length, entry + 8);
    header.writeUInt32LE(offset, entry + 12);
    offset += image.length;
    return image;
  });
  fs.writeFileSync("crates/ferracotta/icons/" + name + ".ico", Buffer.concat([header, ...images]));
}
