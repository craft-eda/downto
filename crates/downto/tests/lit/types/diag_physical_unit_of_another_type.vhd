-- A secondary unit is defined by a multiple of a unit of the same type
-- (LRM 5.2.4.1).
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.a : physical range 0 to 1000 units (ua)
-- CHECK-NEXT: implicit "=" [work.p.a, work.p.a return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.a, work.p.a return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.a, work.p.a return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.a, work.p.a return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.a, work.p.a return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.a, work.p.a return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.a, work.p.a return work.p.a]
-- CHECK-NEXT: implicit maximum [work.p.a, work.p.a return work.p.a]
-- CHECK-NEXT: implicit to_string [work.p.a return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.a, work.p.a return work.p.a]
-- CHECK-NEXT: implicit "-" [work.p.a, work.p.a return work.p.a]
-- CHECK-NEXT: implicit "+" [work.p.a return work.p.a]
-- CHECK-NEXT: implicit "-" [work.p.a return work.p.a]
-- CHECK-NEXT: implicit "abs" [work.p.a return work.p.a]
-- CHECK-NEXT: implicit "*" [work.p.a, std.standard.integer return work.p.a]
-- CHECK-NEXT: implicit "*" [work.p.a, std.standard.real return work.p.a]
-- CHECK-NEXT: implicit "*" [std.standard.integer, work.p.a return work.p.a]
-- CHECK-NEXT: implicit "*" [std.standard.real, work.p.a return work.p.a]
-- CHECK-NEXT: implicit "/" [work.p.a, std.standard.integer return work.p.a]
-- CHECK-NEXT: implicit "/" [work.p.a, std.standard.real return work.p.a]
-- CHECK-NEXT: implicit "/" [work.p.a, work.p.a return universal_integer]
-- CHECK-NEXT: implicit "mod" [work.p.a, work.p.a return work.p.a]
-- CHECK-NEXT: implicit "rem" [work.p.a, work.p.a return work.p.a]
-- CHECK-NEXT: unit work.p.ua : work.p.a
-- CHECK-NEXT: type work.p.b : physical range 0 to 1000 units (ub, vb)
-- CHECK-NEXT: implicit "=" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.b, work.p.b return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.b, work.p.b return work.p.b]
-- CHECK-NEXT: implicit maximum [work.p.b, work.p.b return work.p.b]
-- CHECK-NEXT: implicit to_string [work.p.b return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.b, work.p.b return work.p.b]
-- CHECK-NEXT: implicit "-" [work.p.b, work.p.b return work.p.b]
-- CHECK-NEXT: implicit "+" [work.p.b return work.p.b]
-- CHECK-NEXT: implicit "-" [work.p.b return work.p.b]
-- CHECK-NEXT: implicit "abs" [work.p.b return work.p.b]
-- CHECK-NEXT: implicit "*" [work.p.b, std.standard.integer return work.p.b]
-- CHECK-NEXT: implicit "*" [work.p.b, std.standard.real return work.p.b]
-- CHECK-NEXT: implicit "*" [std.standard.integer, work.p.b return work.p.b]
-- CHECK-NEXT: implicit "*" [std.standard.real, work.p.b return work.p.b]
-- CHECK-NEXT: implicit "/" [work.p.b, std.standard.integer return work.p.b]
-- CHECK-NEXT: implicit "/" [work.p.b, std.standard.real return work.p.b]
-- CHECK-NEXT: implicit "/" [work.p.b, work.p.b return universal_integer]
-- CHECK-NEXT: implicit "mod" [work.p.b, work.p.b return work.p.b]
-- CHECK-NEXT: implicit "rem" [work.p.b, work.p.b return work.p.b]
-- CHECK-NEXT: unit work.p.ub : work.p.b
-- CHECK-NEXT: unit work.p.vb : work.p.b
-- CHECK-NEXT: t.vhd:138..140: error[DT0314]: unit ua is not a unit of the type that declares vb
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type a is range 0 to 1000
    units
      ua;
    end units;
  type b is range 0 to 1000
    units
      ub;
      vb = 10 ua;
    end units;
end;
