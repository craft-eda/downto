-- A host unit with a new name joins IEEE beside the bundled units.
-- RUN: downto units ieee=extra.vhd e.vhd | FileCheck %s
-- CHECK: bundled ieee.std_logic_1164
-- CHECK: ieee.extra package extra.vhd:{{[0-9]+}}..{{[0-9]+}}
-- CHECK-NEXT: deps ieee.std_logic_1164
-- CHECK-NEXT: work.e entity
-- CHECK-NEXT: deps ieee.extra ieee.std_logic_1164
-- CHECK-NEXT: order ieee.extra
-- CHECK-NEXT: order work.e
-- FILE: extra.vhd
use work.std_logic_1164.all;
package extra is
end;
-- FILE: e.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.extra.all;
entity e is
end;
