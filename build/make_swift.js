'use strict';
// Writes the letter rules of franco.js as Sources/FrancoArabic/Rules.swift, copies the word list beside it,
// and saves what the JavaScript engine answers as the Swift tests' expected results. Run: node build/make_swift.js
const fs = require('fs'), path = require('path'), root = path.join(__dirname, '..'), franco = require('../index.js');
const src = fs.readFileSync(path.join(root, 'franco.js'), 'utf8');
const take = name => new Function('return ' + new RegExp(`\\n  var ${name} = ([\\s\\S]*?);\\n(?=  )`).exec(src)[1])();
const table = t => Object.keys(t).map(k => `${k}=${t[k].map(([ar, cost]) => `${ar}:${cost}`).join('|')}`);
const parts = { C: table(take('C')), START: table(take('START')), END: table(take('END')), PRE: take('PRE').map(r => r.join(':')), SUF: take('SUF').map(r => r.join(':')),
  FIX: Object.entries(take('FIX')).map(([k, v]) => `${k}=${v}`), JOIN: Object.entries(take('JOIN')).filter(([, v]) => v).map(([k]) => k) };
fs.writeFileSync(path.join(root, 'Sources/FrancoArabic/Rules.swift'),
  '// Written by build/make_swift.js from franco.js. Change the rules there.\n' +
  Object.entries(parts).map(([k, v]) => `let rules${k} = #"""\n${v.join('\n')}\n"""#\n`).join('\n'));
fs.copyFileSync(path.join(root, 'words.txt'), path.join(root, 'Sources/FrancoArabic/words.txt'));

const rows = f => fs.readFileSync(path.join(root, 'test', f), 'utf8').trim().split('\n').map(l => l.split('\t')[0]);
const extra = ['', ' ', '-', "'", 'el-7amdullah', 'e7na fel beit', 'w el walad, w ana; w enta?', 'l beit', 'el', 'w', 'b el 3arabi', 'le el nas', 'sh3b shams eshshams', 'École déjà vu', 'ḥabībī ṣabāḥ',
  'constructor toString valueOf', 'مرحبا ezayak 😀 tamam', 'shoof https://example.com/a_b w eb3at 3ala info@example.com aw @example #3orood', 'www.example.com', 'ana 3 el sa3a', 'aaaaaah ya rabbbb', "7'aled we 6'aher 9'ohr", '3al bab', 'Zxqvk brghtm',
  'maktabty el gdeeda', 'madrasat el banat', 'www. @ # a@b', 'line one\nw el line el tany\t2026', '$hokran', 'x', '7', "el'arabeya", 'K'];
const cases = [...rows('egyptian.tsv'), ...rows('lebanese.tsv'), ...extra].map((from, i, all) => {
  const deep = i % 6 === 0 || i >= all.length - extra.length;
  return { in: from, out: franco.convert(from), ...(deep ? { options: franco.parse(from).filter(p => p.options).map(p => p.options.map(o => [o.text, o.known ? 1 : 0, +o.score.toFixed(6)])) } : {}) };
});
fs.writeFileSync(path.join(root, 'Tests/FrancoArabicTests/cases.json'), '[\n' + cases.map(c => JSON.stringify(c)).join(',\n') + '\n]\n');
console.log(Object.entries(parts).map(([k, v]) => `${k} ${v.length}`).join(', ') + `, ${cases.length} cases`);
