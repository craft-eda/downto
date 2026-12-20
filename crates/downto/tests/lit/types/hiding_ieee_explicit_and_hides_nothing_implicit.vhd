-- The logical operators of STD_ULOGIC are explicit functions of
-- STD_LOGIC_1164; there is no implicit one for them to hide.
-- RUN: downto types --overloads and t.vhd | FileCheck %s
-- CHECK: visible ieee.std_logic_1164."and"[1] [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic]
-- CHECK: visible ieee.std_logic_1164."and"[2] [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector]
-- CHECK: visible ieee.std_logic_1164."and"[3] [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic_vector]
-- CHECK: visible ieee.std_logic_1164."and"[4] [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector]
-- CHECK: visible ieee.std_logic_1164."and"[5] [ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic]
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
end;
