-- STD_LOGIC is a resolved subtype of STD_ULOGIC (IEEE 1164).
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: constant work.p.one : ieee.std_logic_1164.std_logic (base ieee.std_logic_1164.std_ulogic)
-- CHECK-NEXT: constant work.p.v : ieee.std_logic_1164.std_logic_vector(1 downto 0) (base ieee.std_logic_1164.std_ulogic_vector)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  constant one : std_logic := '1';
  constant v : std_logic_vector(1 downto 0) := "01";
end;
