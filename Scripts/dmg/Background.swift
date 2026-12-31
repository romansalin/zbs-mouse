import AppKit

// The two icons and their localized labels belong to Finder.
func render(scale: Int) throws {
    let size = NSSize(width: 580, height: 310)
    guard
        let bitmap = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: 580 * scale, pixelsHigh: 310 * scale,
            bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
            colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0),
        let context = NSGraphicsContext(bitmapImageRep: bitmap)
    else { throw CocoaError(.fileWriteUnknown) }
    NSGraphicsContext.saveGraphicsState()
    defer { NSGraphicsContext.restoreGraphicsState() }
    NSGraphicsContext.current = context
    context.cgContext.scaleBy(x: CGFloat(scale), y: CGFloat(scale))

    let lilac = NSColor(srgbRed: 0.91, green: 0.89, blue: 1, alpha: 1)
    let mint = NSColor(srgbRed: 0.87, green: 0.98, blue: 0.96, alpha: 1)
    NSGradient(starting: lilac, ending: mint)?.draw(in: NSRect(origin: .zero, size: size), angle: 12)
    let arrow = NSBezierPath()
    arrow.move(to: NSPoint(x: 255, y: 170))
    arrow.line(to: NSPoint(x: 325, y: 170))
    arrow.move(to: NSPoint(x: 305, y: 190))
    arrow.line(to: NSPoint(x: 325, y: 170))
    arrow.line(to: NSPoint(x: 305, y: 150))
    arrow.lineWidth = 8
    arrow.lineJoinStyle = .round
    arrow.lineCapStyle = .round
    NSColor(srgbRed: 0.34, green: 0.24, blue: 0.76, alpha: 1).setStroke()
    arrow.stroke()
    context.flushGraphics()
    bitmap.size = size
    guard let data = bitmap.tiffRepresentation else { throw CocoaError(.fileWriteUnknown) }
    let suffix = scale == 1 ? "" : "@2x"
    try data.write(to: URL(filePath: ".build/dmg-background\(suffix).tiff"))
}

try render(scale: 1)
try render(scale: 2)
