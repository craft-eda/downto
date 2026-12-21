-- Without a use clause for STD_LOGIC_1164, its predefined "?=" for
-- STD_ULOGIC is not visible (LRM 12.4); both reference tools reject the
-- operator.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0315]: no visible operator "?=" accepts std_ulogic, std_ulogic
-- FILE: t.vhd
library ieee;
entity e is end;
architecture a of e is
  signal a, b, y : ieee.std_logic_1164.std_ulogic;
begin
  y <= a ?= b;
end;
