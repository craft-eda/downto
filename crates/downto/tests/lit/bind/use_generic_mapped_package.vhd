-- A package whose header has a generic map is an instance of itself and may
-- be named in a use clause (LRM 4.7, 12.4).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.c18(a) architecture e.vhd
-- CHECK-NEXT: 168..171 c18 -> work.c18@entity
-- CHECK-NEXT: 190..197 integer -> std.standard.integer@type
-- CHECK-NEXT: 201..202 k -> work.p18.k@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p18 is
  generic (n : integer);
  generic map (n => 3);
  constant k : integer := n;
end package;
use work.p18.all;
entity c18 is
end entity;
architecture a of c18 is
  constant c : integer := k;
begin
end architecture;
