-- The logical operators of STD_ULOGIC are explicit functions of
-- STD_LOGIC_1164; there is no implicit one for them to hide.
-- RUN: downto types --overloads and t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: overloads "and"
-- CHECK-NEXT: visible ieee.std_logic_1164."and"[1] [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: visible ieee.std_logic_1164."and"[2] [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector]
-- CHECK-NEXT: visible ieee.std_logic_1164."and"[3] [ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic_vector]
-- CHECK-NEXT: visible ieee.std_logic_1164."and"[4] [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector]
-- CHECK-NEXT: visible ieee.std_logic_1164."and"[5] [ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: visible implicit "and" of std.standard.bit [std.standard.bit, std.standard.bit return std.standard.bit]
-- CHECK-NEXT: visible implicit "and" of std.standard.bit_vector [std.standard.bit, std.standard.bit_vector return std.standard.bit_vector]
-- CHECK-NEXT: visible implicit "and" of std.standard.bit_vector [std.standard.bit_vector return std.standard.bit]
-- CHECK-NEXT: visible implicit "and" of std.standard.bit_vector [std.standard.bit_vector, std.standard.bit return std.standard.bit_vector]
-- CHECK-NEXT: visible implicit "and" of std.standard.bit_vector [std.standard.bit_vector, std.standard.bit_vector return std.standard.bit_vector]
-- CHECK-NEXT: visible implicit "and" of std.standard.boolean [std.standard.boolean, std.standard.boolean return std.standard.boolean]
-- CHECK-NEXT: visible implicit "and" of std.standard.boolean_vector [std.standard.boolean, std.standard.boolean_vector return std.standard.boolean_vector]
-- CHECK-NEXT: visible implicit "and" of std.standard.boolean_vector [std.standard.boolean_vector return std.standard.boolean]
-- CHECK-NEXT: visible implicit "and" of std.standard.boolean_vector [std.standard.boolean_vector, std.standard.boolean return std.standard.boolean_vector]
-- CHECK-NEXT: visible implicit "and" of std.standard.boolean_vector [std.standard.boolean_vector, std.standard.boolean_vector return std.standard.boolean_vector]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
end;
