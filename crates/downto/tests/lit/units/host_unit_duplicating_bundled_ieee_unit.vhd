-- A host unit in IEEE with the name of a bundled unit is a duplicate; it names both copies.
-- RUN: not downto units ieee=mine.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: error[DT0201]
-- CHECK: mine.vhd:8..22: error[DT0201]: duplicate design unit ieee.std_logic_1164
-- CHECK-NEXT: <ieee>/std_logic_1164.vhdl:{{[0-9]+}}..{{[0-9]+}}: note: also declared here (bundled)
-- CHECK-NOT: error
-- FILE: mine.vhd
package std_logic_1164 is
end;
