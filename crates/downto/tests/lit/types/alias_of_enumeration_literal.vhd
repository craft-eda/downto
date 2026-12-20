-- An enumeration literal may be aliased with a parameterless signature.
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
-- CHECK-NEXT: alias work.p.r : work.p.red [return work.p.color]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green);
  alias r is red [return color];
end;
