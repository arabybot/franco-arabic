# franco-arabic

Turns Franco Arabic (Arabizi, Arabish, the Arabic chat alphabet) into Arabic script. It works offline and has no dependencies.

| Franco | Arabic |
| --- | --- |
| ana 3ayez a3raf el se3r | أنا عايز أعرف السعر |
| wa7ashtny awy ya 7abibi | وحشتني أوي يا حبيبي |
| momken 2a3raf el order hayewsal emta? | ممكن أعرف الأوردر هيوصل امتى؟ |
| shlonak shu a5barak | شلونك شو أخبارك |

Try it on your own sentences in the browser: [Franco to Arabic converter](https://arabybot.com/tools/franco-to-arabic?lang=en) ([بالعربية](https://arabybot.com/tools/franco-to-arabic)). It runs the same engine.

- Egyptian Arabic first, with Gulf, Levantine and formal words.
- Gives every word's other possible spellings, and says which words are guesses.
- Leaves links, e-mail addresses, numbers and text that is already Arabic as they are.

## Use it

```sh
cargo add franco-arabic --git https://github.com/arabybot/franco-arabic
```

```rust
assert_eq!(franco_arabic::convert("ana fel matar"), "أنا في المطار");

// Every word with its other spellings, best first
let pieces = franco_arabic::parse("fel matar");
assert_eq!(pieces[0].options[0].text, "في المطار");   // at the airport
assert_eq!(pieces[0].options[1].text, "في المطر");    // in the rain
```

`parse` returns the text in pieces. A piece that is a word has `source`, `text` (the best spelling) and `options`. A piece that is a space, a number or a link has no options. `known: false` marks a word that is not in the list and was spelled from its letters.

The first call reads the word list of 36,000 words, which is part of the crate (456 KB). Call `franco_arabic::shared()` early if the first text has to be fast.

## Command line

```sh
cargo install --git https://github.com/arabybot/franco-arabic franco-arabic
franco-arabic "ezayak 3amel eh"
franco-arabic --options "fel matar"
franco-arabic < chat.txt
```

## How it works

Franco leaves short vowels in or out as the writer likes, and one Latin letter can stand for two or three Arabic ones: `t` is ت or ط, `h` is ه or ح, `2` is ء or ق. For each word the engine walks through the letters, keeps the Arabic spellings that begin some word in the list, and scores them by how usual the letter choice is and how common the word is. Prefixes and suffixes (`el`, `w`, `b`, `ha`, `-ak`, `-ny`, `-sh` …) are tried on top. A word with no match is spelled letter by letter, guided by which letters follow each other in Arabic.

## How good it is

Letters that people type loosely (أ/ا, ى/ي, ة/ه) count as the same.

| Set | Words right |
| --- | --- |
| 99 everyday Egyptian sentences, written by us and used to tune the rules | 97.6% |
| 233 Lebanese sentences from [a public set](https://huggingface.co/datasets/akhanafer/arabic-to-arabizi), never used for tuning, mostly written without vowels | 90.4% |

Weak points: rare names, Moroccan, Algerian and Tunisian Darija, and text that is half English. [Issues](https://github.com/arabybot/franco-arabic/issues) with a sentence and what it should have been are welcome.

The same engine exists [in JavaScript and Swift](https://github.com/arabybot/franco-arabic). The tests compare the answers of this crate with the JavaScript ones, second choices and scores included. For the other direction, how an Arabic name is spelled in Latin letters on a passport, see [Arabic names in English](https://arabybot.com/tools/arabic-name-in-english?lang=en).

## Licence

The code is under the MIT licence. `src/words.txt` is under CC BY-SA 4.0, because it contains the Arabic list of [FrequencyWords](https://github.com/hermitdave/FrequencyWords) by Hermit Dave. See the NOTICE file. No customer messages were used.

Made by [ArabyBot](https://arabybot.com?lang=en), the Arabic messaging platform for WhatsApp, Instagram and TikTok.
