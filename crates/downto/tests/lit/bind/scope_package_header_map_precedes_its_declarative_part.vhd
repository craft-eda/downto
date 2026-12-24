-- The generic map of a package header precedes the package's declarative
-- part (LRM 4.7). A use clause of that part is in effect only after itself
-- (LRM 12.4), and a declaration of it only from its own start (LRM 12.2),
-- so in the map `x` is work.r.x alone and `y` is work.r.y, not the later
-- constant y. NVC 1.23.1 and GHDL 6.1.0 both accept the design.
-- RUN: downto bind r.vhd s.vhd p.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK: 72..73 n -> formal work.p.n@generic
-- CHECK-NEXT: 77..78 x -> work.r.x@constant
-- CHECK-NEXT: 80..81 m -> formal work.p.m@generic
-- CHECK-NEXT: 85..86 y -> work.r.y@constant
-- CHECK-NOT: error
-- FILE: r.vhd
package r is
  constant x : integer := 1;
  constant y : integer := 2;
end package;
-- FILE: s.vhd
package s is
  constant x : integer := 3;
end package;
-- FILE: p.vhd
use work.r.all;
package p is
  generic (n, m : integer);
  generic map (n => x, m => y);
  use work.s.all;
  constant y : integer := n + m;
end package;
