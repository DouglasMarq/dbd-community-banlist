import fs from "node:fs";

const file = process.argv[2];
const data = JSON.parse(fs.readFileSync(file, "utf8"));
const html = data.parse.text["*"];

const names = new Set();
const re = /<a[^>]+href="\/wiki\/([^"#]+)"[^>]*title="([^"]+)"[^>]*>/g;
let m;
while ((m = re.exec(html)) !== null) {
  const title = m[2];
  if (/dead by daylight|chapter|dlc|wiki/i.test(title)) continue;
  names.add(title);
}
console.log([...names].sort().join("\n"));
