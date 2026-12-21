-- The signature in an entity designator matches exactly one subprogram
-- (LRM 7.2, 4.5.3); both reference tools reject one that matches none.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: 147..148 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: t.vhd:99..106: error[DT0331]: no subprogram or enumeration literal f of this declarative part matches the signature
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  attribute latency : natural;
  function f (a : integer) return integer;
  attribute latency of f [bit return integer] : function is 2;
end;
