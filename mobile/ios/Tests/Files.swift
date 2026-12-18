import Foundation

@main
struct FileChecks {
  static func main() throws {
    let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: root) }
    let saves = Checkpoints(directory: root)
    let a = try saves.write("{\"tick\":17}")
    let b = try saves.write("{\"tick\":18}")
    precondition(a != b)
    let first = try String(contentsOf: a, encoding: .utf8)
    precondition(
      first == "{\"tick\":17}", "A second checkpoint must leave the earlier file intact.")
    print("Checkpoints preserve earlier saves.")
    try Data().write(to: root.appendingPathComponent("unrelated.txt"))
    let retained = try saves.list()
    for data in [Data([0xff]), Data([123, 125, 0, 65]), Data(repeating: 65, count: 4_194_305)] {
      let url = root.appendingPathComponent("bad.json")
      try data.write(to: url)
      precondition(
        (try? Checkpoints.read(url)) == nil, "Invalid or oversized data crossed the FFI.")
    }
    let restored = try retained.map(Checkpoints.read)
    precondition(
      restored.count == 2 && Set(restored) == ["{\"tick\":17}", "{\"tick\":18}"],
      "The player can restore either checkpoint.")
  }
}
