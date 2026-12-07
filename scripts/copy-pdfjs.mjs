import { cpSync, existsSync, mkdirSync, copyFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const source = join(root, "node_modules", "pdfjs-dist");
const target = join(root, "public", "pdfjs");

if (!existsSync(source)) {
  console.error("pdfjs-dist is not installed. Run npm install first.");
  process.exit(1);
}

mkdirSync(target, { recursive: true });
for (const dir of ["cmaps", "standard_fonts", "wasm"]) {
  const from = join(source, dir);
  if (existsSync(from)) {
    cpSync(from, join(target, dir), { recursive: true });
  }
}

for (const file of ["LICENSE"]) {
  const from = join(source, file);
  if (existsSync(from)) {
    copyFileSync(from, join(target, file));
  }
}

console.log("PDF.js runtime assets copied to public/pdfjs");
