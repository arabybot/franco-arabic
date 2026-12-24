import Foundation
import XCTest
@testable import FrancoArabic

final class FrancoArabicTests: XCTestCase {
    let franco = FrancoArabic.shared

    /// cases.json holds what franco.js answers. Both engines have to agree to the letter, second choices and scores included.
    func testSameAsJavaScript() throws {
        let url = try XCTUnwrap(Bundle.module.url(forResource: "cases", withExtension: "json"))
        let cases = try XCTUnwrap(JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [[String: Any]])
        XCTAssertGreaterThan(cases.count, 300)
        var compared = 0
        for c in cases {
            let from = try XCTUnwrap(c["in"] as? String)
            XCTAssertEqual(franco.convert(from), c["out"] as? String, from)
            guard let options = c["options"] as? [[[Any]]] else { continue }
            let mine = franco.parse(from).compactMap(\.options)
            XCTAssertEqual(mine.map { $0.map(\.text) }, options.map { $0.map { $0[0] as! String } }, from)
            for (a, b) in zip(mine.joined(), options.joined()) {
                XCTAssertEqual(a.known, (b[1] as! NSNumber).intValue == 1, "\(from): \(a.text)")
                XCTAssertEqual(a.score, (b[2] as! NSNumber).doubleValue, accuracy: 0.00001, "\(from): \(a.text)")
                compared += 1
            }
        }
        XCTAssertGreaterThan(compared, 500)
    }

    func testExamples() {
        XCTAssertEqual(franco.convert("ana 3ayez a3raf el se3r"), "أنا عايز أعرف السعر")
        XCTAssertEqual(franco.convert("law sama7t, bekam da?"), "لو سمحت، بكام ده؟")
        XCTAssertEqual(franco.spellings(of: "matar", limit: 2).count, 2)
        XCTAssertEqual(franco.parse("fel matar 25").map(\.source), ["fel matar", " ", "25"])
        XCTAssertNil(franco.parse("https://example.com/a_b")[0].options)
    }

    func testOwnWordList() {
        XCTAssertEqual(FrancoArabic(wordList: "قمرz\nكمرa").convert("2amar"), "قمر")
        XCTAssertEqual(FrancoArabic(wordList: "").spellings(of: "ba7r")[0].known, false)
    }

    func testManyThreads() {
        DispatchQueue.concurrentPerform(iterations: 50) { _ in
            XCTAssertEqual(FrancoArabic.shared.convert("sba7 el 5er"), "صباح الخير")
        }
    }

    func testSpeed() {
        measure { for _ in 0..<20 { _ = franco.convert("momken 2a3raf el order hayewsal emta?") } }
    }
}
