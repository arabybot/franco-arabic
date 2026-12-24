#!/usr/bin/env node
'use strict';
// franco-arabic "ana 3ayez a3raf el se3r"   or   cat chat.txt | franco-arabic      --options shows every word's other spellings
const franco = require('./index.js');
const args = process.argv.slice(2), all = args.includes('--options'), text = args.filter(a => a !== '--options').join(' ');
if (args.includes('--help') || args.includes('-h')) {
  console.log('franco-arabic [--options] "text in Franco Arabic"\ncat file.txt | franco-arabic [--options]');
  process.exit(0);
}
function show(t) {
  if (!all) { return franco.convert(t); }
  return franco.parse(t).filter(p => p.options).map(p => p.source + '\t' + p.options.map(o => o.text + (o.known ? '' : ' (guess)')).join(' | ')).join('\n');
}
if (text) { console.log(show(text)); }
else {
  let s = '';
  process.stdin.setEncoding('utf8').on('data', d => { s += d; }).on('end', () => { process.stdout.write(show(s) + (s.endsWith('\n') && !all ? '' : '\n')); });
}
