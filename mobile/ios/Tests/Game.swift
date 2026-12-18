import Foundation

@main
struct GameChecks {
  static func main() throws {
    let game = try Harbor()
    precondition(game.city.tick == 0 && game.city.money == 70)
    precondition(game.city.crossing == "Lane" && game.city.tide == "Low")
    print("Swift opened Bellwether Cut through the Rust bridge.")
    precondition(game.city.abi == 1 && game.city.costs["bridge"] == 100)
    let projection = try game.preview(.ferry)
    precondition(projection.money == 54 && projection.high == 4)
    precondition(game.city.money == 70 && game.city.crossing == "Lane")
    try game.build(.ferry)
    precondition(game.city.hash == projection.hash)
    print("A ferry preview is reversible and agrees with the actual build.")
    do {
      try game.build(.bridge)
      fatalError("An unaffordable build must report a rejection.")
    } catch {
      precondition(game.city.hash == projection.hash)
    }
    try game.pulse()
    precondition(game.city.tick == 0, "Cold launch must be paused.")
    game.play()
    try game.pulse()
    game.pause()
    try game.pulse()
    precondition(game.city.tick == 1)
    try game.step()
    precondition(game.city.hash == "33672fc7f241de1d")
    try game.nextTide()
    precondition(game.city.tick == 300 && game.city.tide == "High")
    print("Play, pause, step and next tide preserve fixed tick order.")
    game.speed = .fast
    game.play()
    for _ in 0..<400 { try game.pulse() }
    precondition(!game.playing && game.city.tick == 6000)
    precondition(game.city.hash == "76fa8d44ed996bd5" && game.city.status == "Won")
    print("16× play stopped at the desktop replay hash \(game.city.hash).")
    let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: root) }
    let saves = Checkpoints(directory: root)
    let previous = try game.export()
    try game.restart(keeping: saves)
    let retained = try saves.list()
    let restored = try Checkpoints.read(retained[0])
    precondition(game.city.tick == 0 && restored == previous)
    try game.restore(restored, keeping: saves)
    precondition(game.city.hash == "76fa8d44ed996bd5")
    let all = try saves.list()
    precondition(all.count == 2)
    print("Restart and import kept both histories.")
    let before = game.city.hash
    let malformed = previous + "\0discarded"
    precondition((try? game.restore(malformed, keeping: saves)) == nil)
    precondition((try? game.restore("{}", keeping: saves)) == nil)
    precondition(game.city.hash == before)
    print("Rejected saves left the active city untouched.")
    if ProcessInfo.processInfo.environment["EBBSTREET_TEST_MAP"] == "1" {
      guard let pixels = game.chart() else { fatalError("No graphics adapter.") }
      precondition(pixels.count == 2_304_000)
      precondition(Set(pixels).count > 10)
      precondition(game.city.hash == before)
      print("Read a full harbor chart without advancing the simulation.")
    }
  }
}
