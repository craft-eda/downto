-- An array of records has no ordering and no reductions: the element is
-- neither discrete nor scalar.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.pair : record (a, b)
-- CHECK-NEXT: implicit "=" [work.p.pair, work.p.pair return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.pair, work.p.pair return std.standard.boolean]
-- CHECK-NEXT: field work.p.pair.a : std.standard.integer
-- CHECK-NEXT: field work.p.pair.b : std.standard.integer
-- CHECK-NEXT: type work.p.pairs : array (std.standard.positive (base std.standard.integer) range <>) of work.p.pair
-- CHECK-NEXT: implicit "=" [work.p.pairs, work.p.pairs return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.pairs, work.p.pairs return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.pairs, work.p.pairs return work.p.pairs]
-- CHECK-NEXT: implicit "&" [work.p.pairs, work.p.pair return work.p.pairs]
-- CHECK-NEXT: implicit "&" [work.p.pair, work.p.pairs return work.p.pairs]
-- CHECK-NEXT: implicit "&" [work.p.pair, work.p.pair return work.p.pairs]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type pair is record a, b : integer; end record;
  type pairs is array (positive range <>) of pair;
end;
