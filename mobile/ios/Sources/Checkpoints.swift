import Foundation

struct Checkpoints {
  let directory: URL

  @discardableResult
  func write(_ text: String) throws -> URL {
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    let stamp = Int64(Date().timeIntervalSince1970 * 1000)
    let path = directory.appendingPathComponent("\(stamp)-\(UUID().uuidString).json")
    try Data(text.utf8).write(to: path, options: .withoutOverwriting)
    return path
  }

  func list() throws -> [URL] {
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    return try FileManager.default.contentsOfDirectory(
      at: directory, includingPropertiesForKeys: nil
    )
    .filter { $0.pathExtension == "json" }
    .sorted { $0.lastPathComponent > $1.lastPathComponent }
  }
  static func read(_ path: URL) throws -> String {
    let limit = 4 * 1024 * 1024
    guard try path.resourceValues(forKeys: [.isRegularFileKey]).isRegularFile == true else {
      throw CocoaError(.fileReadUnsupportedScheme)
    }
    let handle = try FileHandle(forReadingFrom: path)
    defer { try? handle.close() }
    var data = Data()
    while let bytes = try handle.read(upToCount: limit + 1 - data.count), !bytes.isEmpty {
      data.append(bytes)
      guard data.count <= limit else { throw CocoaError(.fileReadTooLarge) }
    }
    guard !data.contains(0), let text = String(data: data, encoding: .utf8) else {
      throw CocoaError(.fileReadInapplicableStringEncoding)
    }
    return text
  }
}
