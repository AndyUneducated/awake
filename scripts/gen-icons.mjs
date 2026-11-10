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

// macOS scales tray images to the 18pt menu bar height, so the mac variant
// crops tightly to the cup (steam included, so on/off stay the same size) and
// tucks the status dot inside that box; Windows keeps the padded 32px canvas.
const LAYOUT = {
  win: { viewBox: "0 0 32 32", dot: { cx: 26, cy: 26, r: 4.8, gap: 6.6 } },
  mac: { viewBox: "3.5 2.3 24 24", dot: { cx: 24.3, cy: 23.2, r: 3.2, gap: 4.6 } },
};

const BODY = "M5 12H21V18.5A6.5 6.5 0 0 1 14.5 25H11.5A6.5 6.5 0 0 1 5 18.5Z";
const HANDLE = "M21 14H23A3 3 0 0 1 23 20H21";
const STEAM = "M10 3.5C8.8 5 11.2 6.5 10 8M15 3.5C13.8 5 16.2 6.5 15 8";

function svg(viewBox, d, dot, content, badge) {
  const mask = dot
    ? `<mask id="m"><rect x="-8" y="-8" width="48" height="48" fill="#fff"/><circle cx="${d.cx}" cy="${d.cy}" r="${d.gap}" fill="#000"/></mask>`
    : "";
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${viewBox}">
  <defs>${mask}</defs>
  <g ${dot ? 'mask="url(#m)"' : ""}>${content}</g>
  ${dot ? badge : ""}
</svg>`;
}

// Windows: filled cup when on, coloured Teams dot, separate black/white sets.
function winCup({ on, fg, dot }) {
  const { viewBox, dot: d } = LAYOUT.win;
  const content = `
    <path d="${BODY}" fill="${on ? fg : "none"}" stroke="${fg}" stroke-width="2.2" stroke-linejoin="round"/>
    <path d="${HANDLE}" fill="none" stroke="${fg}" stroke-width="2.2" stroke-linecap="round"/>
    ${on ? `<path d="${STEAM}" fill="none" stroke="${fg}" stroke-width="1.9" stroke-linecap="round"/>` : ""}`;
  return svg(viewBox, d, dot, content, `<circle cx="${d.cx}" cy="${d.cy}" r="${d.r}" fill="${DOT[dot]}"/>`);
}

// macOS: outline-only template image (black + alpha) that the menu bar tints
// white or black to match the wallpaper. Steam = Keep Awake on; Teams is a
// solid dot when online and a hollow ring while waiting for its schedule.
function macCup({ on, dot }) {
  const { viewBox, dot: d } = LAYOUT.mac;
  const content = `
    <path d="${BODY}" fill="none" stroke="#000" stroke-width="2.2" stroke-linejoin="round"/>
    <path d="${HANDLE}" fill="none" stroke="#000" stroke-width="2.2" stroke-linecap="round"/>
    ${on ? `<path d="${STEAM}" fill="none" stroke="#000" stroke-width="1.9" stroke-linecap="round"/>` : ""}`;
  const badge = dot === "online"
    ? `<circle cx="${d.cx}" cy="${d.cy}" r="${d.r}" fill="#000"/>`
    : `<circle cx="${d.cx}" cy="${d.cy}" r="${d.r - 0.7}" fill="none" stroke="#000" stroke-width="1.4"/>`;
  return svg(viewBox, d, dot, content, badge);
}

function render(svg, size) {
  return new Resvg(svg, { fitTo: { mode: "width", value: size } }).render().asPng();
}

let count = 0;
for (const state of ["off", "on"]) {
  const on = state === "on";
  for (const fg of ["black", "white"]) {
    for (const dot of ["none", "green", "yellow"]) {
      const s = winCup({ on, fg: fg === "black" ? "#000" : "#fff", dot: dot === "none" ? null : dot });
      writeFileSync(join(trayDir, `${state}-${fg}-${dot}-win.png`), render(s, 32));
      count++;
    }
  }
  for (const dot of ["none", "online", "waiting"]) {
    writeFileSync(join(trayDir, `${state}-${dot}-mac.png`), render(macCup({ on, dot: dot === "none" ? null : dot }), 64));
    count++;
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
