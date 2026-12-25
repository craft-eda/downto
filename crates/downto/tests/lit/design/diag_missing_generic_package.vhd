-- A generic package whose uninstantiated package does not exist denotes
-- nothing, also where its actual is an instance that depends on a generic
-- (DS-12, LRM 6.5.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.leaf(a)
-- CHECK: unknown 0: what generic package p denotes: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what generic package p denotes is not evaluated (failed) (in work.leaf(a))
-- CHECK-NEXT: generic p : package is unknown 0 at
-- CHECK: unit 1: work.top(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: generic n : type 0 = 2 at
-- CHECK-NEXT: constant n of work.top(a).c : type 0 = 2 at
-- CHECK-NEXT: instance u in block 0: unit 0 at
-- FILE: t.vhd
package gp is
  generic (n : integer := 1);
end package;
entity leaf is
  generic (package p is new work.missing generic map (<>));
end entity;
architecture a of leaf is
begin
end architecture;
entity top is
  generic (n : integer := 2);
end entity;
architecture a of top is
  package c is new work.gp generic map (n => n);
begin
  u : entity work.leaf generic map (p => c);
end architecture;
