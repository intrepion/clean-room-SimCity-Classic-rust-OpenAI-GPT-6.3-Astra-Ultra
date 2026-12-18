import Foundation

@main
struct ProjectChecks {
  static func main() throws {
    let project = URL(fileURLWithPath: "Ebbstreet.xcodeproj/project.pbxproj")
    let data = try Data(contentsOf: project)
    let plist = try PropertyListSerialization.propertyList(from: data, format: nil)
    guard let root = plist as? [String: Any],
      let objects = root["objects"] as? [String: [String: Any]],
      objects.values.contains(where: {
        $0["productType"] as? String == "com.apple.product-type.application"
      })
    else { fatalError("No application target in Ebbstreet.xcodeproj.") }
    let files = Set(objects.values.compactMap { $0["path"] as? String })
    for file in try FileManager.default.contentsOfDirectory(atPath: "Sources")
    where file.hasSuffix(".swift") {
      precondition(files.contains(file), "Missing project reference for \(file)")
    }
    print("The Xcode app project includes each source.")
  }
}
