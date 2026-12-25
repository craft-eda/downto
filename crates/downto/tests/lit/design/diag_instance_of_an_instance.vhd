-- A package instantiation that names a package instance is an error and
-- declares no objects (DS-5, DS-12, LRM 4.9).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.top(a)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: constant g of work.top(a).one : type 0 = 5 at
-- CHECK-NEXT: constant c of work.top(a).one : type 0 = 5 at
-- CHECK-NEXT: constant k : type 0 = 5 at
-- CHECK-NEXT: constant l : type 0 = 5 at
-- CHECK-NEXT: signal s : type 1, unresolved at
-- FILE: t.vhd
package p is
  generic (g : integer := 1);
  constant c : integer := g;
end package;

entity top is
end entity;

architecture a of top is
  package one is new work.p generic map (g => 5);
  package two is new one;
  constant k : integer := one.c;
  constant l : integer := two.c;
  signal s : bit;
begin
end architecture;
