-- With IEEE bundled, a misspelt package name is diagnosed.
-- RUN: not downto units e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:23..37: error[DT0202]: no design unit ieee.std_logic_1146
-- CHECK-NOT: external
-- FILE: e.vhd
library ieee;
use ieee.std_logic_1146.all;
entity e is
end;
