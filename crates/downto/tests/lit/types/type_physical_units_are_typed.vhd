-- The primary and secondary units of a physical type are declarations of
-- that type (LRM 5.2.4.1).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.weight : physical range 0 to 1000000 units (g, kg, t)
-- CHECK-NEXT: implicit "=" [work.p.weight, work.p.weight return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.weight, work.p.weight return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.weight, work.p.weight return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.weight, work.p.weight return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.weight, work.p.weight return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.weight, work.p.weight return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.weight, work.p.weight return work.p.weight]
-- CHECK-NEXT: implicit maximum [work.p.weight, work.p.weight return work.p.weight]
-- CHECK-NEXT: implicit to_string [work.p.weight return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.weight, work.p.weight return work.p.weight]
-- CHECK-NEXT: implicit "-" [work.p.weight, work.p.weight return work.p.weight]
-- CHECK-NEXT: implicit "+" [work.p.weight return work.p.weight]
-- CHECK-NEXT: implicit "-" [work.p.weight return work.p.weight]
-- CHECK-NEXT: implicit "abs" [work.p.weight return work.p.weight]
-- CHECK-NEXT: implicit "*" [work.p.weight, std.standard.integer return work.p.weight]
-- CHECK-NEXT: implicit "*" [work.p.weight, std.standard.real return work.p.weight]
-- CHECK-NEXT: implicit "*" [std.standard.integer, work.p.weight return work.p.weight]
-- CHECK-NEXT: implicit "*" [std.standard.real, work.p.weight return work.p.weight]
-- CHECK-NEXT: implicit "/" [work.p.weight, std.standard.integer return work.p.weight]
-- CHECK-NEXT: implicit "/" [work.p.weight, std.standard.real return work.p.weight]
-- CHECK-NEXT: implicit "/" [work.p.weight, work.p.weight return universal_integer]
-- CHECK-NEXT: implicit "mod" [work.p.weight, work.p.weight return work.p.weight]
-- CHECK-NEXT: implicit "rem" [work.p.weight, work.p.weight return work.p.weight]
-- CHECK-NEXT: unit work.p.g : work.p.weight
-- CHECK-NEXT: unit work.p.kg : work.p.weight
-- CHECK-NEXT: unit work.p.t : work.p.weight
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type weight is range 0 to 1000000
    units
      g;
      kg = 1000 g;
      t = 1000 kg;
    end units;
end;
