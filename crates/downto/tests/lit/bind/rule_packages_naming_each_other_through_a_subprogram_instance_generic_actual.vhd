-- Two packages name each other, one only through an actual in the generic
-- map of a subprogram instantiation (LRM 4.4): each needs the other
-- analysed first (LRM 13.5). The cycle is reported once and neither looks
-- into the other.
-- RUN: not downto bind pa.vhd pb.vhd 2>&1 | FileCheck %s
-- CHECK: 149..150 c -> unresolved
-- CHECK: 37..38 t -> unresolved
-- CHECK: pa.vhd:146..148: error[DT0211]: circular dependency: work.pa -> work.pb -> work.pa
-- CHECK-NOT: error[DT0211]
-- FILE: pa.vhd
package pa is
  type t is range 0 to 3;
  function gf generic (n : integer) (x : t) return integer;
  function h is new gf generic map (n => work.pb.c);
end package;
-- FILE: pb.vhd
package pb is
  subtype u is work.pa.t;
  constant c : integer := 1;
end package;
