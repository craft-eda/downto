-- Two packages name each other only in the initial values of constants,
-- which the unit index does not see. Each still needs the other analysed
-- first (LRM 13.5): name resolution reports the cycle once. NVC 1.23.1 and
-- GHDL 6.1.0 both reject the pair.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:45..47: error[DT0211]: circular dependency: work.pa -> work.pb -> work.pa
-- CHECK-NOT: error
-- FILE: e.vhd
package pa is
  constant n : integer := work.pb.m;
end package;
package pb is
  constant m : integer := work.pa.n;
end package;
