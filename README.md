# franco-arabic

Turns Franco Arabic (Arabizi, Arabish, the Arabic chat alphabet) into Arabic script.

```
ana 3ayez a3raf el se3r            أنا عايز أعرف السعر
wa7ashtny awy ya 7abibi            وحشتني أوي يا حبيبي
momken 2a3raf el order hayewsal emta?   ممكن أعرف الأوردر هيوصل امتى؟
shlonak shu a5barak                شلونك شو أخبارك
```

Try it in the browser: **[Franco to Arabic converter](https://arabybot.com/tools/franco-to-arabic?lang=en)** ([بالعربية](https://arabybot.com/tools/franco-to-arabic)).

- One JavaScript file, no dependencies, works offline in the browser and in Node.js.
- Egyptian Arabic first, with Gulf, Levantine and formal words.
- Gives every word's other possible spellings, and says which words are guesses.
- 36,000 words, 126 KB gzipped. About a millisecond per sentence.

## Use it

```sh
npx github:arabybot/franco-arabic "ezayak 3amel eh"
cat chat.txt | npx github:arabybot/franco-arabic
```

On Linux it is also [in the Snap Store](https://snapcraft.io/franco-arabic), with nothing else to install:

```sh
sudo snap install franco-arabic
franco-arabic "ezayak 3amel eh"
```

```js
const franco = require('@arabybot/franco-arabic');   // npm install @arabybot/franco-arabic

franco.convert('ana fel matar');        // 'أنا في المطار'
franco.parse('fel matar')[0].options;   // [{ text: 'في المطار', known: true, … }, { text: 'في المطر', … }, …]
```

In a page:

```html
<script src="franco.js"></script>
<script>
  fetch('words.txt').then(r => r.text()).then(words => {
    FrancoArabic.load(words.trim());
    document.body.append(FrancoArabic.convert('sba7 el 5er'));
  });
</script>
```

In Rust ([documentation](rust/README.md)):

```sh
cargo add franco-arabic --git https://github.com/arabybot/franco-arabic
```

```rust
let arabic = franco_arabic::convert("ana fel matar");   // أنا في المطار
```

In an iOS or macOS app, or Swift on Linux, add `https://github.com/arabybot/franco-arabic` as a package (1.1.0 or later):

```swift
import FrancoArabic

FrancoArabic.shared.convert("ana fel matar")            // أنا في المطار
FrancoArabic.shared.spellings(of: "matar").map(\.text)  // best first
```

`parse()` returns the text in pieces. A piece that is a word has `source`, `text` (the best spelling) and `options`; a piece that is a space, a number or a link has `options: null`. `known: false` marks a word that is not in the list and was spelled from its letters.

## How it works

Franco leaves short vowels in or out as the writer likes, and one Latin letter can stand for two or three Arabic ones (`t` is ت or ط, `h` is ه or ح, `2` is ء or ق). For each word the engine walks through the letters, keeps the Arabic spellings that begin some word in the list, and scores them by how usual the letter choice is and how common the word is. Prefixes and suffixes (`el`, `w`, `b`, `ha`, `-ak`, `-ny`, `-sh` …) are tried on top. A word with no match is spelled letter by letter, guided by which letters follow each other in Arabic.

## How good it is

`npm test` prints the figures below. Letters that people type loosely (أ/ا, ى/ي, ة/ه) count as the same.

| Set | Words right |
| --- | --- |
| 99 everyday Egyptian sentences, written by us and used to tune the rules | 97.6% |
| 233 Lebanese sentences from [a public set](https://huggingface.co/datasets/akhanafer/arabic-to-arabizi), never used for tuning, mostly written without vowels | 90.4% |

Weak points: rare names, Moroccan, Algerian and Tunisian Darija, and text that is half English. Issues with a sentence and what it should have been are welcome.

## Files

| File | |
| --- | --- |
| `franco.js` | the engine, for the browser and Node.js |
| `words.txt` | the word list: one word per line, the last letter is its weight |
| `index.js`, `cli.js` | Node.js entry and command line |
| `Package.swift`, `Sources/`, `Tests/` | the same engine in Swift, tested to answer exactly as the JavaScript does |
| `rust/` | the same engine as a Rust crate, tested the same way |
| `build/` | the hand-written colloquial words and the scripts that make `words.txt` and the Swift tables |
| `test/` | the two test sets and the score |

## Licence

The code is under the MIT licence. `words.txt` is under CC BY-SA 4.0, because it contains the Arabic list of [FrequencyWords](https://github.com/hermitdave/FrequencyWords) by Hermit Dave. See [NOTICE](NOTICE). No customer messages were used.

Made by [ArabyBot](https://arabybot.com?lang=en), the Arabic messaging platform for WhatsApp, Instagram and TikTok.
