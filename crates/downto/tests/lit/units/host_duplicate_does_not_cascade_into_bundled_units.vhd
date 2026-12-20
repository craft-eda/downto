-- A host duplicate of a bundled unit is reported once, at the host copy, not inside bundled units that name it.
-- RUN: not downto units ieee=l.vhd a.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error
-- CHECK: l.vhd:8..22: error[DT0201]: duplicate design unit ieee.std_logic_1164
-- CHECK-NOT: error
-- FILE: l.vhd
package std_logic_1164 is
end;
-- FILE: a.vhd
library ieee;
use ieee.numeric_std.all;
entity e is
end;
