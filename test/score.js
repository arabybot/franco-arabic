'use strict';
// Share of words that come out right, and a floor for each set so that a change cannot make it worse unnoticed.
// Letters are compared after folding hamza forms, ya / alef maksura and ta marbuta / ha, which people type loosely.
const franco = require('..'), fs = require('fs'), path = require('path');
const fold = s => s.replace(/[\u064b-\u0652\u0640]/g, '').replace(/[أإآٱ]/g, 'ا').replace(/ى/g, 'ي').replace(/ة/g, 'ه').replace(/[ؤئ]/g, 'ء').replace(/[^\u0621-\u064a ]/g, ' ').replace(/ +/g, ' ').trim();
let failed = false;
for (const [file, floor] of [['egyptian.tsv', 0.97], ['lebanese.tsv', 0.90]]) {
  const rows = fs.readFileSync(path.join(__dirname, file), 'utf8').trim().split('\n').map(l => l.split('\t'));
  let right = 0, total = 0, whole = 0;
  for (const [from, to] of rows) {
    const h = fold(franco.convert(from)).split(' '), r = fold(to).split(' '), L = Array.from({ length: h.length + 1 }, () => Array(r.length + 1).fill(0));
    for (let i = 0; i < h.length; i++) for (let j = 0; j < r.length; j++) L[i + 1][j + 1] = h[i] === r[j] ? L[i][j] + 1 : Math.max(L[i][j + 1], L[i + 1][j]);
    const n = Math.max(h.length, r.length), m = L[h.length][r.length];
    right += m; total += n; if (m === n) { whole++; }
  }
  console.log(`${file}: ${right} of ${total} words right (${(100 * right / total).toFixed(1)}%), ${whole} of ${rows.length} sentences whole`);
  if (right / total < floor) { console.error(`below the floor of ${floor * 100}%`); failed = true; }
}
const same = [['ana 3ayez a3raf el se3r', 'أنا عايز أعرف السعر'], ['law sama7t, bekam da?', 'لو سمحت، بكام ده؟'], ['shoof https://example.com/a_b w eb3at 3ala info@example.com aw @example', 'شوف https://example.com/a_b وابعت على info@example.com أو @example'], ['', '']];
for (const [a, b] of same) { if (franco.convert(a) !== b) { console.error(`${a} gave ${franco.convert(a)}, not ${b}`); failed = true; } }
process.exit(failed ? 1 : 0);
