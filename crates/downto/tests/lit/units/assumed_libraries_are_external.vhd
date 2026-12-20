-- With --assume-lib, missing units of those libraries are listed as external, exit status 0.
-- RUN: downto units --assume-lib ieee --assume-lib=std e.vhd | FileCheck %s
-- CHECK: work.e entity
-- CHECK-NEXT: deps ieee.numeric_std ieee.std_logic_1164 std.textio
-- CHECK-NEXT: external ieee.numeric_std
-- CHECK-NEXT: external ieee.std_logic_1164
-- CHECK-NEXT: external std.textio
-- CHECK-NEXT: order work.e
-- FILE: e.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use std.textio.all;
entity e is
end;
