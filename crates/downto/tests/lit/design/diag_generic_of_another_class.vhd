-- A generic declared as a signal has no value, in a unit and in a black box
-- (DS-12). Only constants, types, subprograms and packages are generics (LRM
-- 6.5.6.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic g: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of generic g is not evaluated (failed) (in work.leaf(a))
-- CHECK-NEXT: generic g : type 0 = unknown 0 at
-- CHECK-NEXT: generic n : type 0 = 2 at
-- CHECK: unit 1: work.top(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: the value of generic g: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of generic g is not evaluated (failed) (in work.top(a))
-- CHECK-NEXT: instance u1 in block 0: unit 0 at
-- CHECK-NEXT: instance u2 in block 0: black box work.top(a).box at
-- CHECK-NEXT: generic g : type 0 = unknown 0
-- CHECK-NEXT: generic n : type 0 = 2
-- FILE: t.vhd
entity leaf is
  generic (signal g : integer := 1; n : integer := 2);
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
end entity;
architecture a of top is
  component box is
    generic (signal g : integer := 1; n : integer := 2);
  end component;
begin
  u1 : entity work.leaf;
  u2 : box;
end architecture;
