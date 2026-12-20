-- An array type of the STD_ULOGIC element gets the predefined matching
-- relations returning STD_ULOGIC (LRM 9.2.3); its logical operators come
-- from STD_LOGIC_1164 only, so none are implicit here.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.ulv : array (std.standard.natural (base std.standard.integer) range <>) of ieee.std_logic_1164.std_ulogic
-- CHECK-NEXT: implicit "=" [work.p.ulv, work.p.ulv return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.ulv, work.p.ulv return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.ulv, work.p.ulv return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.ulv, work.p.ulv return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.ulv, work.p.ulv return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.ulv, work.p.ulv return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.ulv, work.p.ulv return work.p.ulv]
-- CHECK-NEXT: implicit "&" [work.p.ulv, ieee.std_logic_1164.std_ulogic return work.p.ulv]
-- CHECK-NEXT: implicit "&" [ieee.std_logic_1164.std_ulogic, work.p.ulv return work.p.ulv]
-- CHECK-NEXT: implicit "&" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return work.p.ulv]
-- CHECK-NEXT: implicit minimum [work.p.ulv, work.p.ulv return work.p.ulv]
-- CHECK-NEXT: implicit maximum [work.p.ulv, work.p.ulv return work.p.ulv]
-- CHECK-NEXT: implicit minimum [work.p.ulv return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: implicit maximum [work.p.ulv return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: implicit "?=" [work.p.ulv, work.p.ulv return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: implicit "?/=" [work.p.ulv, work.p.ulv return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: implicit to_string [work.p.ulv return std.standard.string]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  type ulv is array (natural range <>) of std_ulogic;
end;
