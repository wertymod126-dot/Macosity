#!/bin/sh
# Builds the macOS test programs and the Windows loader into build/
set -e
cd "$(dirname "$0")"; mkdir -p build
LLD="$(rustc --print sysroot | tr '\\' '/')/lib/rustlib/x86_64-pc-windows-msvc/bin/gcc-ld/ld64.lld.exe"
mac() { # name, libraries and linker options...
  n=$1; shift
  # RUSTC_BOOTSTRAP allows the unstable "no standard library at all" mode on stable Rust.
  RUSTC_BOOTSTRAP=1 rustc --edition 2021 --target x86_64-apple-darwin --crate-type lib -C panic=abort -C opt-level=0 -C overflow-checks=off --emit obj -o build/$n.o guest/$n.rs
  "$LLD" -arch x86_64 -platform_version macos 13.0 13.0 -fixup_chains -o build/$n-mac build/$n.o "$@"
  rm build/$n.o
}
mac hello guest/libSystem.tbd
mac counter guest/libSystem.tbd guest/libobjc.tbd guest/AppKit.tbd
# The same program with each of the two method list formats.
mac objects guest/libSystem.tbd guest/libobjc.tbd guest/CoreFoundation.tbd -no_objc_relative_method_lists
mv build/objects-mac build/objects-full-mac
mac objects guest/libSystem.tbd guest/libobjc.tbd guest/CoreFoundation.tbd -objc_relative_method_lists

# These need the compilers that come with Swift for Windows, so they are skipped without it.
SWIFT=$(ls -d "$(cygpath -u "$LOCALAPPDATA")"/Programs/Swift/Toolchains/*/usr/bin 2>/dev/null | tail -1)
if [ -n "$SWIFT" ]; then
  libs="guest/libSystem.tbd guest/libobjc.tbd guest/CoreFoundation.tbd guest/Foundation.tbd"
  clang() { "$SWIFT/clang.exe" -target x86_64-apple-macos13 -Wall -c "$@"; }
  link() { "$LLD" -arch x86_64 -platform_version macos 13.0 13.0 -fixup_chains "$@"; }
  swift() {
    "$SWIFT/swift-frontend.exe" -target x86_64-apple-macos13 -enable-experimental-feature Embedded -wmo \
      -disable-implicit-concurrency-module-import -disable-implicit-string-processing-module-import "$@"
  }
  # Our own tiny stand-in for the Swift library, then an app that uses it.
  swift -emit-module -parse-stdlib -module-name Swift guest/swift/Mini.swift -o build/Swift.swiftmodule
  clang -O2 guest/swift/glue.c -o build/glue.o
  # Each app is built twice: plain, and optimised.
  for o in plain fast; do
    if [ $o = plain ]; then c=-O0 s=-Onone; else c=-O2 s=-O; fi
    clang -fobjc-arc $c guest/shapes.m -o build/shapes.o
    link -o build/shapes-$o-mac build/shapes.o $libs
    swift -c $s -parse-as-library -module-name App -I build guest/swift/app.swift -o build/app.o
    link -o build/swift-$o-mac build/app.o build/glue.o $libs
  done
  rm build/*.o build/Swift.swiftmodule
else
  echo "Swift for Windows not found: skipping the Objective-C and Swift apps"
fi

# The manifest asks Windows for its modern button style.
rustc --edition 2021 -O -o build/maclayer.exe src/main.rs -C link-arg=/MANIFEST:EMBED \
  -C "link-arg=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'"
rm -f build/maclayer.pdb
