-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.v : ieee.std_logic_1164.std_logic_vector(3 downto 0) (base ieee.std_logic_1164.std_ulogic_vector)
-- CHECK-NEXT: alias work.p.n : object ieee.std_logic_1164.std_ulogic_vector(3 downto 2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  constant v : std_logic_vector(3 downto 0) := "0000";
  alias n is v(3 downto 2);
end;
