import AppKit

// Draw at each backing scale to keep tile edges sharp on small menu surfaces.
let folder = URL(fileURLWithPath: "target/Retto.iconset")
try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
for size in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let pixels = size * scale
        guard let image = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: pixels,
                pixelsHigh: pixels, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true,
                isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0),
              let context = NSGraphicsContext(bitmapImageRep: image) else {
            fatalError("Could not create icon bitmap")
        }
        NSGraphicsContext.current = context
        let ratio = CGFloat(pixels) / 1024
        context.cgContext.scaleBy(x: ratio, y: ratio)
        func tile(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat,
                  _ r: CGFloat, _ color: NSColor) {
            color.setFill()
            NSBezierPath(roundedRect: NSRect(x: x, y: y, width: w, height: h),
                         xRadius: r, yRadius: r).fill()
        }
        tile(80, 80, 864, 864, 192, NSColor(srgbRed: 0.07, green: 0.20, blue: 0.22, alpha: 1))
        let mint = NSColor(srgbRed: 0.60, green: 0.95, blue: 0.77, alpha: 1)
        tile(208, 208, 280, 608, 56, mint)
        tile(536, 536, 280, 280, 56, .white)
        tile(536, 208, 280, 280, 56, mint.withAlphaComponent(0.50))
        NSGraphicsContext.current = nil
        let suffix = scale == 1 ? "" : "@2x"
        let url = folder.appendingPathComponent("icon_\(size)x\(size)\(suffix).png")
        guard let data = image.representation(using: .png, properties: [:]) else {
            fatalError("Could not encode icon")
        }
        try data.write(to: url)
    }
}
