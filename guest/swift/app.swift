@_silgen_name("show") func show(_ n: Int32)
protocol HasArea { func area() -> Int32 }
struct Square: HasArea { var side: Int32; func area() -> Int32 { side * side } }
struct Oblong: HasArea { var w: Int32; var h: Int32; func area() -> Int32 { w * h } }
enum Size { case small, large }
func classify(_ n: Int32) -> Size { if n < 20 { return .small }; return .large }
func twice<S: HasArea>(_ s: S) -> Int32 { s.area() * 2 }
@_cdecl("swift_main") public func swiftMain() {
  var total: Int32 = 0, i: Int32 = 1
  while i < 11 { total += Square(side: i).area(); i += 1 }
  show(total)
  show(twice(Oblong(w: 3, h: 7)))
  switch classify(42) { case .small: show(1); case .large: show(2) }
}
