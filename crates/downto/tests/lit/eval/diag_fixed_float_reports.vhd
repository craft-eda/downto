-- A report of severity ERROR in the body of FLOAT_PKG or FIXED_PKG is a
-- warning (DT0412) and the call goes on (LRM 10.4): a division by zero
-- gives infinity (`inf`). Its message names the package by
-- 'INSTANCE_NAME, which for a library package or package instance is the
-- package based path `:library:package:` (LRM 16.2.5); inside an instance
-- the name of the uninstantiated package denotes the instance (LRM 4.9),
-- so the path is that of FLOAT_PKG. A report whose message needs
-- REAL'IMAGE, which evaluation does not compute, leaves the constant
-- deferred (`neg`). NVC 1.23.1 prints the name of the uninstantiated
-- package, `:ieee:float_generic_pkg:`, against 4.9; GHDL 6.1.0 does the
-- same in the reports of FIXED_PKG.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.ff package t.vhd
-- CHECK-NEXT:   constant work.ff.inf = "01111111100000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.ff.ok = "00111111000000000000000000000000" (8 downto -23)
-- CHECK-NEXT:   constant work.ff.neg : deferred (unsupported)
-- CHECK-NEXT:   constant work.ff.name = ":ieee:fixed_pkg:" (1 to 16)
-- CHECK-NEXT:   constant work.ff.path = ":ieee:float_pkg:" (1 to 16)
-- CHECK-NEXT: t.vhd:104..126: warning[DT0412]: report of severity error: ":ieee:float_pkg:DIVIDE: Floating Point divide by zero", in the call of "/"
-- CHECK-NEXT: <ieee>/float_generic_pkg-body.vhdl:51958..52078: note: reported here
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.fixed_pkg.all;
use ieee.float_pkg.all;
package ff is
  constant inf : float32 := to_float(1.0) / zerofp;
  constant ok : float32 := to_float(1.0) / to_float(2.0);
  constant neg : ufixed(3 downto -4) := to_ufixed(-1.0, 3, -4);
  constant name : string := ieee.fixed_pkg'instance_name;
  constant path : string := ieee.float_pkg'path_name;
end package;
