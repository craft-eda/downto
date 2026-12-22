-- Elaboration evaluates generics and declarations with the intrinsics of
-- MATH_REAL, which follow the declared definition (LRM 16.6 b): ROUND
-- takes the nearest integer, so ROUND(0.49999999999999994) is 0.0, and
-- ROUND(2147483646.7) is 2147483647.0. no_intrinsics.vhd elaborates the
-- same design with every body run.
-- RUN: downto elab --top work.top t.vhd | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK-NEXT:   generic r : real = 0.0
-- CHECK-NEXT:   constant c : real = 2147483647.0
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
