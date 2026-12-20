-- A descending range is still an integer type definition (LRM 5.2.3.1).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.down : integer range 10 downto -10
-- CHECK-NEXT: implicit "=" [work.p.down, work.p.down return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.down, work.p.down return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.down, work.p.down return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.down, work.p.down return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.down, work.p.down return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.down, work.p.down return std.standard.boolean]
-- CHECK-NEXT: implicit minimum [work.p.down, work.p.down return work.p.down]
-- CHECK-NEXT: implicit maximum [work.p.down, work.p.down return work.p.down]
-- CHECK-NEXT: implicit to_string [work.p.down return std.standard.string]
-- CHECK-NEXT: implicit "+" [work.p.down, work.p.down return work.p.down]
-- CHECK-NEXT: implicit "-" [work.p.down, work.p.down return work.p.down]
-- CHECK-NEXT: implicit "+" [work.p.down return work.p.down]
-- CHECK-NEXT: implicit "-" [work.p.down return work.p.down]
-- CHECK-NEXT: implicit "abs" [work.p.down return work.p.down]
-- CHECK-NEXT: implicit "*" [work.p.down, work.p.down return work.p.down]
-- CHECK-NEXT: implicit "/" [work.p.down, work.p.down return work.p.down]
-- CHECK-NEXT: implicit "mod" [work.p.down, work.p.down return work.p.down]
-- CHECK-NEXT: implicit "rem" [work.p.down, work.p.down return work.p.down]
-- CHECK-NEXT: implicit "**" [work.p.down, std.standard.integer return work.p.down]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type down is range 10 downto -10;
end;
