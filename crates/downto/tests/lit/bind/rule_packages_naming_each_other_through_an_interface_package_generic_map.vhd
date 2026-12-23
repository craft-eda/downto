-- Two packages name each other, one only through an actual in the generic
-- map of an interface package (LRM 6.5.5): each needs the other analysed
-- first (LRM 13.5). The cycle is reported once and neither looks into the
-- other, so the actual and the type mark are not resolved.
-- RUN: not downto bind g.vhd pa.vhd pb.vhd 2>&1 | FileCheck %s
-- CHECK: 76..77 c -> unresolved
-- CHECK: 37..38 t -> unresolved
-- CHECK: pa.vhd:73..75: error[DT0211]: circular dependency: work.pa -> work.pb -> work.pa
-- CHECK-NOT: error[DT0211]
-- FILE: g.vhd
package g is
  generic (n : integer := 1);
  constant k : integer := n;
end package;
-- FILE: pa.vhd
package pa is
  generic (package ip is new work.g generic map (n => work.pb.c));
  type t is range 0 to 3;
end package;
-- FILE: pb.vhd
package pb is
  subtype u is work.pa.t;
  constant c : integer := 1;
end package;
