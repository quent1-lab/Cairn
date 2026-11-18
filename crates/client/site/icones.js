// Icônes pixel 8×8 (un caractère par pixel), rendues en SVG à la couleur du texte.
// Usage : <span class="ico" data-ico="cairn"></span>.
const ICONES = {
  cairn: ["...##...", "..####..", "........", ".######.", "........", "########", "########", "........"],
  oeil: ["........", "..####..", ".#....#.", "#..##..#", "#..##..#", ".#....#.", "..####..", "........"],
  livre: ["........", ".##.##..", "#..#..#.", "#..#..#.", "#..#..#.", "#..#..#.", ".##.##..", "........"],
};
for (const el of document.querySelectorAll("[data-ico]")) {
  const g = ICONES[el.dataset.ico];
  if (!g) continue;
  let r = "";
  g.forEach((l, y) => [...l].forEach((c, x) => { if (c === "#") r += `<rect x="${x}" y="${y}" width="1" height="1"/>`; }));
  el.innerHTML = `<svg viewBox="0 0 8 8" width="16" height="16" fill="currentColor" shape-rendering="crispEdges" aria-hidden="true">${r}</svg>`;
}
