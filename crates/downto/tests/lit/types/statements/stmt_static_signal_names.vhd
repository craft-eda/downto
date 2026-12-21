-- Static signal names (LRM 8.1, 9.4.3): index expressions of a deferred
-- constant, a constant of a process, a pure function of a generic, a
-- range with static bounds, a value attribute, and an attribute signal
-- of a static signal name.
-- RUN: downto types pk.vhd t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: pk.vhd
package consts is
  constant late : natural;
end package consts;

package body consts is
  constant late : natural := 5;
end package body consts;

-- FILE: t.vhd
use work.consts.all;

entity e is
  generic (g : natural := 1);
end entity e;

architecture a of e is
  signal s : bit_vector(0 to 7);
  signal r : bit_vector(0 to 7);
  function twice(n : natural) return natural is
  begin
    return 2 * n;
  end function;
  procedure watch(signal x : in bit) is
  begin
    wait on x;
  end procedure;
begin
  p : process is
    constant c : natural := 3;
  begin
    wait on s(late), s(twice(g)), s(c to c + 1), s(r'length - 1), s(0)'delayed(1 ns);
    watch(s(twice(1)));
    wait;
  end process p;
end architecture a;
