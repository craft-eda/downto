-- Two packages name each other, one only through the type mark of a
-- constant: each needs the other analysed first (LRM 13.5). The cycle is
-- reported once and neither looks into the other.
-- RUN: not downto types pa.vhd pb.vhd 2>&1 | FileCheck %s
-- CHECK: constant work.pa.k : untyped (unresolved)
-- CHECK: subtype work.pb.u : untyped (unresolved)
-- CHECK: pa.vhd:60..62: error[DT0211]: circular dependency: work.pa -> work.pb -> work.pa
-- FILE: pa.vhd
package pa is
  type t is range 0 to 3;
  constant k : work.pb.u := 1;
end package;
-- FILE: pb.vhd
package pb is
  subtype u is work.pa.t;
end package;
