-- Declarations that depend on one another all cite the error at the first,
-- each in its own instance (u1, u2) and its own block of a generate statement
-- (g), where the same text has another error (DS-12).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: unknown 0: the value of constant first: error, DT0400 at t.vhd:{{[0-9.]+}}: value -3 is outside the range 1 to 2147483647 of positive (in instance :top:u1)
-- CHECK-NEXT: unknown 1: the value of constant second: error, DT0400 at t.vhd:{{[0-9.]+}}: value -3 is outside the range 1 to 2147483647 of positive (in instance :top:u1)
-- CHECK-NEXT: unknown 2: the value of constant third: error, DT0400 at t.vhd:{{[0-9.]+}}: value -3 is outside the range 1 to 2147483647 of positive (in instance :top:u1)
-- CHECK-NEXT: generic n : type 0 = -3 at
-- CHECK-NEXT: constant first : type 1 = unknown 0 at
-- CHECK-NEXT: constant second : type 0 = unknown 1 at
-- CHECK-NEXT: constant third : type 0 = unknown 2 at
-- CHECK: unit 1: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: unknown 0: the value of constant first: error, DT0400 at t.vhd:{{[0-9.]+}}: value -4 is outside the range 1 to 2147483647 of positive (in instance :top:u2)
-- CHECK-NEXT: unknown 1: the value of constant second: error, DT0400 at t.vhd:{{[0-9.]+}}: value -4 is outside the range 1 to 2147483647 of positive (in instance :top:u2)
-- CHECK-NEXT: unknown 2: the value of constant third: error, DT0400 at t.vhd:{{[0-9.]+}}: value -4 is outside the range 1 to 2147483647 of positive (in instance :top:u2)
-- CHECK-NEXT: generic n : type 0 = -4 at
-- CHECK-NEXT: constant first : type 1 = unknown 0 at
-- CHECK-NEXT: constant second : type 0 = unknown 1 at
-- CHECK-NEXT: constant third : type 0 = unknown 2 at
-- CHECK: unit 2: work.top(a)
-- CHECK: type 0: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: positive = std.standard.integer range 1 to 2147483647
-- CHECK-NEXT: type 2: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of constant first: error, DT0400 at t.vhd:{{[0-9.]+}}: value -7 is outside the range 1 to 2147483647 of positive (in instance :top:g(0))
-- CHECK-NEXT: unknown 1: the value of constant second: error, DT0400 at t.vhd:{{[0-9.]+}}: value -7 is outside the range 1 to 2147483647 of positive (in instance :top:g(0))
-- CHECK-NEXT: unknown 2: the value of constant third: error, DT0400 at t.vhd:{{[0-9.]+}}: value -7 is outside the range 1 to 2147483647 of positive (in instance :top:g(0))
-- CHECK-NEXT: unknown 3: the value of constant first: error, DT0400 at t.vhd:{{[0-9.]+}}: value -6 is outside the range 1 to 2147483647 of positive (in instance :top:g(1))
-- CHECK-NEXT: unknown 4: the value of constant second: error, DT0400 at t.vhd:{{[0-9.]+}}: value -6 is outside the range 1 to 2147483647 of positive (in instance :top:g(1))
-- CHECK-NEXT: unknown 5: the value of constant third: error, DT0400 at t.vhd:{{[0-9.]+}}: value -6 is outside the range 1 to 2147483647 of positive (in instance :top:g(1))
-- CHECK-NEXT: block 1 g in 0: for generate, i : type 0 = 0 at
-- CHECK-NEXT: constant first : type 1 = unknown 0 at
-- CHECK-NEXT: constant second : type 2 = unknown 1 at
-- CHECK-NEXT: constant third : type 2 = unknown 2 at
-- CHECK-NEXT: block 2 g in 0: for generate, i : type 0 = 1 at
-- CHECK-NEXT: constant first : type 1 = unknown 3 at
-- CHECK-NEXT: constant second : type 2 = unknown 4 at
-- CHECK-NEXT: constant third : type 2 = unknown 5 at
-- CHECK-NEXT: instance u1 in block 0: unit 0 at
-- CHECK-NEXT: instance u2 in block 0: unit 1 at
-- FILE: t.vhd
entity leaf is
  generic (n : integer);
end entity;
architecture a of leaf is
  constant first : positive := n;
  constant second : integer := first + 1;
  constant third : integer := second + 1;
begin
end architecture;
entity top is
end entity;
architecture a of top is
begin
  u1 : entity work.leaf generic map (n => -3);
  u2 : entity work.leaf generic map (n => -4);
  g : for i in 0 to 1 generate
    constant first : positive := i - 7;
    constant second : integer := first + 1;
    constant third : integer := second + 1;
  begin
  end generate;
end architecture;
