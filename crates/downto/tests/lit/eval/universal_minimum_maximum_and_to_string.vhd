-- The values of MINIMUM, MAXIMUM and TO_STRING of universal operands with other integer and
-- floating-point types visible (LRM 5.2.6, 5.7, 9.5, 16.3).
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.top entity t.vhd
-- CHECK-NEXT: work.top(rtl) architecture t.vhd
-- CHECK-NEXT: type work.top(rtl).small = range 0 to 10
-- CHECK-NEXT: type work.top(rtl).ratio = range 0.0 to 10.0
-- CHECK-NEXT: constant work.top(rtl).t = 5000000 fs
-- CHECK-NEXT: constant work.top(rtl).u = 7000000 fs
-- CHECK-NEXT: constant work.top(rtl).n = 9
-- CHECK-NEXT: constant work.top(rtl).c1 = "5" (1 to 1)
-- CHECK-NEXT: constant work.top(rtl).c2 = "5" (1 to 1)
-- CHECK-NEXT: constant work.top(rtl).c3 = "-1.5e+0" (1 to 7)
-- CHECK-NEXT: constant work.top(rtl).c4 = "6" (1 to 1)
-- CHECK-NEXT: constant work.top(rtl).c5 = "9" (1 to 1)
-- CHECK-NEXT: constant work.top(rtl).c6 = true
-- CHECK-NEXT: constant work.top(rtl).c7 = false
-- CHECK-NEXT: constant work.top(rtl).c8 = true
-- CHECK-NEXT: constant work.top(rtl).c9 = 5
-- CHECK-NEXT: constant work.top(rtl).c10 = 6
-- CHECK-NEXT: constant work.top(rtl).c11 = 1.5
-- CHECK-NEXT: constant work.top(rtl).c12 = 3
-- CHECK-NEXT: constant work.top(rtl).c13 = true
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type small is range 0 to 10;
  type ratio is range 0.0 to 10.0;
  constant t : time := 5 ns;
  constant u : time := 7 ns;
  constant n : integer := 9;
  constant c1 : string := to_string(5);
  constant c2 : string := to_string(t / 1 ns);
  constant c3 : string := to_string(-1.5);
  constant c4 : string := std.standard.to_string(6);
  constant c5 : string := to_string(n);
  constant c6 : boolean := minimum(5, 6) = 5;
  constant c7 : boolean := minimum(t / 1 ns, u / 1 ns) < 3;
  constant c8 : boolean := maximum(1.5, 2.5) > 2.0;
  constant c9 : integer := minimum(5, 6);
  constant c10 : small := maximum(5, 6);
  constant c11 : ratio := minimum(1.5, 2.5);
  constant c12 : integer := integer(maximum(2, 3));
  constant c13 : boolean := minimum(5, n) = 5;
begin
end architecture;
