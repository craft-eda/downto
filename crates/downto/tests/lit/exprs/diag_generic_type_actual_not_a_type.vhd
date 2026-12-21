-- The actual of a generic type is a subtype indication (LRM 6.5.7.2);
-- WIDTH is a constant. The other actuals depend on t and are deferred,
-- not reported again. NVC and GHDL reject it.
-- RUN: not downto exprs --unit work.u t.vhd 2>&1 | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 214..215 3 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 263..268 WIDTH : error
-- CHECK-NEXT: 275..276 0 : deferred (association)
-- CHECK-NEXT: 287..288 2 : deferred (association)
-- CHECK-NEXT: 301..304 "-" : deferred (association)
-- CHECK-NEXT: t.vhd:263..268: error[DT0350]: the actual of a generic type must denote a type or subtype, and width does not (LRM 6.5.7.2)
-- CHECK-NOT: error
-- FILE: t.vhd
package gp is
  generic (
    type t;
    K : t;
    LIMIT : natural;
    function combine(a, b : t) return t;
    function "+"(a, b : t) return t is <>
  );
end package;
package u is
  constant WIDTH : natural := 3;
  package nt is new work.gp generic map (t => WIDTH, K => 0, LIMIT => 2, combine => "-");
end package;
