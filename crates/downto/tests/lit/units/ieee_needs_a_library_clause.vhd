-- IEEE is bundled but, unlike STD, not implicitly visible.
-- RUN: not downto units e.vhd 2>&1 | FileCheck %s
-- CHECK: e.vhd:4..8: error[DT0200]: library ieee is not visible here
-- FILE: e.vhd
use ieee.std_logic_1164.all;
entity e is
end;
