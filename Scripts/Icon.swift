import AppKit

// Render the icon at each point size to keep the smaller variants sharp.
let destination = URL(filePath: CommandLine.arguments[1])
func render(_ size: Int, scale: Int) throws {
    let pixels = size * scale
    guard
        let bitmap = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: pixels, pixelsHigh: pixels,
            bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB,
            bytesPerRow: 0, bitsPerPixel: 0), let context = NSGraphicsContext(bitmapImageRep: bitmap)
    else { throw CocoaError(.fileWriteUnknown) }
    NSGraphicsContext.saveGraphicsState()
    defer { NSGraphicsContext.restoreGraphicsState() }
    NSGraphicsContext.current = context
    let factor = CGFloat(pixels) / 1024
    context.cgContext.scaleBy(x: factor, y: factor)
    let tile = NSBezierPath(
        roundedRect: NSRect(x: 76, y: 76, width: 872, height: 872), xRadius: 196, yRadius: 196)
    let violet = NSColor(srgbRed: 0.49, green: 0.38, blue: 1, alpha: 1)
    let indigo = NSColor(srgbRed: 0.105, green: 0.09, blue: 0.35, alpha: 1)
    let mint = NSColor(srgbRed: 0.42, green: 1, blue: 0.84, alpha: 1)
    NSGradient(starting: violet, ending: indigo)?.draw(in: tile, angle: -64)
    NSColor.white.withAlphaComponent(0.22).setStroke()
    tile.lineWidth = 6
    tile.stroke()

    let mouse = NSBezierPath(
        roundedRect: NSRect(x: 281, y: 187, width: 462, height: 650), xRadius: 225, yRadius: 225)
    NSColor.white.setStroke()
    mouse.lineWidth = pixels < 64 ? 64 : 50
    mouse.stroke()
    mint.setFill()
    NSBezierPath(roundedRect: NSRect(x: 474, y: 592, width: 76, height: 135), xRadius: 38, yRadius: 38).fill()

    // The diagonal connects the two stops of the wheel.
    let z = NSBezierPath()
    z.move(to: NSPoint(x: 426, y: 508))
    z.line(to: NSPoint(x: 598, y: 508))
    z.line(to: NSPoint(x: 426, y: 338))
    z.line(to: NSPoint(x: 598, y: 338))
    z.lineCapStyle = .round
    z.lineJoinStyle = .round
    z.lineWidth = pixels < 64 ? 60 : 54
    z.stroke()
    if pixels >= 64 {
        mint.setStroke()
        for sign: CGFloat in [-1, 1] {
            let arrow = NSBezierPath()
            arrow.move(to: NSPoint(x: 512 + sign * 316, y: 578))
            arrow.line(to: NSPoint(x: 512 + sign * 374, y: 520))
            arrow.line(to: NSPoint(x: 512 + sign * 316, y: 462))
            arrow.lineCapStyle = .round
            arrow.lineJoinStyle = .round
            arrow.lineWidth = 36
            arrow.stroke()
        }
    }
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
