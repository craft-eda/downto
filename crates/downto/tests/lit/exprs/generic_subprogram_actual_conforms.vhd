-- Each subprogram actual conforms to its formal once the default class
-- and mode of the formal's parameters are applied (LRM 4.2.2.1, 4.10),
-- and to_string and the alias plus are found by profile. The alias
-- actual is deferred. NVC 1.23.1 accepts it; GHDL 6.1.0 counts the
-- interface "+" and the predefined one as an overload and rejects it.
-- RUN: downto exprs --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: 947..951 plus : deferred (association)
-- CHECK-NEXT: 1047..1064 i1.g(1) + i2.g(2) : std.standard.integer via implicit "+" [std.standard.integer, std.standard.integer] of std.standard.integer
-- CHECK-NEXT: 1047..1054 i1.g(1) : std.standard.integer via work.u.i1.g
-- CHECK-NEXT: 1052..1053 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 1057..1064 i2.g(2) : std.standard.integer via work.u.i2.g
-- CHECK-NEXT: 1062..1063 2 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (
    function f(constant x : in integer) return integer;
    procedure p(x : inout integer);
    procedure q(signal s : in bit);
    function img(x : integer) return string;
    function "+"(l, r : integer) return integer
  );
  function g(x : integer) return integer;
end package;
package body gp is
  function g(x : integer) return integer is begin return f(x) + 1; end;
end package body;
package fs is
  function f(x : natural) return natural;
  procedure p(variable x : inout natural);
  procedure q(signal s : bit);
  alias plus is "+"[integer, integer return integer];
end package;
package body fs is
  function f(x : natural) return natural is begin return x; end;
  procedure p(variable x : inout natural) is begin x := x + 1; end;
  procedure q(signal s : bit) is begin end;
end package body;
use work.fs.all;
package u is
  package i1 is new work.gp generic map (f => f, p => p, q => q, img => to_string, "+" => plus);
  package i2 is new work.gp generic map (f, p, q, to_string, "+");
  constant c : integer := i1.g(1) + i2.g(2);
end package;
