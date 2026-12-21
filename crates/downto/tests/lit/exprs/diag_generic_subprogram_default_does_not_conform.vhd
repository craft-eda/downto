-- The default of a generic subprogram must name a subprogram whose
-- profile conforms to the formal's (LRM 6.5.4, 4.10); flip takes and
-- returns bit. NVC and GHDL reject it.
-- RUN: not downto exprs --unit work.dp t.vhd 2>&1 | FileCheck %s
-- CHECK: work.dp package t.vhd
-- CHECK-NEXT: 205..209 flip : error
-- CHECK-NEXT: t.vhd:205..209: error[DT0350]: no visible subprogram flip has a profile conforming to f (LRM 6.5.4, 4.10)
-- CHECK-NOT: error
-- FILE: t.vhd
package fallback is
  function half(x : integer) return integer;
  function flip(b : bit) return bit;
end package;
use work.fallback.all;
package dp is
  generic (function f(x : integer) return integer is flip);
end package;
