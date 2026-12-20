-- A physical type multiplies and divides by INTEGER and REAL in both
-- orders, divides by itself to a universal integer and takes mod and rem
-- (LRM 9.2.7); it has no exponentiation. TO_STRING with a unit is TIME's.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.distance : physical range 0 to 1e9 units (nm, um, mm)
-- CHECK-NEXT: implicit "=" [work.p.distance, work.p.distance return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.distance, work.p.distance return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.distance, work.p.distance return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.distance, work.p.distance return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.distance, work.p.distance return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.distance, work.p.distance return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.distance, work.p.distance return work.p.distance]
-- CHECK-NEXT: implicit maximum [work.p.distance, work.p.distance return work.p.distance]
-- CHECK-NEXT: implicit to_string [work.p.distance return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.distance, work.p.distance return work.p.distance]
-- CHECK-NEXT: implicit "-" [work.p.distance, work.p.distance return work.p.distance]
-- CHECK-NEXT: implicit "+" [work.p.distance return work.p.distance]
-- CHECK-NEXT: implicit "-" [work.p.distance return work.p.distance]
-- CHECK-NEXT: implicit "abs" [work.p.distance return work.p.distance]
-- CHECK-NEXT: implicit "*" [work.p.distance, std.standard.integer return work.p.distance]
-- CHECK-NEXT: implicit "*" [work.p.distance, std.standard.real return work.p.distance]
-- CHECK-NEXT: implicit "*" [std.standard.integer, work.p.distance return work.p.distance]
-- CHECK-NEXT: implicit "*" [std.standard.real, work.p.distance return work.p.distance]
-- CHECK-NEXT: implicit "/" [work.p.distance, std.standard.integer return work.p.distance]
-- CHECK-NEXT: implicit "/" [work.p.distance, std.standard.real return work.p.distance]
-- CHECK-NEXT: implicit "/" [work.p.distance, work.p.distance return universal_integer]
-- CHECK-NEXT: implicit "mod" [work.p.distance, work.p.distance return work.p.distance]
-- CHECK-NEXT: implicit "rem" [work.p.distance, work.p.distance return work.p.distance]
-- CHECK-NEXT: unit work.p.nm : work.p.distance
-- CHECK-NEXT: unit work.p.um : work.p.distance
-- CHECK-NEXT: unit work.p.mm : work.p.distance
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type distance is range 0 to 1e9
    units
      nm;
      um = 1000 nm;
      mm = 1000 um;
    end units;
end;
