'use strict';
// Node.js entry: the engine with its word list loaded. In a browser load franco.js, fetch words.txt and call FrancoArabic.load(text).
const franco = require('./franco.js');
franco.load(require('fs').readFileSync(require('path').join(__dirname, 'words.txt'), 'utf8').trim());
module.exports = franco;
