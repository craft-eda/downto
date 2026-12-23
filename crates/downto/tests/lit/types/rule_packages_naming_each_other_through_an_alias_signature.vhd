-- Two packages name each other, one only through the type mark in the
-- signature of an alias (LRM 6.6.3): each needs the other analysed first
-- (LRM 13.5). The cycle is reported once and neither looks into the
-- other, so the types the names would give are not computed.
-- RUN: not downto types pa.vhd pb.vhd 2>&1 | FileCheck %s
-- CHECK: alias work.pa.f2 : untyped (unresolved)
-- CHECK: subtype work.pb.u : untyped (unresolved)
-- CHECK: pa.vhd:99..101: error[DT0211]: circular dependency: work.pa -> work.pb -> work.pa
-- FILE: pa.vhd
package pa is
  type t is range 0 to 3;
  function f (x : t) return integer;
  alias f2 is f [work.pb.u return integer];
end package;
-- FILE: pb.vhd
package pb is
  subtype u is work.pa.t;
  constant k : u := 1;
end package;
