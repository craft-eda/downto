-- After `library ieee;` the bundled IEEE packages can be used (LRM 13.2,
-- 12.4).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 18..22 ieee -> ieee@library
-- CHECK-NEXT: 23..37 std_logic_1164 -> ieee.std_logic_1164@package
-- CHECK-NEXT: 67..77 std_ulogic -> ieee.std_logic_1164.std_ulogic@type
-- CHECK-NEXT: 83..99 std_logic_vector -> ieee.std_logic_1164.std_logic_vector@subtype
-- FILE: e.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
  port (x : std_ulogic; y : std_logic_vector(1 downto 0));
end entity;
