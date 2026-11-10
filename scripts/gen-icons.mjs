// Renders tray-state icons and the 1024px app icon source from inline SVG.
// Usage: npm run icons   (then `npx tauri icon app-icon.png` for bundle icons)
import { Resvg } from "@resvg/resvg-js";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const trayDir = join(root, "src-tauri", "icons", "tray");
mkdirSync(trayDir, { recursive: true });

const DOT = { green: "#22C55E", yellow: "#F59E0B" };

function cup({ on, fg, dot }) {
  const body = "M5 12H21V18.5A6.5 6.5 0 0 1 14.5 25H11.5A6.5 6.5 0 0 1 5 18.5Z";
  const handle = "M21 14H23A3 3 0 0 1 23 20H21";
  const steam = on
    ? `<path d="M10 3.5C8.8 5 11.2 6.5 10 8M15 3.5C13.8 5 16.2 6.5 15 8" fill="none" stroke="${fg}" stroke-width="1.9" stroke-linecap="round"/>`
    : "";
  const mask = dot
    ? `<mask id="m"><rect width="32" height="32" fill="#fff"/><circle cx="26" cy="26" r="6.6" fill="#000"/></mask>`
    : "";
  const badge = dot ? `<circle cx="26" cy="26" r="4.8" fill="${DOT[dot]}"/>` : "";
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32">
  <defs>${mask}</defs>
  <g ${dot ? 'mask="url(#m)"' : ""}>
    <path d="${body}" fill="${on ? fg : "none"}" stroke="${fg}" stroke-width="2.2" stroke-linejoin="round"/>
    <path d="${handle}" fill="none" stroke="${fg}" stroke-width="2.2" stroke-linecap="round"/>
    ${steam}
  </g>
  ${badge}
</svg>`;
}

function render(svg, size) {
  return new Resvg(svg, { fitTo: { mode: "width", value: size } }).render().asPng();
}

let count = 0;
for (const state of ["off", "on"]) {
  for (const fg of ["black", "white"]) {
    for (const dot of ["none", "green", "yellow"]) {
      const svg = cup({ on: state === "on", fg: fg === "black" ? "#000" : "#fff", dot: dot === "none" ? null : dot });
      for (const [suffix, size] of [["win", 32], ["mac", 64]]) {
        writeFileSync(join(trayDir, `${state}-${fg}-${dot}-${suffix}.png`), render(svg, size));
        count++;
      }
    }
  }
}

const appIcon = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#4A3428"/>
      <stop offset="1" stop-color="#1E140F"/>
    </linearGradient>
  </defs>
  <rect x="100" y="100" width="824" height="824" rx="186" fill="url(#bg)"/>
  <g transform="translate(200 212) scale(17.5)">
    <path d="M5 12H21V18.5A6.5 6.5 0 0 1 14.5 25H11.5A6.5 6.5 0 0 1 5 18.5Z" fill="#F3E3CF"/>
    <path d="M21 14H23A3 3 0 0 1 23 20H21" fill="none" stroke="#F3E3CF" stroke-width="2.2" stroke-linecap="round"/>
    <path d="M10 3.5C8.8 5 11.2 6.5 10 8M15 3.5C13.8 5 16.2 6.5 15 8" fill="none" stroke="#F3E3CF" stroke-width="1.9" stroke-linecap="round" opacity="0.85"/>
    <circle cx="26" cy="26" r="6.2" fill="#2A1C15"/>
    <circle cx="26" cy="26" r="4.6" fill="#22C55E"/>
  </g>
</svg>`;
writeFileSync(join(root, "app-icon.png"), render(appIcon, 1024));

console.log(`Wrote ${count} tray icons and app-icon.png`);
