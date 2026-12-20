-- IEEE is not an implicit library name (LRM 13.2); using it needs a library
-- clause.
-- RUN: not downto bind e.vhd 2>&1 | FileCheck %s
-- CHECK: 4..8 ieee -> unresolved
-- CHECK: e.vhd:4..8: error[DT0200]: library ieee is not visible here
-- CHECK-NOT: error
-- FILE: e.vhd
use ieee.std_logic_1164.all;
entity e is
end entity;
