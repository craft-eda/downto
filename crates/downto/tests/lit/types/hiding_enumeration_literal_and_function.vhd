-- An enumeration literal is a parameterless function for hiding purposes;
-- a function with a different result type is not its homograph.
-- RUN: downto types --overloads red t.vhd | FileCheck %s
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
-- CHECK-NEXT: literal work.p.red[1] : work.p.color
-- CHECK-NEXT: literal work.p.green : work.p.color
-- CHECK-NEXT: type work.p.light : enumeration (red, amber)
-- CHECK-NEXT: implicit "=" [work.p.light, work.p.light return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.light, work.p.light return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.light, work.p.light return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.light, work.p.light return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.light, work.p.light return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.light, work.p.light return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.light, work.p.light return work.p.light]
-- CHECK-NEXT: implicit maximum [work.p.light, work.p.light return work.p.light]
-- CHECK-NEXT: implicit to_string [work.p.light return std.standard.string]
-- CHECK-NEXT: literal work.p.red[2] : work.p.light
-- CHECK-NEXT: literal work.p.amber : work.p.light
-- CHECK-NEXT: function work.p.red[3] : [return std.standard.integer]
-- CHECK-NEXT: overloads red
-- CHECK-NEXT: visible work.p.red[1] [return work.p.color]
-- CHECK-NEXT: visible work.p.red[2] [return work.p.light]
-- CHECK-NEXT: visible work.p.red[3] [return std.standard.integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type color is (red, green);
  type light is (red, amber);
  function red return integer;
end;
