'use strict';
// Writes the letter rules of ../franco.js as src/rules.rs, copies the word list, and copies what the JavaScript
// engine answers as the expected results of the tests. Run: node rust/make.js, after node build/make_swift.js
const fs = require('fs'), path = require('path'), root = path.join(__dirname, '..');
const swift = fs.readFileSync(path.join(root, 'Sources/FrancoArabic/Rules.swift'), 'utf8');
const about = { C: 'What each Latin piece can stand for: piece=Arabic:cost|…', START: 'The same at the start of a word', END: 'The same at the end of a word', PRE: 'Glued to the front of a word: Latin:Arabic:cost',
  SUF: 'Glued to the back of a word', FIX: 'Fixed spellings', JOIN: 'Small words that belong to the next one' };
const parts = [...swift.matchAll(/^let rules(\w+) = #"""\n([\s\S]*?)\n"""#$/gm)].map(([, name, text]) => `/// ${about[name]}\npub(crate) static ${name}: &str = r#"${text}"#;\n`);
if (parts.length !== 7) { throw new Error('7 tables expected, ' + parts.length + ' found'); }
fs.writeFileSync(path.join(__dirname, 'src/rules.rs'), '//! Written by make.js from the rules of franco.js. Change them there.\n\n' + parts.join('\n'));
fs.copyFileSync(path.join(root, 'words.txt'), path.join(__dirname, 'src/words.txt'));
fs.copyFileSync(path.join(root, 'Tests/FrancoArabicTests/cases.json'), path.join(__dirname, 'tests/cases.json'));
