-- A use clause `L.P.all` makes every declaration of package P potentially
-- visible (LRM 12.4); without homographs they become directly visible.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 84..88 work -> work@library
-- CHECK-NEXT: 89..90 p -> work.p@package
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK: 163..164 c -> work.p.c@constant
-- CHECK: 179..180 d -> work.p.d@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p is
  constant c : bit := '1';
  constant d : bit := '0';
end package;
use work.p.all;
entity e is
end entity;
architecture a of e is
  signal s : bit := c;
begin
  s <= d;
end architecture;
