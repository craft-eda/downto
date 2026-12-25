-- The deferred constant of a package instance that is a library unit has,
-- during elaboration, the value of its full declaration in the body of the
-- instance (LRM 4.8, 4.9, 14.4.2.9): k = 3 + 10 = 13. So have the constants
-- and functions of the body that read it: m = 14 and f = 13 + 14 + 4 = 31.
-- RUN: downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   constant c : natural = 13
-- CHECK-NEXT:   signal s : bit_vector(0 to 13)
-- CHECK-NEXT:   signal t : bit_vector(0 to 31)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package g is
  generic (w : natural);
  constant k : natural;
  constant l : natural := w + 1;
  function f return natural;
end package;
package body g is
  constant k : natural := w + 10;
  constant m : natural := k + 1;
  function f return natural is
  begin
    return k + m + l;
  end function;
end package body;
package gi is new work.g generic map (w => 3);
entity top is
end entity;
architecture a of top is
  constant c : natural := work.gi.k;
  signal s : bit_vector(0 to work.gi.k);
  signal t : bit_vector(0 to work.gi.f);
begin
end architecture;
