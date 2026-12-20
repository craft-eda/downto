-- A use clause `L.P.c` makes only the declarations named c potentially
-- visible (LRM 12.4); other declarations of P stay invisible.
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: 91..92 c -> work.p.c@constant
-- CHECK: 161..162 c -> work.p.c@constant
-- CHECK: 177..178 d -> unresolved
-- CHECK: e.vhd:177..178: error[DT0206]: d is not declared
-- CHECK-NOT: error
-- FILE: e.vhd
package p is
  constant c : bit := '1';
  constant d : bit := '0';
end package;
use work.p.c;
entity e is
end entity;
architecture a of e is
  signal s : bit := c;
begin
  s <= d;
end architecture;
