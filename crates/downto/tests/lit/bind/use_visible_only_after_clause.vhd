-- The scope of a use clause starts immediately after the clause
-- (LRM 12.4), so a reference before it is not resolved through it.
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: 120..121 c -> unresolved
-- CHECK: 161..162 c -> work.p.c@constant
-- CHECK: e.vhd:120..121: error[DT0206]: c is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : bit := '1';
end package;
entity e is
end entity;
architecture a of e is
  signal s : bit := c;
  use work.p.all;
  signal t : bit := c;
begin
end architecture;
