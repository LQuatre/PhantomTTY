// Draws the app icon: inalterm's logo (icon.svg, white) in the accent colour on a dark rounded square, as a 1024 px PNG
// with a transparent margin. Run by macos-bundle.sh; it needs only the Xcode command line tools.
import AppKit

let args = CommandLine.arguments
guard args.count == 3, let logo = NSImage(contentsOfFile: args[1]) else {
    FileHandle.standardError.write("usage: macos-icon.swift icon.svg out.png\n".data(using: .utf8)!)
    exit(1)
}
let side = 1024
let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: side, pixelsHigh: side, bitsPerSample: 8, samplesPerPixel: 4,
                           hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
// the square macOS icons use: 824 px inside the 1024 px canvas
let tile = NSRect(x: 100, y: 100, width: 824, height: 824)
NSColor(red: 0.106, green: 0.106, blue: 0.122, alpha: 1).setFill()
NSBezierPath(roundedRect: tile, xRadius: 185, yRadius: 185).fill()
// the logo, tinted: drawn into its own layer, then filled with the accent through sourceIn
let w: CGFloat = 480, h = w * 7962.99 / 7259.26
let dest = NSRect(x: 512 - w / 2, y: 512 - h / 2, width: w, height: h)
let tinted = NSImage(size: dest.size)
tinted.lockFocus()
logo.draw(in: NSRect(origin: .zero, size: dest.size))
NSColor(red: 0.145, green: 0.761, blue: 0.784, alpha: 1).setFill()
NSRect(origin: .zero, size: dest.size).fill(using: .sourceIn)
tinted.unlockFocus()
tinted.draw(in: dest)
NSGraphicsContext.restoreGraphicsState()
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: args[2]))
