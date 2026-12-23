# Macosity

An experiment in running macOS programs directly on Windows, in the spirit of Wine.
No virtual machine and no CPU emulation: it loads an Intel (x86_64) macOS program into
a Windows process and supplies its own versions of the macOS functions it calls.

**Very early.** It runs the two small test programs in `guest/`. It does not run
downloaded Mac apps, Swift programs, or Apple's iOS Simulator.

## Try it

You need Rust for Windows (with the Visual Studio C++ tools) and Git Bash.

```sh
sh build.sh
./build/maclayer.exe build/hello-mac
./build/maclayer.exe build/counter-mac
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
- Classes must be created while the program runs. Classes compiled into the file are not read yet.
- Objects are never freed.
- Windows cannot be resized.
- The test programs have not been run on a real Mac.

No Apple code or SDK files are included or needed. Please keep it that way.
