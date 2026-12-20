-- The range of a physical type definition must be an integer range
-- (LRM 5.2.4.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.d : physical range 0.0 to 1.0 units (u)
-- CHECK-NEXT: implicit "=" [work.p.d, work.p.d return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.d, work.p.d return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.d, work.p.d return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.d, work.p.d return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.d, work.p.d return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.d, work.p.d return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.d, work.p.d return work.p.d]
-- CHECK-NEXT: implicit maximum [work.p.d, work.p.d return work.p.d]
-- CHECK-NEXT: implicit to_string [work.p.d return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.d, work.p.d return work.p.d]
-- CHECK-NEXT: implicit "-" [work.p.d, work.p.d return work.p.d]
-- CHECK-NEXT: implicit "+" [work.p.d return work.p.d]
-- CHECK-NEXT: implicit "-" [work.p.d return work.p.d]
-- CHECK-NEXT: implicit "abs" [work.p.d return work.p.d]
-- CHECK-NEXT: implicit "*" [work.p.d, std.standard.integer return work.p.d]
-- CHECK-NEXT: implicit "*" [work.p.d, std.standard.real return work.p.d]
-- CHECK-NEXT: implicit "*" [std.standard.integer, work.p.d return work.p.d]
-- CHECK-NEXT: implicit "*" [std.standard.real, work.p.d return work.p.d]
-- CHECK-NEXT: implicit "/" [work.p.d, std.standard.integer return work.p.d]
-- CHECK-NEXT: implicit "/" [work.p.d, std.standard.real return work.p.d]
-- CHECK-NEXT: implicit "/" [work.p.d, work.p.d return universal_integer]
-- CHECK-NEXT: implicit "mod" [work.p.d, work.p.d return work.p.d]
-- CHECK-NEXT: implicit "rem" [work.p.d, work.p.d return work.p.d]
-- CHECK-NEXT: unit work.p.u : work.p.d
-- CHECK-NEXT: t.vhd:31..41: error[DT0312]: the range of a physical type must have integer bounds
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type d is range 0.0 to 1.0
    units
      u;
    end units;
end;
