-- NUMERIC_STD declares "+" for UNSIGNED and SIGNED; the implicit "+" of
-- other types stays visible beside them.
-- RUN: downto types --overloads + t.vhd | FileCheck %s
-- CHECK: visible ieee.numeric_std."+"[10] [ieee.numeric_std.unresolved_signed, std.standard.integer return ieee.numeric_std.unresolved_signed]
-- CHECK: visible ieee.numeric_std."+"[1] [ieee.numeric_std.unresolved_unsigned, ieee.numeric_std.unresolved_unsigned return ieee.numeric_std.unresolved_unsigned]
-- CHECK: visible ieee.numeric_std."+"[2] [ieee.numeric_std.unresolved_unsigned, ieee.std_logic_1164.std_ulogic return ieee.numeric_std.unresolved_unsigned]
-- CHECK: visible ieee.numeric_std."+"[3] [ieee.std_logic_1164.std_ulogic, ieee.numeric_std.unresolved_unsigned return ieee.numeric_std.unresolved_unsigned]
-- CHECK: visible ieee.numeric_std."+"[4] [ieee.numeric_std.unresolved_signed, ieee.numeric_std.unresolved_signed return ieee.numeric_std.unresolved_signed]
-- CHECK: visible ieee.numeric_std."+"[5] [ieee.numeric_std.unresolved_signed, ieee.std_logic_1164.std_ulogic return ieee.numeric_std.unresolved_signed]
-- CHECK: visible ieee.numeric_std."+"[6] [ieee.std_logic_1164.std_ulogic, ieee.numeric_std.unresolved_signed return ieee.numeric_std.unresolved_signed]
-- CHECK: visible ieee.numeric_std."+"[7] [ieee.numeric_std.unresolved_unsigned, std.standard.integer return ieee.numeric_std.unresolved_unsigned]
-- CHECK: visible ieee.numeric_std."+"[8] [std.standard.integer, ieee.numeric_std.unresolved_unsigned return ieee.numeric_std.unresolved_unsigned]
-- CHECK: visible ieee.numeric_std."+"[9] [std.standard.integer, ieee.numeric_std.unresolved_signed return ieee.numeric_std.unresolved_signed]
-- FILE: t.vhd
library ieee;
use ieee.numeric_std.all;
package p is
end;
