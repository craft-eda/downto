-- A generic type seen through an instance denotes the subtype of its
-- actual (LRM 6.5.3), constraint included: nat.z is a NATURAL and
-- small.z a small_t. NVC and GHDL accept it.
-- RUN: downto types --unit work.u t.vhd | FileCheck %s
-- CHECK: work.u package t.vhd
-- CHECK-NEXT: subtype work.u.small_t : std.standard.integer range 0 to 7
-- CHECK-NEXT: alias work.u.nz : object std.standard.natural (base std.standard.integer)
-- CHECK-NEXT: alias work.u.sz : object work.u.small_t (base std.standard.integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package gp is
  generic (type t; K : t);
  constant z : t := K;
end package;
package u is
  subtype small_t is integer range 0 to 7;
  package nat is new work.gp generic map (t => natural, K => 1);
  package small is new work.gp generic map (t => small_t, K => 2);
  alias nz is nat.z;
  alias sz is small.z;
end package;
