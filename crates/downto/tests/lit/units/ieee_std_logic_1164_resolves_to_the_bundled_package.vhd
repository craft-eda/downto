-- IEEE packages are bundled; the dump marks the ones a design reaches.
-- RUN: downto units e.vhd | FileCheck %s
-- CHECK: bundled ieee.std_logic_1164
-- CHECK-NEXT: bundled std.standard
-- CHECK-NEXT: bundled std.textio
-- CHECK-NEXT: work.e entity e.vhd:43..59
-- CHECK-NEXT: deps ieee.std_logic_1164
-- CHECK-NEXT: order work.e
-- CHECK-NOT: {{[a-z]+}}
-- FILE: e.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
end;
