-- With an INTEGER "+" imported, n = 1 + 2 must compare INTEGERs, so the
-- sum calls the imported operator; both reference tools do (FALSE at run
-- time).
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 131..132 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 160..169 n = 1 + 2 : std.standard.boolean via implicit "=" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 160..161 n : std.standard.integer
-- CHECK-NEXT: 164..169 1 + 2 : std.standard.integer via work.pk."+"
-- CHECK-NEXT: 164..165 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 168..169 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: work.pk package t.vhd
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package pk is
  function "+" (l, r : integer) return integer;
end package;
use work.pk.all;
package p is
  constant n : integer := 3;
  constant a : boolean := n = 1 + 2;
end;
