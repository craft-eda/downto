-- An alias of a type denotes the type, and also aliases its predefined
-- operations and literals (LRM 6.6.3).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.color : enumeration (red, green)
-- CHECK-NEXT: implicit "=" [work.p.color, work.p.color return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.color, work.p.color return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.color, work.p.color return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.color, work.p.color return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.color, work.p.color return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.color, work.p.color return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.color, work.p.color return work.p.color]
-- CHECK-NEXT: implicit maximum [work.p.color, work.p.color return work.p.color]
-- CHECK-NEXT: implicit to_string [work.p.color return std.standard.string]
-- CHECK-NEXT: literal work.p.red : work.p.color
-- CHECK-NEXT: literal work.p.green : work.p.color
-- CHECK-NEXT: alias work.p.hue : type work.p.color
-- CHECK-NEXT: brings red green "=" "/=" "<" "<=" ">" ">=" minimum maximum to_string
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green);
  alias hue is color;
end;
