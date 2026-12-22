-- With --no-intrinsics, elaboration runs the bundled body of MATH_REAL, a
-- guideline only (LRM G.1.2), which departs from the declared definition
-- for these arguments: it takes the floor of X + 0.5, which is rounded
-- to 1.0 in the first, and its floor returns an argument at least
-- REAL(INTEGER'HIGH) in magnitude unchanged, 2147483647.2 in the second.
-- intrinsics.vhd elaborates the same design with the intrinsics.
-- RUN: downto elab --no-intrinsics --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic r : real = 1.0
-- CHECK-NEXT:   constant c : real = 2147483647.2
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.math_real.all;
entity top is
  generic (r : real := round(0.49999999999999994));
end entity;
architecture a of top is
  constant c : real := round(2147483646.7);
begin
end architecture;
