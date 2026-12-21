-- An integer literal converts to INTEGER but never to REAL, so F of
-- INTEGER is the only candidate (LRM 9.3.6, 12.5). Both reference tools
-- accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 122..126 f(1) : std.standard.integer via work.p.f[1]
-- CHECK-NEXT: 124..125 1 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function f (x : integer) return integer;
  function f (x : real) return integer;
  constant c : integer := f(1);
end;
