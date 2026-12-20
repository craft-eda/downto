-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.color : enumeration (red, green, blue)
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
-- CHECK-NEXT: literal work.p.blue : work.p.color
-- CHECK-NEXT: type work.p.level : enumeration (low, mid, high)
-- CHECK-NEXT: implicit "=" [work.p.level, work.p.level return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.level, work.p.level return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.level, work.p.level return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.level, work.p.level return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.level, work.p.level return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.level, work.p.level return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.level, work.p.level return work.p.level]
-- CHECK-NEXT: implicit maximum [work.p.level, work.p.level return work.p.level]
-- CHECK-NEXT: implicit to_string [work.p.level return std.standard.string]
-- CHECK-NEXT: literal work.p.low : work.p.level
-- CHECK-NEXT: literal work.p.mid : work.p.level
-- CHECK-NEXT: literal work.p.high : work.p.level
-- CHECK-NEXT: subtype work.p.warm : work.p.color range low to mid
-- CHECK-NEXT: t.vhd:113..123: error[DT0309]: the range constraint is a range of level, but must be of color
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green, blue);
  type level is (low, mid, high);
  subtype warm is color range low to mid;
end;
