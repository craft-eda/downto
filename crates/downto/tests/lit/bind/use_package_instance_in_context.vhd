-- A use clause may name a package instance (LRM 4.9, 12.4). The dump
-- shows declarations seen through an instance by their declaration in the
-- uninstantiated package; the instance is substituted later.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 136..140 work -> work@library
-- CHECK-NEXT: 141..143 p8 -> work.p8@package-instance
-- CHECK-NEXT: 173..183 bit_vector -> std.standard.bit_vector@type
-- CHECK-NEXT: 184..188 size -> work.gp.size@constant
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
