-- G(1 + 2) with G of INTEGER and of REAL: only the INTEGER "+" of
-- converted literals fits a parameter (LRM 9.3.6, 12.5). Both reference
-- tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 122..130 g(1 + 2) : std.standard.boolean via work.p.g[1]
-- CHECK-NEXT: 124..129 1 + 2 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 124..125 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 128..129 2 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function g (x : integer) return boolean;
  function g (x : real) return boolean;
  constant c : boolean := g(1 + 2);
end;
