// The icons page's search finds what the kit's icon::search finds, in the same order.
// node site/scripts/check-search.js (the cases come from the kit: cargo test -p benthic
// --test icon_search -- --ignored write_the_site_index).
const fs = require("fs");
const path = require("path");
const { searchIcons } = require("../icons/search.js");

const dir = path.join(__dirname, "../icons");
const all = JSON.parse(fs.readFileSync(path.join(dir, "index.json"), "utf8"));
const cases = JSON.parse(fs.readFileSync(path.join(dir, "search-cases.json"), "utf8"));
let wrong = 0;
for (const c of cases) {
  const got = searchIcons(all, c.query).map((i) => i.name);
  if (JSON.stringify(got) !== JSON.stringify(c.found)) {
    wrong++;
    console.log(`"${c.query}": the kit finds ${JSON.stringify(c.found)}, the page ${JSON.stringify(got)}`);
  }
}
if (wrong) process.exit(1);
console.log(`The page finds what the kit finds (${cases.length} searches, ${all.length} icons).`);
