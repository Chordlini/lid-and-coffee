// Renders the Lid & Coffee app icon: a steaming cup resting on a closed laptop.
// Usage: swift scripts/make-icon.swift assets/icon.png
import AppKit

let size: CGFloat = 1024
let out = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "icon.png"

let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(size), pixelsHigh: Int(size),
                           bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false,
                           colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
let ctx = NSGraphicsContext.current!.cgContext

func rgb(_ r: CGFloat, _ g: CGFloat, _ b: CGFloat, _ a: CGFloat = 1) -> CGColor {
    CGColor(srgbRed: r / 255, green: g / 255, blue: b / 255, alpha: a)
}
let space = CGColorSpace(name: CGColorSpace.sRGB)!

// macOS squircle tile (824pt inside a 1024 canvas)
let inset: CGFloat = 100
let tile = CGRect(x: inset, y: inset, width: size - inset * 2, height: size - inset * 2)
let tilePath = CGPath(roundedRect: tile, cornerWidth: 185, cornerHeight: 185, transform: nil)

// Drop shadow
ctx.saveGState()
ctx.setShadow(offset: CGSize(width: 0, height: -14), blur: 36, color: rgb(0, 0, 0, 0.35))
ctx.addPath(tilePath); ctx.setFillColor(rgb(30, 20, 18)); ctx.fillPath()
ctx.restoreGState()

// Background: midnight to espresso
ctx.saveGState()
ctx.addPath(tilePath); ctx.clip()
let bg = CGGradient(colorsSpace: space, colors: [rgb(28, 27, 54), rgb(58, 34, 30), rgb(112, 58, 36)] as CFArray,
                    locations: [0, 0.6, 1])!
ctx.drawLinearGradient(bg, start: CGPoint(x: 0, y: tile.maxY), end: CGPoint(x: 0, y: tile.minY), options: [])

// Warm glow behind the cup
let glow = CGGradient(colorsSpace: space, colors: [rgb(255, 170, 90, 0.45), rgb(255, 170, 90, 0)] as CFArray,
                      locations: [0, 1])!
ctx.drawRadialGradient(glow, startCenter: CGPoint(x: 512, y: 470), startRadius: 0,
                       endCenter: CGPoint(x: 512, y: 470), endRadius: 380, options: [])

// Stars
let stars: [(CGFloat, CGFloat, CGFloat)] = [(230, 800, 7), (300, 720, 4), (790, 810, 6), (720, 740, 4),
                                            (840, 680, 3), (190, 650, 3), (620, 845, 4)]
for (x, y, r) in stars {
    ctx.setFillColor(rgb(255, 240, 210, 0.85))
    ctx.fillEllipse(in: CGRect(x: x - r, y: y - r, width: r * 2, height: r * 2))
}

// Crescent moon
ctx.saveGState()
ctx.addRect(tile)
ctx.addEllipse(in: CGRect(x: 738, y: 682, width: 108, height: 108))
ctx.clip(using: .evenOdd)
ctx.setShadow(offset: .zero, blur: 30, color: rgb(255, 220, 150, 0.6))
ctx.setFillColor(rgb(255, 226, 160))
ctx.fillEllipse(in: CGRect(x: 700, y: 655, width: 120, height: 120))
ctx.restoreGState()

// Closed laptop (the "saucer")
let lidRect = CGRect(x: 240, y: 268, width: 544, height: 46)
let lidPath = CGPath(roundedRect: lidRect, cornerWidth: 20, cornerHeight: 20, transform: nil)
ctx.saveGState()
ctx.setShadow(offset: CGSize(width: 0, height: -10), blur: 24, color: rgb(0, 0, 0, 0.45))
ctx.addPath(lidPath); ctx.setFillColor(rgb(180, 184, 196)); ctx.fillPath()
ctx.restoreGState()
ctx.saveGState()
ctx.addPath(lidPath); ctx.clip()
let alu = CGGradient(colorsSpace: space, colors: [rgb(236, 238, 244), rgb(160, 164, 178)] as CFArray, locations: [0, 1])!
ctx.drawLinearGradient(alu, start: CGPoint(x: 0, y: lidRect.maxY), end: CGPoint(x: 0, y: lidRect.minY), options: [])
ctx.restoreGState()
// Hinge seam and notch
ctx.setFillColor(rgb(110, 114, 128))
ctx.fill(CGRect(x: 256, y: 286, width: 512, height: 4))
let notch = CGPath(roundedRect: CGRect(x: 462, y: 268, width: 100, height: 12), cornerWidth: 6, cornerHeight: 6, transform: nil)
ctx.addPath(notch); ctx.setFillColor(rgb(120, 124, 138)); ctx.fillPath()

// Cup body
let cup = CGMutablePath()
cup.move(to: CGPoint(x: 345, y: 560))
cup.addLine(to: CGPoint(x: 645, y: 560))
cup.addCurve(to: CGPoint(x: 560, y: 318), control1: CGPoint(x: 645, y: 430), control2: CGPoint(x: 615, y: 340))
cup.addLine(to: CGPoint(x: 430, y: 318))
cup.addCurve(to: CGPoint(x: 345, y: 560), control1: CGPoint(x: 375, y: 340), control2: CGPoint(x: 345, y: 430))
cup.closeSubpath()

// Handle
ctx.setStrokeColor(rgb(250, 244, 234))
ctx.setLineWidth(30)
ctx.addEllipse(in: CGRect(x: 595, y: 405, width: 120, height: 110))
ctx.strokePath()

ctx.saveGState()
ctx.setShadow(offset: CGSize(width: 0, height: -6), blur: 18, color: rgb(0, 0, 0, 0.3))
ctx.addPath(cup); ctx.setFillColor(rgb(250, 244, 234)); ctx.fillPath()
ctx.restoreGState()
ctx.saveGState()
ctx.addPath(cup); ctx.clip()
let porcelain = CGGradient(colorsSpace: space, colors: [rgb(255, 252, 246), rgb(222, 208, 190)] as CFArray, locations: [0, 1])!
ctx.drawLinearGradient(porcelain, start: CGPoint(x: 345, y: 0), end: CGPoint(x: 645, y: 0), options: [])
ctx.restoreGState()

// Coffee surface
ctx.setFillColor(rgb(92, 52, 30))
ctx.fillEllipse(in: CGRect(x: 360, y: 538, width: 270, height: 38))
ctx.setFillColor(rgb(160, 98, 56, 0.8))
ctx.fillEllipse(in: CGRect(x: 420, y: 550, width: 110, height: 14))

// Steam
ctx.setLineCap(.round)
ctx.setLineWidth(22)
for (i, x) in [425.0, 495.0, 565.0].enumerated() {
    let x = CGFloat(x)
    let top: CGFloat = i == 1 ? 790 : 740
    let s = CGMutablePath()
    s.move(to: CGPoint(x: x, y: 605))
    s.addCurve(to: CGPoint(x: x, y: top),
               control1: CGPoint(x: x - 45, y: 655 + (top - 605) * 0.2),
               control2: CGPoint(x: x + 45, y: top - 70))
    ctx.setStrokeColor(rgb(255, 246, 232, i == 1 ? 0.9 : 0.65))
    ctx.addPath(s); ctx.strokePath()
}

ctx.restoreGState()

// Subtle top highlight on the tile edge
ctx.saveGState()
ctx.addPath(tilePath)
ctx.setStrokeColor(rgb(255, 255, 255, 0.10)); ctx.setLineWidth(4); ctx.strokePath()
ctx.restoreGState()

NSGraphicsContext.current = nil
try! rep.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: out))
print("wrote \(out)")
