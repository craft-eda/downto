-- A subprogram instance has the profile of its uninstantiated subprogram
-- with each generic type replaced by its actual (LRM 4.4, 6.5.3):
-- ident_int takes and returns integer, ident_bit bit. Both reference
-- tools accept it.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 221..237 ident_int(3) + 1 : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 221..233 ident_int(3) : std.standard.integer via work.u.ident_int
-- CHECK-NEXT: 231..232 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 236..237 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 261..275 ident_bit('1') : std.standard.bit via work.u.ident_bit
-- CHECK-NEXT: 271..274 '1' : std.standard.bit via std.standard.'1'[1]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package u is
  function ident generic (type t) parameter (x : t) return t;
  function ident_int is new ident generic map (t => integer);
  function ident_bit is new ident generic map (t => bit);
  constant c : integer := ident_int(3) + 1;
  constant b : bit := ident_bit('1');
end package;
