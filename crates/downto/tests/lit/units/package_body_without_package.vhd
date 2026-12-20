-- A package body needs its package declaration.
-- RUN: not downto units b.vhd 2>&1 | FileCheck %s
-- CHECK: work.lonely missing
-- CHECK-NEXT: body b.vhd
-- CHECK: b.vhd:13..19: error[DT0202]: no design unit work.lonely
-- FILE: b.vhd
package body lonely is
end package body;
