// Run from the repository root with swift scripts/tactical-icons.swift on macOS.
// Only the exported PNG ships with the game.
import AppKit

let source = try Data(contentsOf: URL(fileURLWithPath: "art/ui/tactical.svg"))
let sheet = NSImage(data: source)!
let size = sheet.size
let mask = NSBitmapImageRep(
    bitmapDataPlanes: nil, pixelsWide: Int(size.width), pixelsHigh: Int(size.height),
    bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
    colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: mask)!
sheet.draw(in: NSRect(origin: .zero, size: size))
// Keep the colour white even at zero alpha for linear texture filtering.
let pixels = NSBitmapImageRep(
    bitmapDataPlanes: nil, pixelsWide: Int(size.width), pixelsHigh: Int(size.height),
    bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
    colorSpaceName: .deviceRGB, bitmapFormat: .alphaNonpremultiplied,
    bytesPerRow: mask.bytesPerRow, bitsPerPixel: 0)!
let bytes = pixels.bitmapData!
for y in 0..<pixels.pixelsHigh {
    for x in 0..<pixels.pixelsWide {
        let offset = y * pixels.bytesPerRow + x * 4
        bytes[offset] = 255
        bytes[offset + 1] = 255
        bytes[offset + 2] = 255
        bytes[offset + 3] = mask.bitmapData![offset + 3]
    }
}
try pixels.representation(using: .png, properties: [:])!.write(
    to: URL(fileURLWithPath: "crates/game/assets/ui/tactical.png"))
