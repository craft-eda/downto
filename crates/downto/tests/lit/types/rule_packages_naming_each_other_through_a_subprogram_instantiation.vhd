-- Two packages name each other, one only through the uninstantiated
-- subprogram of a subprogram instantiation (LRM 4.4): each needs the other
-- analysed first (LRM 13.5). The cycle is reported once and neither looks
-- into the other.
-- RUN: not downto types pa.vhd pb.vhd 2>&1 | FileCheck %s
-- CHECK: function work.pa.h : untyped (unresolved)
-- CHECK: parameter work.pb.gf.x : untyped (unresolved)
-- CHECK: pa.vhd:65..67: error[DT0211]: circular dependency: work.pa -> work.pb -> work.pa
-- FILE: pa.vhd
package pa is
  type t is range 0 to 3;
  function h is new work.pb.gf generic map (n => 1);
end package;
-- FILE: pb.vhd
package pb is
  function gf generic (n : integer) (x : work.pa.t) return integer;
end package;
