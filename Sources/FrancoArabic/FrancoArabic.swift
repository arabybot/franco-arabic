import Foundation

/// One Arabic spelling of a Franco Arabic word.
public struct Spelling: Equatable, Sendable {
    public let text: String
    /// Higher is better. Only useful for comparing spellings of the same word.
    public let score: Double
    /// False when the word is not in the list and was spelled from its letters.
    public let known: Bool
}

/// A part of a converted text: a word with its spellings, or whatever stands between words.
public struct Piece: Equatable, Sendable {
    /// What was typed.
    public let source: String
    /// The best Arabic spelling, or the source itself for spaces, numbers and links.
    public let text: String
    /// Every spelling that fits, best first. Nil for a piece that is not a word.
    public let options: [Spelling]?
}

/// Turns Franco Arabic (Arabizi, Arabish, the Arabic chat alphabet) into Arabic script.
///
///     FrancoArabic.shared.convert("ana 3ayez a3raf el se3r")   // أنا عايز أعرف السعر
///
/// It works offline. The first use reads the word list, so touch `shared` early if the first word has to be fast.
/// An instance never changes after that and can be used from any thread.
public final class FrancoArabic: @unchecked Sendable {
    public static let shared = FrancoArabic()

    private let words: [Units]
    private let weights: [Double]
    private let letters: Letters
    private let rules = Rules()

    /// - Parameter wordList: your own list in the format of `words.txt`: sorted lines, each a word and one weight letter.
    public init(wordList: String? = nil) {
        let text = wordList ?? (try? String(contentsOf: Bundle.module.url(forResource: "words", withExtension: "txt")!, encoding: .utf8)) ?? ""
        var words: [Units] = [], weights: [Double] = []
        for line in Array(text.utf16).split(separator: 10) where line.count > 1 {
            words.append(Units(line.dropLast()))
            weights.append(Double(line.last!) - 97)
        }
        self.words = words
        self.weights = weights.map { $0 * 0.22 + 1.2 }
        letters = Letters(words)
    }

    /// The whole text in Arabic script. Links, e-mail addresses, numbers and Arabic text stay as they are.
    public func convert(_ text: String) -> String {
        parse(text).map(\.text).joined()
    }

    /// The best Arabic spellings of one word, best first.
    public func spellings(of word: String, limit: Int = 5) -> [Spelling] {
        read(Units(word.utf16), limit, false).map(\.spelling)
    }

    /// The text in pieces, each word with all its spellings.
    public func parse(_ text: String) -> [Piece] {
        let tokens = Token.split(Units(text.utf16))
        var out: [Piece] = []
        var i = 0
        func token(_ at: Int) -> Units { at < tokens.count ? tokens[at].units : [] }
        func isSpace(_ at: Int) -> Bool { token(at) == [32] }
        func add(_ source: Units, _ options: [Found]) {
            out.append(Piece(source: string(source), text: string(options[0].text), options: options.map(\.spelling)))
        }
        while i < tokens.count {
            defer { i += 1 }
            let raw = tokens[i].units, low = clean(raw)
            if tokens[i].isAddress {
                out.append(Piece(source: string(raw), text: string(raw), options: nil))
                continue
            }
            guard low.contains(where: { ($0 >= 97 && $0 <= 122) || $0 == 36 }) else {
                let marks: [UInt16: UInt16] = [63: 0x61F, 44: 0x60C, 59: 0x61B]
                out.append(Piece(source: string(raw), text: string(raw.map { marks[$0] ?? $0 }), options: nil))
                continue
            }
            let joined = low.filter { $0 != 45 }
            let parts = low.split(separator: 45)
            if parts.count > 1, !rules.join.contains(Units(parts[0])) {
                add(raw, read(joined, 5, false))
                continue
            }
            // "el makan", "w ana", "fel beit": the small word belongs to the next one
            if rules.join.contains(low), isSpace(i + 1), clean(token(i + 2)).contains(where: { $0 >= 97 && $0 <= 122 }) {
                var next = clean(token(i + 2)), step = 2
                var front = rules.small[string(low)]
                if front != nil, rules.join.contains(next), isSpace(i + 3), !token(i + 4).isEmpty {
                    front! += rules.article[string(next)] ?? ""
                    next = clean(token(i + 4))
                    step = 4
                } else if front == nil {
                    front = rules.joined[string(low)]
                }
                var pre = front ?? ""
                if pre.hasPrefix("لال") { pre = "لل" + pre.dropFirst(3) }
                if next.count > 1 {
                    let units = Units(pre.utf16), article = units.ends(with: al) || units.ends(with: lil)
                    var options = read(next, 6, false)
                        .filter { !(article && $0.text.starts(with: al) && $0.text != elly) }
                        .map { Found(text: units + $0.text, score: $0.score, known: $0.known) }
                    if low == [108], step == 2 {
                        var other = [0x644] + read(next, 1, false)[0].text
                        if other.starts(with: [0x644, 0x627, 0x644]) { other = lil + other.dropFirst(3) }
                        options.insert(Found(text: other, score: 0, known: true), at: min(1, options.count))
                    }
                    if options.isEmpty { options = [Found(text: units + spell(next), score: 0, known: false)] }
                    add(tokens[i...(i + step)].flatMap(\.units), options)
                    i += step
                    continue
                }
            }
            let following = clean(token(i + 2)).prefix(2)
            let bound = isSpace(i + 1) && ["el", "al", "il"].contains(string(Units(following))) && low.count > 2
                && ["et", "it", "at"].contains(string(Units(low.suffix(2)))) && isLatin(low[low.count - 3])
            add(raw, read(joined, 5, bound))
        }
        return out
    }

    // MARK: One word

    private struct Found {
        let text: Units
        let score: Double
        let known: Bool
        var spelling: Spelling { Spelling(text: string(text), score: score, known: known) }
    }

    private func read(_ raw: Units, _ limit: Int, _ construct: Bool) -> [Found] {
        var s = squeeze(clean(raw))
        while s.first == 39 { s.removeFirst() }
        while s.last == 39 { s.removeLast() }
        if s.isEmpty { return [Found(text: raw, score: 0, known: true)] }
        var best = Ordered<Double>()
        func put(_ text: Units, _ score: Double) {
            if let old = best[text], old >= score { return }
            best[text] = score
        }
        if let fixed = rules.fix[s] { put(fixed, 99) }
        var forms: [(Units, Double)] = [(s, 0)]
        if s.count > 5, let n = assimilated(s) { forms.append((Units("el".utf16) + s[(1 + n)...], 0.1)) }
        for (form, extra) in forms {
            for p in rules.prefixes {
                if !p.latin.isEmpty, !form.starts(with: p.latin) || form.count < p.latin.count + 2 { continue }
                if extra > 0, p.arabic != al { continue }
                for f in lookup(form, p.latin.count, construct) {
                    if !p.arabic.isEmpty, f.text.count < 2 { continue }
                    if f.text.starts(with: al), p.arabic.ends(with: al) { continue }
                    var score = f.weight * 0.62 - (f.cost + p.cost + extra) * 1.75
                    if !p.arabic.isEmpty, p.arabic != al { score -= 0.35 }
                    put(p.arabic + f.text, score)
                }
            }
        }
        var list = best.sorted(by: >).map { Found(text: $0.key, score: $0.value, known: true) }
        let plain = spell(s)
        if list.isEmpty || list[0].score < -1.6 {
            list.insert(Found(text: plain, score: 0, known: false), at: 0)
        } else if best[plain] ?? 0 == 0 {
            list.insert(Found(text: plain, score: -9, known: false), at: min(list.count, limit - 1))
        }
        return Array(list.prefix(limit))
    }

    /// Every word of the list that the Latin letters can spell.
    private func lookup(_ s: Units, _ from: Int, _ construct: Bool) -> [(text: Units, cost: Double, weight: Double)] {
        struct State { var cost: Double, low: Int, high: Int }
        let n = s.count, part = Units(s[from...])
        var at = [Ordered<State>](repeating: Ordered(), count: n + 1)
        at[from][[]] = State(cost: 0, low: 0, high: words.count)
        for i in from..<max(from, n) where !at[i].isEmpty {
            let steps = rules.steps(part, i - from, construct)
            for (before, state) in at[i].best(90, by: { $0.cost < $1.cost }) {
                for (length, readings) in steps {
                    for reading in readings {
                        let next = before + reading.arabic, cost = state.cost + reading.cost
                        var low = state.low, high = state.high
                        if !reading.arabic.isEmpty {
                            low = first(next, low, high)
                            var end = next
                            end[end.count - 1] += 1
                            high = first(end, low, high)
                            if low >= high { continue }
                        }
                        if next.isEmpty, i + length == n { continue }
                        if let old = at[i + length][next], old.cost <= cost { continue }
                        at[i + length][next] = State(cost: cost, low: low, high: high)
                    }
                }
            }
        }
        var found: [(text: Units, cost: Double, weight: Double)] = []
        for i in stride(from: from + 1, through: n, by: 1) where !at[i].isEmpty {
            let whole = i == n, rest = Units(s[i...])
            let endings = whole ? [Affix(latin: [], arabic: [], cost: 0)] : rules.suffixes.filter { $0.latin == rest }
            if endings.isEmpty { continue }
            for (word, state) in at[i].all where !word.isEmpty {
                var weight = self.weight(word)
                if weight == 0, !whole, word.last == 0x62A { weight = self.weight(word.dropLast() + [0x629]) - 0.3 }   // maktabty = مكتبة + ي
                if weight <= 0 || (!whole && (word.count < 2 || word.last == 0x629)) { continue }
                for e in endings { found.append((word + e.arabic, state.cost + e.cost + (whole ? 0 : 0.35), weight)) }
            }
        }
        return found
    }

    /// Letters only, for names and words the list does not have.
    private func spell(_ s: Units) -> Units {
        let n = s.count
        var at = [Ordered<Double>](repeating: Ordered(), count: n + 1)
        at[0][[]] = 0
        for i in 0..<n where !at[i].isEmpty {
            let steps = rules.steps(s, i, false)
            for (before, soFar) in at[i].sorted(by: <).prefix(14) {
                for (length, readings) in steps {
                    for reading in readings {
                        var out = before, cost = soFar + reading.cost * 2.3
                        for letter in reading.arabic {
                            cost -= letters.follows(out, letter) * 0.5
                            out.append(letter)
                        }
                        if i + length == n {
                            cost -= letters.follows(out, 36) * 0.5
                            if out.isEmpty { continue }
                        }
                        if let old = at[i + length][out], old <= cost { continue }
                        at[i + length][out] = cost
                    }
                }
            }
        }
        return at[n].sorted(by: <).first?.key ?? s
    }

    /// The first row at or after `s`.
    private func first(_ s: Units, _ from: Int, _ to: Int) -> Int {
        var low = from, high = to
        while low < high {
            let middle = (low + high) / 2
            if words[middle].lexicographicallyPrecedes(s) { low = middle + 1 } else { high = middle }
        }
        return low
    }

    private func weight(_ word: Units) -> Double {
        let i = first(word, 0, words.count)
        return i < words.count && words[i] == word ? weights[i] : 0
    }
}
