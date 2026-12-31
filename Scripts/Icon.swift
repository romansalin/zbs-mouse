import AppKit

let resources = URL(filePath: #filePath).deletingLastPathComponent().appending(path: "../Resources")
let destination = URL(filePath: CommandLine.arguments[1])

func render(_ size: Int, scale: Int) throws {
    let pixels = size * scale
    // Snap the 16 px strokes to the Finder pixel grid. Larger rasters use the full outline.
    let source = resources.appending(path: pixels == 16 ? "Mouse-16.svg" : "Mouse.svg")
    guard let image = NSImage(contentsOf: source) else { throw CocoaError(.fileReadCorruptFile) }
    guard
        let bitmap = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels,
            bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
            bytesPerRow: 0, bitsPerPixel: 0), let context = NSGraphicsContext(bitmapImageRep: bitmap)
    else { throw CocoaError(.fileWriteUnknown) }
    NSGraphicsContext.saveGraphicsState()
    defer { NSGraphicsContext.restoreGraphicsState() }
    NSGraphicsContext.current = context
    image.draw(in: NSRect(x: 0, y: 0, width: pixels, height: pixels))
    guard let data = bitmap.representation(using: .png, properties: [:]) else {
        throw CocoaError(.fileWriteUnknown)
    }
    let suffix = scale == 1 ? "" : "@2x"
    try data.write(to: destination.appending(path: "icon_\(size)x\(size)\(suffix).png"))
}

for size in [16, 32, 128, 256, 512] {
    try render(size, scale: 1)
    try render(size, scale: 2)
}
