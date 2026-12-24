import Foundation

/// UTF-16 units. The word list is sorted by them and every letter here is one unit.
typealias Units = [UInt16]

let al: Units = [0x627, 0x644]            // ال
let lil: Units = [0x644, 0x644]           // لل
let elly: Units = Units("اللي".utf16)

func string(_ units: Units) -> String { String(decoding: units, as: UTF16.self) }

extension Array where Element == UInt16 {
    func ends(with tail: Units) -> Bool { suffix(tail.count).elementsEqual(tail) }
}

func isVowel(_ c: UInt16) -> Bool { c == 97 || c == 101 || c == 105 || c == 111 || c == 117 }
/// a to z, 0 to 9
func isLatin(_ c: UInt16) -> Bool { (c >= 97 && c <= 122) || (c >= 48 && c <= 57) }
/// A letter or a digit that stands for a consonant.
private func isConsonant(_ c: UInt16) -> Bool { (c >= 98 && c <= 122 && !isVowel(c)) || (c >= 50 && c <= 57) }

private let plainForms: [UInt16: Units] = {
    var out: [UInt16: Units] = [:]
    for (from, to) in [("ḥ", "7"), ("ḍ", "9'"), ("ṣ", "9"), ("ṭ", "6"), ("ẓ", "6'"), ("éèê", "e"), ("áàâā", "a"), ("íîī", "i"), ("óôō", "o"), ("úûū", "u"), ("ç", "s"), ("’‘`´", "'")] {
        for c in from.utf16 { out[c] = Units(to.utf16) }
    }
    return out
}()

/// Lower case, and the letters of scholarly transcription as people type them in chat.
func clean(_ s: Units) -> Units {
    let low = s.allSatisfy { $0 < 128 } ? s.map { $0 >= 65 && $0 <= 90 ? $0 + 32 : $0 } : Units(string(s).lowercased().utf16)
    return low.flatMap { plainForms[$0] ?? [$0] }
}

/// "yaaaa" to "yaa", "habibbbb" to "habib".
func squeeze(_ s: Units) -> Units {
    var out: Units = [], i = 0
    while i < s.count {
        var j = i + 1
        while j < s.count, s[j] == s[i] { j += 1 }
        let long = j - i > 2 && ((s[i] >= 97 && s[i] <= 122) || (s[i] >= 50 && s[i] <= 57))
        out += Units(repeating: s[i], count: long ? (isVowel(s[i]) ? 2 : 1) : j - i)
        i = j
    }
    return out
}

/// "eshshams", "ennas": the length of the doubled sound after the vowel, where the article took the sound of the next letter.
func assimilated(_ s: Units) -> Int? {
    guard s.count > 2, [101, 105, 97].contains(s[0]) else { return nil }
    if s.count > 4, ["sh", "th", "dh"].contains(string(Units(s[1...2]))), s[1...2].elementsEqual(s[3...4]) { return 2 }
    return "sdtrzn6945".utf16.contains(s[1]) && s[1] == s[2] ? 1 : nil
}

/// How usual one letter is after the two before it, counted in the word list.
struct Letters: Sendable {
    private var pairs: [UInt64: Double] = [:]
    private var triples: [UInt64: Double] = [:]

    init(_ words: [Units]) {
        for word in words {
            var a: UInt64 = 94, b: UInt64 = 94
            for c in word + [36] {
                pairs[a << 16 | b, default: 0] += 1
                triples[a << 32 | b << 16 | UInt64(c), default: 0] += 1
                (a, b) = (b, UInt64(c))
            }
        }
    }

    func follows(_ before: Units, _ letter: UInt16) -> Double {
        let n = before.count
        let a = UInt64(n > 1 ? before[n - 2] : 94), b = UInt64(n > 0 ? before[n - 1] : 94)
        return log(((triples[a << 32 | b << 16 | UInt64(letter)] ?? 0) + 0.4) / ((pairs[a << 16 | b] ?? 0) + 16))
    }
}

/// A dictionary that keeps the order things were added in, so that equal scores come out the same way every time.
struct Ordered<Value> {
    private var keys: [Units] = []
    private var values: [Value] = []
    private var index: [Units: Int] = [:]

    var isEmpty: Bool { keys.isEmpty }
    var all: Zip2Sequence<[Units], [Value]> { zip(keys, values) }

    subscript(key: Units) -> Value? {
        get { index[key].map { values[$0] } }
        set {
            guard let newValue = newValue else { return }
            if let i = index[key] { values[i] = newValue; return }
            index[key] = keys.count
            keys.append(key)
            values.append(newValue)
        }
    }

    func ordered(by better: (Value, Value) -> Bool) -> [(key: Units, value: Value)] {
        keys.indices.sorted { better(values[$0], values[$1]) || (!better(values[$1], values[$0]) && $0 < $1) }.map { (keys[$0], values[$0]) }
    }

    /// Everything in its own order, or only the best when there is too much.
    func best(_ count: Int, by better: (Value, Value) -> Bool) -> [(key: Units, value: Value)] {
        keys.count > count ? Array(ordered(by: better).prefix(count)) : zip(keys, values).map { ($0, $1) }
    }
}

extension Ordered where Value == Double {
    func sorted(by better: (Double, Double) -> Bool) -> [(key: Units, value: Double)] { ordered(by: better) }
}

struct Affix: Sendable { let latin: Units, arabic: Units, cost: Double }
struct Reading: Sendable { let arabic: Units, cost: Double }

/// The tables of Rules.swift, ready for use.
struct Rules: Sendable {
    let middle = Rules.table(rulesC), start = Rules.table(rulesSTART), end = Rules.table(rulesEND)
    let prefixes = Rules.affixes(rulesPRE), suffixes = Rules.affixes(rulesSUF)
    let fix: [Units: Units] = Dictionary(uniqueKeysWithValues: rulesFIX.split(separator: "\n").map { line in
        let p = line.split(separator: "=")
        return (Units(p[0].utf16), Units(p[1].utf16))
    })
    /// Small words that belong to the next one.
    let join = Set(rulesJOIN.split(separator: "\n").map { Units($0.utf16) })
    let small = ["w": "و", "we": "و", "wa": "و", "wi": "و", "b": "ب", "be": "ب", "le": "ل"]
    let article = ["el": "ال", "al": "ال", "il": "ال", "l": "ال", "bel": "بال", "fel": "في ال", "lel": "لل", "3al": "عال"]
    let joined = ["el": "ال", "al": "ال", "il": "ال", "l": "ال", "bel": "بال", "bil": "بال", "lel": "لل", "lil": "لل", "fel": "في ال", "fil": "في ال",
                  "wel": "وال", "wil": "وال", "3al": "عال", "mel": "من ال", "mil": "من ال"]
    /// "nazel", "fasel": an a before one consonant and e or i is usually written as a letter.
    private let longA = [Reading(arabic: [0x627], cost: 0.2), Reading(arabic: [], cost: 0.5), Reading(arabic: [0x623], cost: 0.8)]

    private static func table(_ text: String) -> [Units: [Reading]] {
        Dictionary(uniqueKeysWithValues: text.split(separator: "\n").map { line in
            let p = line.split(separator: "=")
            return (Units(p[0].utf16), p[1].split(separator: "|").map { r in
                let q = r.split(separator: ":", omittingEmptySubsequences: false)
                return Reading(arabic: Units(q[0].utf16), cost: Double(String(q[1]))!)
            })
        })
    }

    private static func affixes(_ text: String) -> [Affix] {
        text.split(separator: "\n").map { line in
            let q = line.split(separator: ":", omittingEmptySubsequences: false)
            return Affix(latin: Units(q[0].utf16), arabic: Units(q[1].utf16), cost: Double(String(q[2]))!)
        }
    }

    private func isLong(_ s: ArraySlice<UInt16>) -> Bool {
        let t = Units(s)
        func open(_ n: Int) -> Bool { t.count > n && (t[n] == 101 || t[n] == 105) && (t.count == n + 1 || isConsonant(t[n + 1])) }
        if t.count > 2, ["sh", "kh", "gh", "th", "dh"].contains(string(Units(t[1...2]))), open(3) { return true }
        return t.count > 1 && isConsonant(t[1]) && open(2)
    }

    /// Every way to read the next one to three letters.
    func steps(_ s: Units, _ i: Int, _ construct: Bool) -> [(Int, [Reading])] {
        var out: [(Int, [Reading])] = []
        for n in stride(from: 3, to: 0, by: -1) where i + n <= s.count {
            let p = Units(s[i..<(i + n)]), last = i + n == s.count
            var t: [Reading]?
            if last, let e = end[p] {
                t = e + (i == 0 ? start[p] ?? [] : [])
            } else if i == 0, let b = start[p] {
                t = b
            } else if p == [97], isLong(s[i...]) {
                t = longA
            } else {
                t = middle[p]
            }
            if last, i > 1, n == 2, p[1] == 116, p[0] == 101 || p[0] == 105 || p[0] == 97 {
                out.append((2, [Reading(arabic: [0x629], cost: construct ? 0.05 : 0.75)]))
            }
            if let t = t { out.append((n, t)) }
        }
        if i + 1 < s.count, s[i] == s[i + 1], !isVowel(s[i]), let t = middle[[s[i]]] {
            out.append((2, t.map { Reading(arabic: $0.arabic, cost: $0.cost - 0.02) }))
        }
        return out
    }
}

/// A word, an address or what stands between them.
struct Token {
    let units: Units
    /// A link, an e-mail address, a @name or a #tag.
    let isAddress: Bool

    private static let accents = Set("ḥḍṣṭẓéèêáàâāíîīóôōúûūç’‘`´'-$".utf16)
    private static func isWord(_ c: UInt16) -> Bool { isLatin(c) || (c >= 65 && c <= 90) || accents.contains(c) }
    private static func isName(_ c: UInt16) -> Bool { isLatin(c) || (c >= 65 && c <= 90) || c == 95 }
    private static func isSpace(_ c: UInt16) -> Bool {
        (c >= 9 && c <= 13) || c == 32 || c == 0xA0 || c == 0x1680 || (c >= 0x2000 && c <= 0x200A) || c == 0x2028 || c == 0x2029 || c == 0x202F || c == 0x205F || c == 0x3000 || c == 0xFEFF
    }

    static func split(_ s: Units) -> [Token] {
        var out: [Token] = [], i = 0
        func run(_ from: Int, _ test: (UInt16) -> Bool) -> Int {
            var j = from
            while j < s.count, test(s[j]) { j += 1 }
            return j
        }
        func add(_ to: Int, _ isAddress: Bool) { out.append(Token(units: Units(s[i..<to]), isAddress: isAddress)); i = to }
        next: while i < s.count {
            for start in ["https://", "http://", "www."] where s[i...].starts(with: start.utf16) {
                let j = run(i + start.utf16.count) { !isSpace($0) }
                if j > i + start.utf16.count { add(j, true); continue next }
            }
            let name = run(i) { isName($0) || $0 == 46 || $0 == 43 || $0 == 45 }
            if name > i, name < s.count, s[name] == 64 {
                let host = run(name + 1) { isName($0) || $0 == 45 }
                if host > name + 1, host < s.count, s[host] == 46 {
                    let j = run(host + 1) { isName($0) || $0 == 46 }
                    if j > host + 1 { add(j, isName(s[name - 1]) && isName(s[name + 1])); continue }
                }
            }
            if s[i] == 64 || s[i] == 35 { add(run(i + 1) { isName($0) || $0 == 46 }, true); continue }
            if isWord(s[i]) { add(run(i, isWord), false); continue }
            add(run(i) { $0 != 64 && $0 != 35 && !isWord($0) }, false)
        }
        return out
    }
}
