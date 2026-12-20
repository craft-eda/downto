-- The resolution function may be a selected name.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: subtype work.p.my_logic : ieee.std_logic_1164.resolved ieee.std_logic_1164.std_ulogic
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  subtype my_logic is ieee.std_logic_1164.resolved std_ulogic;
end;
