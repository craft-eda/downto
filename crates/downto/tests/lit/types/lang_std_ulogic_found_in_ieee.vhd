-- STD_ULOGIC is found as the declaration of IEEE.STD_LOGIC_1164; the
-- matching relations of its arrays return it.
-- RUN: downto types t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: type work.p.grid_row : array (0 to 3 : std.standard.integer) of ieee.std_logic_1164.std_ulogic
-- CHECK-NEXT: implicit "=" [work.p.grid_row, work.p.grid_row return std.standard.boolean]
-- CHECK-NEXT: implicit "/=" [work.p.grid_row, work.p.grid_row return std.standard.boolean]
-- CHECK-NEXT: implicit "<" [work.p.grid_row, work.p.grid_row return std.standard.boolean]
-- CHECK-NEXT: implicit "<=" [work.p.grid_row, work.p.grid_row return std.standard.boolean]
-- CHECK-NEXT: implicit ">" [work.p.grid_row, work.p.grid_row return std.standard.boolean]
-- CHECK-NEXT: implicit ">=" [work.p.grid_row, work.p.grid_row return std.standard.boolean]
-- CHECK-NEXT: implicit "&" [work.p.grid_row, work.p.grid_row return work.p.grid_row]
-- CHECK-NEXT: implicit "&" [work.p.grid_row, ieee.std_logic_1164.std_ulogic return work.p.grid_row]
-- CHECK-NEXT: implicit "&" [ieee.std_logic_1164.std_ulogic, work.p.grid_row return work.p.grid_row]
-- CHECK-NEXT: implicit "&" [ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return work.p.grid_row]
-- CHECK-NEXT: implicit minimum [work.p.grid_row, work.p.grid_row return work.p.grid_row]
-- CHECK-NEXT: implicit maximum [work.p.grid_row, work.p.grid_row return work.p.grid_row]
-- CHECK-NEXT: implicit minimum [work.p.grid_row return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: implicit maximum [work.p.grid_row return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: implicit "?=" [work.p.grid_row, work.p.grid_row return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: implicit "?/=" [work.p.grid_row, work.p.grid_row return ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: implicit to_string [work.p.grid_row return std.standard.string]
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  type grid_row is array (0 to 3) of std_ulogic;
end;
