-- A value the tool gives up on is unsupported, not an error: a warning that
-- says so, or one the design reports itself, is no cause (DS-12, DT-05).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK:   unknown 0: the value of generic n: unsupported, DT0600 at
-- CHECK-SAME: the value of generic n is not evaluated (limit) (in work.top(rtl))
-- CHECK-NEXT:   unknown 1: the subtype of port d: unsupported, DT0600 at
-- CHECK: warning[DT0408]: evaluation stopped
-- FILE: t.vhd
package kinds is
  function forever (n : natural) return natural;
end package;
package body kinds is
  function forever (n : natural) return natural is
    variable v : natural := n;
  begin
    assert n > 9 report "small" severity warning;
    loop
      v := (v + 1) mod 7;
    end loop;
    return v;
  end function;
end package body;
use work.kinds.all;
entity top is
  generic (
    n : natural := forever(3));
  port (
    d : in bit_vector(n downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
