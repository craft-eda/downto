-- Two packages reference a context declaration that makes every unit of
-- their library visible by simple name (LRM 13.4), and then name each other
-- by simple name. Each needs the other analysed first (LRM 13.5): the cycle
-- is reported once and neither looks into the other, so the selected names
-- are not reported again. NVC 1.23.1 and GHDL 6.1.0 both reject the pair.
-- RUN: not downto bind lib2=cx.vhd lib2=pa.vhd lib2=pb.vhd 2>&1 | FileCheck %s
-- CHECK: lib2.pa package
-- CHECK: 58..60 pb -> lib2.pb@package
-- CHECK-NEXT: 61..62 m -> unresolved
-- CHECK: lib2.pb package
-- CHECK: 58..60 pa -> lib2.pa@package
-- CHECK-NEXT: 61..62 n -> unresolved
-- CHECK: pa.vhd:58..60: error[DT0211]: circular dependency: lib2.pa -> lib2.pb -> lib2.pa
-- CHECK-NOT: error
-- FILE: cx.vhd
context cx is
  library lib2;
  use lib2.all;
end context;
-- FILE: pa.vhd
library lib2;
context lib2.cx;
package pa is
  alias g is pb.m;
  constant n : integer := 0;
end package;
-- FILE: pb.vhd
library lib2;
context lib2.cx;
package pb is
  alias h is pa.n;
  constant m : integer := 0;
end package;
