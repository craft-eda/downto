-- A generic map names a generic function by its designator, which can be an
-- operator symbol, in any case of its letters (LRM 6.5.4, 6.5.7.1, 4.2.1). The
-- function is then the actual, and the default <> is not looked up: BIT_VECTOR
-- has no "+". Without an association the default is the "+" that is visible.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   constant c1 : integer = 12
-- CHECK-NEXT:   constant c2 : integer = 12
-- CHECK-NEXT:   constant c3 : integer = 7
-- CHECK-NEXT:   constant c4 : bit_vector(3 downto 0) = "0100" (3 downto 0)
-- CHECK-NEXT:   constant c5 : integer = 2
-- CHECK-NEXT:   constant c6 : integer = 12
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package ops is
  generic (type t; function "+"(l, r : t) return t is <>);
  function sum(a, b : t) return t;
end package;
package body ops is
  function sum(a, b : t) return t is
  begin
    return a + b;
  end function;
end package body;
package words is
  generic (type t; function "mod"(l, r : t) return t; function "-"(l, r : t) return t);
  function f(a, b : t) return t;
end package;
package body words is
  function f(a, b : t) return t is
  begin
    return (a mod b) - b;
  end function;
end package body;
entity top is
end entity;
architecture rtl of top is
  function twice
    generic (type t; function "+"(l, r : t) return t)
    parameter (a : t) return t is
  begin
    return a + a;
  end function;
  package named is new work.ops generic map (t => integer, "+" => "*");
  package positional is new work.ops generic map (integer, "*");
  package visible_plus is new work.ops generic map (t => integer);
  package bits is new work.ops generic map ("+" => "and", t => bit_vector);
  package w is new work.words generic map (t => integer, "-" => "-", "MOD" => "/");
  function d is new twice generic map (t => integer, "+" => "+");
  constant c1 : integer := named.sum(3, 4);
  constant c2 : integer := positional.sum(3, 4);
  constant c3 : integer := visible_plus.sum(3, 4);
  constant c4 : bit_vector(3 downto 0) := bits.sum("0110", "1100");
  constant c5 : integer := w.f(21, 4) + 1;
  constant c6 : integer := d(6);
begin
end architecture;
