-- A use clause may name a package instance (LRM 4.9, 12.4). A declaration
-- seen through an instance is identified by the instance and its place in
-- the uninstantiated package, and printed by its path in the instance.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 136..140 work -> work@library
-- CHECK-NEXT: 141..143 p8 -> work.p8@package-instance
-- CHECK-NEXT: 173..183 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 184..188 size -> work.p8.size@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package gp is
  generic (w : natural);
  constant size : natural := w;
end package;
package p8 is new work.gp generic map (w => 8);
use work.p8.all;
entity e is
  port (x : bit_vector(size - 1 downto 0));
end entity;
