-- Every design unit sees the library names STD and WORK (LRM 13.2); IEEE
-- needs a library clause. Expanded names through them reach the bundled
-- packages (LRM 8.3).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 56..57 e -> work.e@entity
-- CHECK-NEXT: 74..78 ieee -> ieee@library
-- CHECK-NEXT: 79..93 std_logic_1164 -> ieee.std_logic_1164@package
-- CHECK-NEXT: 94..103 std_logic -> ieee.std_logic_1164.std_logic@subtype
-- CHECK-NEXT: 118..121 std -> std@library
-- CHECK-NEXT: 122..130 standard -> std.standard@package
-- CHECK-NEXT: 131..138 integer -> std.standard.integer@type
-- FILE: e.vhd
library ieee;
entity e is
end entity;
architecture a of e is
  signal s : ieee.std_logic_1164.std_logic;
  signal i : std.standard.integer;
begin
end architecture;
