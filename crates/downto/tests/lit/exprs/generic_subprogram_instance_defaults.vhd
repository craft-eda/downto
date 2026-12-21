-- A subprogram instance has the parameter list of its uninstantiated
-- subprogram (LRM 4.4), defaults and formal names included, so inc_i(3)
-- takes k from its default. Both reference tools accept it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 78..79 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 173..205 inc_i(3) + inc_i(k => 2, x => 3) : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 173..181 inc_i(3) : std.standard.integer via work.u.inc_i
-- CHECK-NEXT: 179..180 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 184..205 inc_i(k => 2, x => 3) : std.standard.integer via work.u.inc_i
-- CHECK-NEXT: 195..196 2 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 203..204 3 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package u is
  function inc generic (type t) parameter (x : t; k : integer := 1) return t;
  function inc_i is new inc generic map (t => integer);
  constant c : integer := inc_i(3) + inc_i(k => 2, x => 3);
end package;
