-- Two packages use each other in their declarative parts, which the unit
-- index does not see. Each needs the other analysed first (LRM 13.5): name
-- resolution reports the cycle once. NVC 1.23.1 and GHDL 6.1.0 both reject
-- the pair.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:25..27: error[DT0211]: circular dependency: work.pa -> work.pb -> work.pa
-- CHECK-NOT: error
-- FILE: e.vhd
package pa is
  use work.pb.all;
  constant n : integer := 0;
end package;
package pb is
  use work.pa.all;
  constant m : integer := 0;
end package;
