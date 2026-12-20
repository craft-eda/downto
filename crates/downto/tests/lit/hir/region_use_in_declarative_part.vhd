-- Use clauses in a declarative part take their place among its entries.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := 1
-- CHECK-NEXT: 1 use work.q.all
-- CHECK-NEXT: 2 constant b : (subtype integer) := 2
-- CHECK-NEXT: 3 use work.r.x, work.r.y
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := 1;
  use work.q.all;
  constant b : integer := 2;
  use work.r.x, work.r.y;
end package;
