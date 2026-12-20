-- Units the host supplies are found even in an assumed library.
-- RUN: downto units --assume-lib ieee ieee=fake.vhd e.vhd | FileCheck %s
-- CHECK: ieee.std_logic_1164 package
-- CHECK: work.e entity
-- CHECK-NEXT: deps ieee.std_logic_1164
-- CHECK-NOT: external
-- FILE: fake.vhd
package std_logic_1164 is
end;
-- FILE: e.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
end;
