-- A floating type gets the arithmetic operators except mod and rem
-- (LRM 9.2.7), exponentiation with an INTEGER right operand (9.2.8) and
-- TO_STRING; the digits and format forms of TO_STRING belong to REAL only.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.volts : floating range -5.0 to 5.0
-- CHECK-NEXT: implicit "=" [work.p.volts, work.p.volts return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.volts, work.p.volts return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.volts, work.p.volts return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.volts, work.p.volts return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.volts, work.p.volts return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.volts, work.p.volts return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.volts, work.p.volts return work.p.volts]
-- CHECK-NEXT: implicit maximum [work.p.volts, work.p.volts return work.p.volts]
-- CHECK-NEXT: implicit to_string [work.p.volts return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.volts, work.p.volts return work.p.volts]
-- CHECK-NEXT: implicit "-" [work.p.volts, work.p.volts return work.p.volts]
-- CHECK-NEXT: implicit "+" [work.p.volts return work.p.volts]
-- CHECK-NEXT: implicit "-" [work.p.volts return work.p.volts]
-- CHECK-NEXT: implicit "abs" [work.p.volts return work.p.volts]
-- CHECK-NEXT: implicit "*" [work.p.volts, work.p.volts return work.p.volts]
-- CHECK-NEXT: implicit "/" [work.p.volts, work.p.volts return work.p.volts]
-- CHECK-NEXT: implicit "**" [work.p.volts, std.standard.integer return work.p.volts]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type volts is range -5.0 to 5.0;
end;
