-- NUMERIC_STD brings STD_LOGIC_1164 and TEXTIO with it.
-- RUN: downto units e.vhd | FileCheck %s
-- CHECK: bundled ieee.numeric_std
-- CHECK-NEXT: bundled ieee.std_logic_1164
-- CHECK-NEXT: bundled std.standard
-- CHECK-NEXT: bundled std.textio
-- CHECK-NEXT: work.e entity
-- CHECK-NEXT: deps ieee.numeric_std
-- FILE: e.vhd
library ieee;
use ieee.numeric_std.all;
entity e is
end;
