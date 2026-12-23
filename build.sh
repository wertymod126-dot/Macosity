#!/bin/sh
# Builds the macOS test programs and the Windows loader into build/
set -e
cd "$(dirname "$0")"; mkdir -p build
LLD="$(rustc --print sysroot | tr '\\' '/')/lib/rustlib/x86_64-pc-windows-msvc/bin/gcc-ld/ld64.lld.exe"
mac() { # name, libraries...
  n=$1; shift
  # RUSTC_BOOTSTRAP allows the unstable "no standard library at all" mode on stable Rust.
  RUSTC_BOOTSTRAP=1 rustc --edition 2021 --target x86_64-apple-darwin --crate-type lib -C panic=abort -C opt-level=0 -C overflow-checks=off --emit obj -o build/$n.o guest/$n.rs
  "$LLD" -arch x86_64 -platform_version macos 13.0 13.0 -fixup_chains -o build/$n-mac build/$n.o "$@"
  rm build/$n.o
}
mac hello guest/libSystem.tbd
mac counter guest/libSystem.tbd guest/libobjc.tbd guest/AppKit.tbd
# The manifest asks Windows for its modern button style.
rustc --edition 2021 -O -o build/maclayer.exe src/main.rs -C link-arg=/MANIFEST:EMBED \
  -C "link-arg=/MANIFESTDEPENDENCY:type='win32' name='Microsoft.Windows.Common-Controls' version='6.0.0.0' processorArchitecture='*' publicKeyToken='6595b64144ccf1df' language='*'"
rm -f build/maclayer.pdb
