import SwiftUI
import UniformTypeIdentifiers

@main
struct EbbstreetApp: App {
  @State private var game: Harbor?
  @State private var failure: String?

  var body: some Scene {
    WindowGroup {
      Group {
        if let game {
          HarborView(game: game)
        } else if let failure {
          ContentUnavailableView(
            "Harbor unavailable", systemImage: "water.waves",
            description: Text(verbatim: failure))
        } else {
          ProgressView("Opening Bellwether Cut")
            .task {
              do { game = try Harbor() } catch { failure = error.localizedDescription }
            }
        }
      }
      .tint(Color(red: 0.03, green: 0.38, blue: 0.4))
      .preferredColorScheme(.light)
    }
  }
}

private struct SaveFile: FileDocument {
  static var readableContentTypes: [UTType] { [.json] }
  let bytes: Data
  init(_ text: String) { bytes = Data(text.utf8) }
  init(configuration: ReadConfiguration) throws {
    guard let bytes = configuration.file.regularFileContents else {
      throw CocoaError(.fileReadCorruptFile)
    }
    self.bytes = bytes
  }
  func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
    FileWrapper(regularFileWithContents: bytes)
  }
}

private struct Proposal: Identifiable {
  let id: Plan
  let after: City
}

private struct HarborView: View {
  @Bindable var game: Harbor
  @Environment(\.scenePhase) private var phase
  @Environment(\.accessibilityReduceMotion) private var reduceMotion
  @State private var proposal: Proposal?
  @State private var archive: [URL] = []
  @State private var browsing = false
  @State private var confirming = false
  @State private var exporting = false
  @State private var importing = false
  @State private var file: SaveFile?
  @State private var savedHash: String?
  @State private var failure = ""
  @State private var reporting = false
  @State private var chart: CGImage?
  @State private var graphicsUnavailable = false

  private var city: City { game.city }
  private let saves = Checkpoints(
    directory: URL.applicationSupportDirectory.appending(path: "Checkpoints"))
  private let paper = Color(red: 0.985, green: 0.956, blue: 0.87)
  private let ink = Color(red: 0.075, green: 0.19, blue: 0.21)
  private let gold = Color(red: 1, green: 0.72, blue: 0.26)

  var body: some View {
    NavigationStack {
      ScrollView {
        VStack(alignment: .leading, spacing: 16) {
          Text("EBBSTREET").font(.caption.bold()).tracking(2).foregroundStyle(.tint)
          chartPanel
          controls
          if savedHash == city.hash { Label("Checkpoint saved", systemImage: "checkmark.circle") }
          challenge
          forecast(city)
          planning
          Text("Tick \(city.tick) · \(city.hash)")
            .font(.caption.monospaced())
            .textSelection(.enabled)
        }
        .padding().frame(maxWidth: 740)
        .frame(maxWidth: .infinity)
      }
      .background(paper.ignoresSafeArea())
      .foregroundStyle(ink)
      .navigationTitle("Bellwether Cut")
      .navigationBarTitleDisplayMode(.inline)
      .toolbar {
        ToolbarItem(placement: .topBarTrailing) { files }
      }
    }
    .onChange(of: phase) { _, current in
      if current != .active { game.pause() }
      if current == .background && city.hash != savedHash { perform { try checkpoint() } }
    }
    .task(id: game.playing) {
      while game.playing && !Task.isCancelled {
        do { try await Task.sleep(for: .milliseconds(100)) } catch { return }
        guard phase == .active else {
          game.pause()
          return
        }
        perform { try game.pulse() }
      }
    }
    .onChange(of: chartKey, initial: true) { _, _ in refreshChart() }
    .sheet(item: $proposal) { offer in
      ScrollView { preview(offer).padding(24) }
        .presentationDetents([.medium, .large])
        .presentationDragIndicator(.visible)
    }
    .sheet(isPresented: $browsing) { loadSheet }
    .confirmationDialog(
      "Save this city and start over?", isPresented: $confirming, titleVisibility: .visible
    ) {
      Button("Save and start again") { perform { try game.restart(keeping: saves) } }
    }
    .fileExporter(
      isPresented: $exporting, document: file, contentType: .json,
      defaultFilename: "Bellwether-\(city.hash)"
    ) { result in
      perform { _ = try result.get() }
    }
    .fileImporter(isPresented: $importing, allowedContentTypes: [.json, .plainText]) { result in
      perform {
        let url = try result.get()
        let granted = url.startAccessingSecurityScopedResource()
        defer { if granted { url.stopAccessingSecurityScopedResource() } }
        try game.restore(Checkpoints.read(url), keeping: saves)
      }
    }
    .alert("City update failed", isPresented: $reporting) {
      Button("Dismiss", role: .cancel) {}
    } message: {
      Text(verbatim: failure)
    }
  }

  private var chartPanel: some View {
    VStack(alignment: .leading, spacing: 0) {
      if let chart {
        Image(decorative: chart, scale: 1)
          .resizable()
          .aspectRatio(contentMode: .fit)
      } else {
        Text(
          graphicsUnavailable ? "Map unavailable. All controls remain available." : "Preparing map…"
        )
        .padding()
      }
      VStack(alignment: .leading, spacing: 8) {
        Text(
          "\(city.tide) tide · Cycle \(city.tick / 600 + 1) · \(game.playing ? "Running" : "Paused")"
        )
        .font(.headline)
        ProgressView(value: Double(city.tick % 300), total: 300)
          .tint(gold)
          .accessibilityLabel("Tide progress")
        Text("West bank homes → \(city.crossing) → East bank bakery")
        if city.homes { Text("Additional homes by the ovens") }
        if city.high == 0 {
          Text("No bakers can reach the ovens at high tide.").foregroundStyle(gold)
        }
        if city.delivery == 0 { Text("The crossing blocks flour barges.").foregroundStyle(gold) }
      }
      .font(.subheadline)
      .padding()
    }
    .foregroundStyle(.white)
    .frame(maxWidth: .infinity, alignment: .leading)
    .background(ink, in: RoundedRectangle(cornerRadius: 18))
    .clipShape(RoundedRectangle(cornerRadius: 18))
  }

  @ScaledMetric(relativeTo: .body) private var buttonWidth: CGFloat = 108

  private var controls: some View {
    VStack(spacing: 10) {
      LazyVGrid(columns: [GridItem(.adaptive(minimum: buttonWidth))]) {
        Button(game.playing ? "Pause" : "Play") {
          if game.playing { game.pause() } else { game.play() }
        }
        .buttonStyle(.borderedProminent)
        .frame(minHeight: 44)
        .accessibilityIdentifier("toggle-play")
        Button("Step") { perform { try game.step() } }
          .accessibilityHint("Pause and advance one tenth of a game second")
        Button("Next tide") { perform { try game.nextTide() } }
          .accessibilityIdentifier("next-tide")
      }
      .buttonStyle(.bordered)
      .controlSize(.large)
      .buttonBorderShape(.roundedRectangle(radius: 12))
      Picker("Simulation speed", selection: $game.speed) {
        ForEach(Harbor.Speed.allCases, id: \.self) { speed in
          Text("\(speed.rawValue)×").tag(speed)
        }
      }
      .pickerStyle(.segmented)
    }
  }

  private var challenge: some View {
    VStack(alignment: .leading, spacing: 10) {
      Text(
        city.status == "Playing"
          ? "The bakery contract" : city.status == "Won" ? "Contract fulfilled" : "Contract missed"
      )
      .font(.system(.title2, design: .serif, weight: .bold))
      .accessibilityAddTraits(.isHeader)
      Text("Bake 100 loaves, staff 16 shifts and stay out of debt by the end of cycle 10.")
      if city.status != "Playing" {
        Text("The result is final. Keep playing or start another city.")
      }
      Divider()
      LabeledContent("Treasury", value: "\(city.money) coins")
      LabeledContent("Flour", value: "\(city.flour) sacks")
      LabeledContent("Loaves", value: "\(city.loaves) / 100")
      LabeledContent("Staffed shifts", value: "\(city.shifts) / 16")
    }
    .monospacedDigit()
    .padding()
    .background(.white.opacity(0.75), in: RoundedRectangle(cornerRadius: 16))
  }

  private func forecast(_ state: City) -> some View {
    VStack(alignment: .leading, spacing: 10) {
      Text("Tide forecast").font(.headline).accessibilityAddTraits(.isHeader)
      LabeledContent("Low tide", value: "\(state.low) bakers")
      LabeledContent("High tide", value: "\(state.high) bakers")
      LabeledContent("High tide delivery", value: "\(state.delivery) flour")
      LabeledContent("Upkeep per shift", value: "\(state.upkeep) coins")
    }
    .monospacedDigit()
  }

  private var planning: some View {
    VStack(alignment: .leading, spacing: 8) {
      Text("Plan construction").font(.headline).accessibilityAddTraits(.isHeader)
      Text(
        "Each baker turns one sack of flour into one loaf worth one coin. Tap a plan to pause and preview both tides."
      )
      .font(.subheadline)
      ForEach(Plan.allCases, id: \.self) { plan in
        let built = plan == .homes ? city.homes : city.crossing == plan.rawValue.capitalized
        Button {
          game.pause()
          perform { proposal = Proposal(id: plan, after: try game.preview(plan)) }
        } label: {
          HStack {
            Text(plan.rawValue.capitalized).bold()
            Spacer()
            if built {
              Text("In use")
            } else if let cost = city.costs[plan.rawValue] {
              Text("\(cost) coins").foregroundStyle(.tint)
            }
          }.frame(minHeight: 44).padding(.horizontal, 14)
        }
        .buttonStyle(.plain)
        .background(.white.opacity(0.8), in: RoundedRectangle(cornerRadius: 12))
        .disabled(built)
        .accessibilityIdentifier("preview-" + plan.rawValue)
      }
    }
  }

  private func preview(_ offer: Proposal) -> some View {
    VStack(alignment: .leading, spacing: 18) {
      Text(offer.id.rawValue.capitalized).font(.title.bold())
      Text(
        "Costs \(city.money - offer.after.money) coins now. You will have \(offer.after.money) left."
      )
      forecast(offer.after)
      if offer.after.delivery == 0 {
        Text("Barges cannot deliver flour through a filled channel.").bold()
      }
      Button("Build \(offer.id.rawValue)") {
        proposal = nil
        perform { try game.build(offer.id) }
      }
      .buttonStyle(.borderedProminent)
      .accessibilityIdentifier("build-" + offer.id.rawValue)
      Button("Keep current plan") { proposal = nil }
    }
    .controlSize(.large)
  }

  private var files: some View {
    Menu {
      Button("Save checkpoint") {
        game.pause()
        perform { try checkpoint() }
      }
      Button("Load checkpoint") {
        game.pause()
        perform {
          archive = try saves.list()
          browsing = true
        }
      }
      Button("Export JSON") {
        game.pause()
        perform {
          file = try SaveFile(game.export())
          exporting = true
        }
      }
      Button("Import JSON") {
        game.pause()
        importing = true
      }
      Button("New city") {
        game.pause()
        confirming = true
      }
    } label: {
      Label("City files", systemImage: "folder")
    }
  }

  private var loadSheet: some View {
    NavigationStack {
      List {
        if archive.isEmpty { Text("No checkpoints yet.") }
        ForEach(archive, id: \.self) { url in
          Button {
            browsing = false
            perform { try game.restore(Checkpoints.read(url), keeping: saves) }
          } label: {
            let name = url.deletingPathExtension().lastPathComponent
            let stamp = Double(name.prefix(while: { $0.isNumber })) ?? 0
            VStack(alignment: .leading) {
              Text(
                Date(timeIntervalSince1970: stamp / 1000).formatted(
                  date: .abbreviated, time: .standard))
              Text("Checkpoint \(String(name.suffix(8)))").font(.caption.monospaced())
            }
          }
        }
      }
      .navigationTitle("Checkpoints")
      .toolbar { Button("Cancel") { browsing = false } }
      .safeAreaInset(edge: .bottom) {
        Text("Loading first saves your current city as a separate checkpoint.").font(.footnote)
          .padding()
      }
    }
  }

  private func checkpoint() throws {
    try saves.write(game.export())
    savedHash = city.hash
  }

  private func perform(_ action: () throws -> Void) {
    do { try action() } catch {
      game.pause()
      failure = error.localizedDescription
      reporting = true
    }
  }

  // Coalesce at most one animation frame per five simulation pulses.
  private var chartKey: String {
    let frame = reduceMotion ? 0 : city.tick / (game.speed.rawValue * 5)
    return "\(city.crossing)/\(city.homes)/\(city.tide)/\(frame)"
  }

  private func refreshChart() {
    guard !graphicsUnavailable else { return }
    guard let pixels = game.chart(), let source = CGDataProvider(data: pixels as CFData) else {
      chart = nil
      graphicsUnavailable = true
      return
    }
    chart = CGImage(
      width: 960, height: 600, bitsPerComponent: 8, bitsPerPixel: 32,
      bytesPerRow: 960 * 4, space: CGColorSpaceCreateDeviceRGB(),
      bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
      provider: source, decode: nil, shouldInterpolate: true, intent: .defaultIntent)
    graphicsUnavailable = chart == nil
  }
}
