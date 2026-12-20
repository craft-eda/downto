-- Bounds that are universal or REAL expressions make a floating type
-- (LRM 5.2.5.1).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.top : std.standard.real
-- CHECK-NEXT: type work.p.freq : floating range 0.0 to top
-- CHECK-NEXT: implicit "=" [work.p.freq, work.p.freq return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.freq, work.p.freq return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.freq, work.p.freq return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.freq, work.p.freq return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.freq, work.p.freq return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.freq, work.p.freq return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.freq, work.p.freq return work.p.freq]
-- CHECK-NEXT: implicit maximum [work.p.freq, work.p.freq return work.p.freq]
-- CHECK-NEXT: implicit to_string [work.p.freq return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.freq, work.p.freq return work.p.freq]
-- CHECK-NEXT: implicit "-" [work.p.freq, work.p.freq return work.p.freq]
-- CHECK-NEXT: implicit "+" [work.p.freq return work.p.freq]
-- CHECK-NEXT: implicit "-" [work.p.freq return work.p.freq]
-- CHECK-NEXT: implicit "abs" [work.p.freq return work.p.freq]
-- CHECK-NEXT: implicit "*" [work.p.freq, work.p.freq return work.p.freq]
-- CHECK-NEXT: implicit "/" [work.p.freq, work.p.freq return work.p.freq]
-- CHECK-NEXT: implicit "**" [work.p.freq, std.standard.integer return work.p.freq]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant top : real := 1.5e3;
  type freq is range 0.0 to top;
end;
