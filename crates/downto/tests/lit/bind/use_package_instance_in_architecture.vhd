-- A package instantiation in a declarative part declares a package that a
-- later use clause of the region can name (LRM 4.9, 12.4).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: 187..189 p4 -> work.e(a).p4@package-instance
-- CHECK-NEXT: 208..218 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 219..223 size -> work.e(a).p4.size@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package gp is
  generic (w : natural);
  constant size : natural := w;
end package;
entity e is
end entity;
architecture a of e is
  package p4 is new work.gp generic map (w => 4);
  use p4.all;
  signal s : bit_vector(size - 1 downto 0);
begin
end architecture;
