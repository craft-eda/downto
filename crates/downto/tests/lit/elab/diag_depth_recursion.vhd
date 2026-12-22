-- A recursion of two instances per level that crosses the depth limit is
-- reported once for each statement, at its first instance beyond the limit
-- (DT0434), and no instance of that statement elaborated after it is
-- elaborated, so the work does not grow with the number of paths.
-- RUN: not downto elab --max-depth 3 --top work.r t.vhd 2>&1 | FileCheck %s
-- CHECK: r: work.r(a)
-- CHECK-NEXT:   generic n : natural = 0
-- CHECK-NEXT:   x: work.r(a)
-- CHECK-NEXT:     generic n : natural = 1
-- CHECK-NEXT:     x: work.r(a)
-- CHECK-NEXT:       generic n : natural = 2
-- CHECK-NEXT:       x: work.r(a)
-- CHECK-NEXT:         generic n : natural = 3
-- CHECK-NEXT:         x: not elaborated
-- CHECK-NEXT:         y: not elaborated
-- CHECK-NEXT:       y: work.r(a)
-- CHECK-NEXT:         generic n : natural = 3
-- CHECK-NEXT:         x: not elaborated
-- CHECK-NEXT:         y: not elaborated
-- CHECK-NEXT:     y: work.r(a)
-- CHECK-NEXT:       generic n : natural = 2
-- CHECK-NEXT:       x: not elaborated
-- CHECK-NEXT:       y: not elaborated
-- CHECK-NEXT:   y: work.r(a)
-- CHECK-NEXT:     generic n : natural = 1
-- CHECK-NEXT:     x: not elaborated
-- CHECK-NEXT:     y: not elaborated
-- CHECK-NEXT: t.vhd:96..102: error[DT0434]: this instance is at depth 4, deeper than the limit of 3 (in instance :r:x:x:x:x)
-- CHECK-NEXT: t.vhd:142..148: error[DT0434]: this instance is at depth 4, deeper than the limit of 3 (in instance :r:x:x:x:y)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity r is
  generic (n : natural := 0);
end entity;
architecture a of r is
begin
  x : entity work.r generic map (n => n + 1);
  y : entity work.r generic map (n => n + 1);
end architecture;
