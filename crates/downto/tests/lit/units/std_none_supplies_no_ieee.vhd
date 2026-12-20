-- With --std=none IEEE is not supplied either.
-- RUN: not downto units --std none e.vhd 2>&1 | FileCheck %s
-- CHECK-NOT: bundled
-- CHECK: e.vhd:23..37: error[DT0202]: no design unit ieee.std_logic_1164
-- CHECK: e.vhd:50..51: error[DT0202]: no package std.standard
-- FILE: e.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
end;
