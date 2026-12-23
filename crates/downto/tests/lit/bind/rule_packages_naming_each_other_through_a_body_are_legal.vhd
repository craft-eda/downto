-- A package body is a secondary unit, analysed after both primary units, so
-- a package whose body names another package that names it in turn does
-- not depend on itself (LRM 13.5): no diagnostic. NVC 1.23.1 and GHDL 6.1.0
-- both accept the three units in this order.
-- RUN: downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 173..174 m -> work.pb.m@constant
-- CHECK: 104..105 n -> work.pa.n@constant
-- CHECK-NOT: error
-- FILE: e.vhd
package pa is
  constant n : integer := 0;
end package;
package pb is
  constant m : integer := work.pa.n;
end package;
package body pa is
  constant x : integer := work.pb.m;
end package body;
