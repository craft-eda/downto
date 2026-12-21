-- An explicit "?=" of STD_ULOGIC declared in the architecture hides the
-- predefined one of STD_LOGIC_1164 made visible by the use clause (LRM
-- 12.3, 12.4). Both reference tools accept the design.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK: a ?= b : ieee.std_logic_1164.std_ulogic via work.e(a)."?="
-- CHECK-NOT: error
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is end;
architecture a of e is
  function "?=" (l, r : std_ulogic) return std_ulogic is begin return '1'; end function;
  signal a, b, y : std_ulogic;
begin
  y <= a ?= b;
end;
