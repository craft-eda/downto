-- A declaration hides a unit of its name only from where its scope begins
-- (LRM 12.2, 12.3): before the constant pb, the simple name pb still denotes
-- the package that `use work.all` makes visible, so the two packages name
-- each other (LRM 13.5). The cycle is reported once. NVC 1.23.1 and GHDL
-- 6.1.0 both reject the pair.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: work.pa package
-- CHECK: 41..43 pb -> work.pb@package
-- CHECK-NEXT: 44..45 m -> unresolved
-- CHECK: e.vhd:41..43: error[DT0211]: circular dependency: work.pa -> work.pb -> work.pa
-- CHECK-NOT: error
-- FILE: e.vhd
use work.all;
package pa is
  alias g is pb.m;
  constant pb : integer := 0;
  constant n : integer := 0;
end package;
use work.all;
package pb is
  alias h is pa.n;
  constant m : integer := 0;
end package;
