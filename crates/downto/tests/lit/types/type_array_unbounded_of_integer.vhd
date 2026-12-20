-- An unbounded one-dimensional array of a discrete element type gets
-- equality, ordering (LRM 9.2.3), concatenation in four forms (9.2.5),
-- binary MINIMUM and MAXIMUM, and the unary reductions MINIMUM and MAXIMUM
-- that return the element type (5.3.2.4).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.counts : array (std.standard.natural (base std.standard.integer) range <>) of std.standard.integer
-- CHECK-NEXT: implicit "=" [work.p.counts, work.p.counts return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.counts, work.p.counts return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.counts, work.p.counts return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.counts, work.p.counts return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.counts, work.p.counts return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.counts, work.p.counts return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.counts, work.p.counts return work.p.counts]
-- CHECK-NEXT: implicit "&" [work.p.counts, std.standard.integer return work.p.counts]
-- CHECK-NEXT: implicit "&" [std.standard.integer, work.p.counts return work.p.counts]
-- CHECK-NEXT: implicit "&" [std.standard.integer, std.standard.integer return work.p.counts]
-- CHECK-NEXT: implicit minimum [work.p.counts, work.p.counts return work.p.counts]
-- CHECK-NEXT: implicit maximum [work.p.counts, work.p.counts return work.p.counts]
-- CHECK-NEXT: implicit minimum [work.p.counts return std.standard.integer]
-- CHECK-NEXT: implicit maximum [work.p.counts return std.standard.integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type counts is array (natural range <>) of integer;
end;
