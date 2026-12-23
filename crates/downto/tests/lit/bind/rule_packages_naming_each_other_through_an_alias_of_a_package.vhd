-- A package names another through an alias of it that a third package
-- declares and a use clause makes visible. The three need each other
-- analysed first (LRM 13.5): the cycle is reported once and none of them
-- looks into the next. NVC 1.23.1 and GHDL 6.1.0 both reject the three.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.pa package
-- CHECK: 93..96 pbx -> unresolved
-- CHECK-NEXT: 97..98 m -> unresolved
-- CHECK: e.vhd:59..60: error[DT0211]: circular dependency: work.pa -> work.q -> work.pb -> work.pa
-- CHECK-NOT: error
-- FILE: e.vhd
package q is
  alias pbx is work.pb;
end package;
use work.q.all;
package pa is
  alias g is pbx.m;
  constant n : integer := 0;
end package;
package pb is
  alias h is work.pa.n;
  constant m : integer := 0;
end package;
