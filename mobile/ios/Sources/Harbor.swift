import Foundation
import Observation

struct Rejected: LocalizedError {
  let reason: String
  var errorDescription: String? { reason }
}

enum Plan: String, CaseIterable {
  case lane, ferry, causeway, bridge, homes
}

struct City: Decodable {
  let abi: Int
  let costs: [String: Int]
  let tick, money, flour, loaves, shifts, low, high, delivery, upkeep: Int
  let homes: Bool
  let tide, crossing, status, hash: String
  let error, save: String?
}

@MainActor @Observable
final class Harbor {
  private(set) var city: City

  init() throws {
    city = try Self.request("state")
  }

  private static func request(_ input: String) throws -> City {
    guard let output = input.withCString({ ebb_command($0) }) else {
      throw CocoaError(.coderInvalidValue)
    }
    defer { ebb_free(output) }
    let result = try JSONDecoder().decode(City.self, from: Data(String(cString: output).utf8))
    guard result.abi == 1 else { throw Rejected(reason: "Unsupported mobile bridge version") }
    if let error = result.error { throw Rejected(reason: error) }
    return result
  }

  func preview(_ plan: Plan) throws -> City {
    try Self.request("preview " + plan.rawValue)
  }

  func build(_ plan: Plan) throws {
    city = try Self.request(plan.rawValue)
  }

  enum Speed: Int, CaseIterable {
    case normal = 1
    case brisk = 4
    case fast = 16
  }
  var speed = Speed.normal
  private(set) var playing = false

  func play() { playing = true }
  func pause() { playing = false }

  func pulse() throws {
    guard playing else { return }
    let untilDeadline = 6000 - city.tick
    try advance(untilDeadline > 0 ? min(speed.rawValue, untilDeadline) : speed.rawValue)
    if city.tick == 6000 { pause() }
  }

  func step() throws {
    pause()
    try advance(1)
  }

  func nextTide() throws {
    pause()
    try advance(300 - city.tick % 300)
  }

  private func advance(_ count: Int) throws {
    city = try Self.request("advance \(count)")
  }

  func export() throws -> String {
    guard let save = try Self.request("save").save else {
      throw CocoaError(.coderValueNotFound)
    }
    return save
  }

  func restart(keeping saves: Checkpoints) throws {
    pause()
    try saves.write(export())
    city = try Self.request("new")
  }

  func restore(_ save: String, keeping saves: Checkpoints) throws {
    guard !save.utf8.contains(0) else { throw CocoaError(.fileReadInapplicableStringEncoding) }
    pause()
    try saves.write(export())
    city = try Self.request("load " + save)
  }

  func chart() -> Data? {
    var pixels = Data(count: 960 * 600 * 4)
    let ok = pixels.withUnsafeMutableBytes { bytes in
      ebb_rgba(bytes.bindMemory(to: UInt8.self).baseAddress, bytes.count)
    }
    return ok == 1 ? pixels : nil
  }
}
