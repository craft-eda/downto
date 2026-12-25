-- A block or generate statement without its label, which is an error, still
-- has its region, and what is declared in it is named by the position of the
-- statement among those of its region without one (DS-10, LRM 11.2, 11.8).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(a)
-- CHECK: unit 0: work.top(a)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 2 range 3 downto 0) of type 0
-- CHECK-NEXT: type 4: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 2 range 0 downto 0) of type 0
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 2 range 1 downto 0) of type 0
-- CHECK-NEXT: signal s : type 0, unresolved at
-- CHECK-NEXT: block 1 ? in 0: block at
-- CHECK-NEXT: constant n of work.top(a).<unlabelled 0>.pk : type 1 = 3 at
-- CHECK-NEXT: constant c of work.top(a).<unlabelled 0>.pk : type 1 = 3 at
-- CHECK-NEXT: signal t : type 3, unresolved at
-- CHECK-NEXT: block 2 ? in 0: for generate, i : type 4 = 0 at
-- CHECK-NEXT: constant n of work.top(a).<unlabelled 1>.pk : type 1 = 0 at
-- CHECK-NEXT: constant c of work.top(a).<unlabelled 1>.pk : type 1 = 0 at
-- CHECK-NEXT: signal t : type 5, unresolved at
-- CHECK-NEXT: block 3 ? in 0: for generate, i : type 4 = 1 at
-- CHECK-NEXT: constant n of work.top(a).<unlabelled 1>.pk : type 1 = 1 at
-- CHECK-NEXT: constant c of work.top(a).<unlabelled 1>.pk : type 1 = 1 at
-- CHECK-NEXT: signal t : type 6, unresolved at
-- FILE: t.vhd
package gp is
  generic (n : integer := 1);
  constant c : integer := n;
end package;
entity top is
end entity;
architecture a of top is
  signal s : bit;
begin
  block
    package pk is new work.gp generic map (n => 3);
    signal t : bit_vector(pk.c downto 0);
  begin
  end block;
  for i in 0 to 1 generate
    package pk is new work.gp generic map (n => i);
    signal t : bit_vector(pk.c downto 0);
  begin
  end generate;
end architecture;
