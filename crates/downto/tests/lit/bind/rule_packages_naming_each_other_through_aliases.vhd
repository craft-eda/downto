-- Two packages whose aliases name each other through their library depend
-- on each other (LRM 13.5), reported once. What each exports depends on
-- what the other's alias denotes, so neither selects anything from the
-- other, whichever is resolved first. NVC 1.23.1 and GHDL 6.1.0 both reject
-- the first alias.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: pb -> work.pb@package
-- CHECK-NEXT: m -> unresolved
-- CHECK: pa -> work.pa@package
-- CHECK-NEXT: n -> unresolved
-- CHECK: e.vhd:32..34: error[DT0211]: circular dependency: work.pa -> work.pb -> work.pa
-- CHECK-NOT: error
-- FILE: e.vhd
package pa is
  alias g is work.pb.m;
  type n is (r, s);
end package;
package pb is
  alias m is work.pa.n;
  constant k : bit := '0';
end package;
