# Macosity

An experiment in running macOS programs directly on Windows, in the spirit of Wine.
No virtual machine and no CPU emulation: it loads an Intel (x86_64) macOS program into
a Windows process and supplies its own versions of the macOS functions it calls.

**Very early.** It runs the small test programs in `guest/`. It does not run
downloaded Mac apps, ordinary Swift programs, or Apple's iOS Simulator.

## Try it

You need Rust for Windows (with the Visual Studio C++ tools) and Git Bash.
The Objective-C and Swift programs also need Swift for Windows from swift.org.

```sh
sh build.sh
./build/maclayer.exe build/hello-mac
./build/maclayer.exe build/counter-mac
./build/maclayer.exe build/objects-mac
./build/maclayer.exe build/shapes-plain-mac   # Objective-C
./build/maclayer.exe build/swift-plain-mac    # Swift
```

Add `-v` before the program name to see each loading step.

## What is here

| File | Purpose |
|---|---|
| `src/main.rs` | Reads the macOS program file, places it in memory and starts it |
| `src/libsystem.rs` | Basic functions such as `printf` and `malloc` |
| `src/objc.rs` | A small Objective-C runtime |
| `src/appkit.rs` | `NSWindow`, `NSButton`, `NSTextField` and others, using Windows controls |
| `guest/` | macOS test programs, and lists of the library functions they link to |

## Known limits

- Intel programs with chained fixups only. No universal or Apple silicon files.
- Swift works only with `guest/swift/Mini.swift`, a tiny stand-in for Swift's library. It has whole
  numbers, structs, enums, protocols and generics, but no text, arrays, classes or SwiftUI.
- Classes whose fields would have to be moved at startup are refused.
- Objects are never freed.
- Windows cannot be resized.
- The test programs have not been run on a real Mac.

No Apple code or SDK files are included or needed. Please keep it that way.
