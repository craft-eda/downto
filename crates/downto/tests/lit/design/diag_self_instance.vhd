-- A package that is instantiated inside itself is an error at the name of the
-- package, and what the instances leave without a value is unknown because of
-- it: a constant (a), one that reads it (b) and the result of a function
-- where an alias names the package (c). Packages that instantiate one another
-- have no such error, see diag_own_warning.vhd (DS-12, LRM 4.9).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the subtype of port a: error, DT0218 at t.vhd:[[AT:[0-9.]+]]: package work.a is instantiated inside itself
-- CHECK-NEXT: unknown 1: the subtype of port b: error, DT0218 at t.vhd:[[AT]]: package work.a is instantiated inside itself
-- CHECK-NEXT: unknown 2: the subtype of port c: error, DT0218 at t.vhd:{{[0-9.]+}}: package work.g, which alias me denotes, is instantiated inside itself
-- CHECK-NOT: DT0600
-- FILE: t.vhd
package a is
  generic (w : natural);
  constant k : natural;
end package;
package body a is
  package ia is new work.a generic map (w => w + 1);
  constant k : natural := ia.k;
end package body;
package s is new work.a generic map (w => 1);
package g is
  generic (w : natural);
  function f return natural;
end package;
package body g is
  alias me is work.g;
  package ig is new me generic map (w => w + 1);
  function f return natural is
  begin
    return ig.f;
  end function;
end package body;
package t is new work.g generic map (w => 1);
package p is
  constant k : natural := work.s.k;
end package;
entity top is
  port (
    a : in bit_vector(work.s.k downto 0);
    b : in bit_vector(work.p.k downto 0);
    c : in bit_vector(work.t.f downto 0));
end entity;
architecture rtl of top is
begin
end architecture;
