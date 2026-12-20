-- Other libraries are still checked.
-- RUN: not downto units --assume-lib ieee e.vhd 2>&1 | FileCheck %s
-- CHECK: external ieee.std_logic_1164
-- CHECK: e.vhd:58..59: error[DT0202]: no design unit util.p
-- FILE: e.vhd
library ieee, util;
use ieee.std_logic_1164.all;
use util.p.all;
entity e is
end;
