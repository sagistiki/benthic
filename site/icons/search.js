// The icons page's search, ranked as the kit's `icon::search` ranks: the exact name, then an
// exact word, then a name that starts with what was typed, then any part of a name or a word;
// ties in the kit's own order. Checked against the kit by site/scripts/check-search.js.
function searchIcons(all, query) {
  const q = query.trim().toLowerCase();
  if (!q) return [];
  const hits = [];
  all.forEach((icon, i) => {
    let rank = -1;
    if (icon.name === q) rank = 0;
    else if (icon.words.includes(q)) rank = 1;
    else if (icon.name.startsWith(q)) rank = 2;
    else if (icon.name.includes(q) || icon.words.some((w) => w.includes(q))) rank = 3;
    if (rank >= 0) hits.push([rank, i, icon]);
  });
  hits.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  return hits.map((h) => h[2]);
}

if (typeof module !== "undefined") module.exports = { searchIcons };
