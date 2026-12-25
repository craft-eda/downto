-- What an interface package mapped in the header of its own package declares
-- has the class it has in its actual (LRM 6.5.5, 9.4).
-- RUN: downto static t.vhd 2>&1 | FileCheck %s
-- CHECK: work.gp package t.vhd
-- CHECK-NEXT:   generic k : global subtype local
-- CHECK-NEXT:   type t : subtype local
-- CHECK-NEXT:   constant n : global subtype local
-- CHECK-NEXT:   87..88 k : global
-- CHECK-NEXT: work.i1 package instance t.vhd
-- CHECK-NEXT:   147..148 1 : local
-- CHECK-NEXT: work.m package t.vhd
-- CHECK-NEXT:   subtype s : subtype local
-- CHECK-NEXT:   constant v : local subtype local
-- CHECK-NEXT:   298..302 ip.n : local
-- CHECK-NEXT: work.top entity t.vhd
-- CHECK-NEXT: work.top(a) architecture t.vhd
-- CHECK-NEXT:   constant c : local subtype local
-- CHECK-NEXT:   394..402 work.m.v : local
-- CHECK-NEXT:   459..460 x : none
-- CHECK-NEXT:   464..465 y : none
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (k : integer);
  type t is (lo, hi);
  constant n : integer := k;
end package;
package i1 is new work.gp generic map (k => 1);
package m is
  generic (package ip is new work.gp generic map (<>));
  generic map (ip => work.i1);
  subtype s is ip.t;
  constant v : integer := ip.n;
end package;
entity top is end entity;
architecture a of top is
  constant c : integer := work.m.v;
  signal x : work.i1.t;
  signal y : work.m.s;
begin
  x <= y;
end architecture;
