-- A for generate statement has one block for each value of its parameter, in
-- the order of the range, and none for a null range. An if or case generate
-- statement has the block of the chosen alternative or none (DS-6, LRM 11.8,
-- 14.5.3). The declarations of a block name it.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: generic i : type 0 = 1 at
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: generic i : type 0 = 0 at
-- CHECK: unit 2: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: kind_t = work.top(rtl).kind_t enumeration (none, small, big) range none to big
-- CHECK-NEXT: type 2: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 3: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 0 range 1 downto 0) of type 3
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 0 range 0 downto 0) of type 3
-- CHECK-NEXT: type 6: work.top(rtl).kind_t enumeration (none, small, big) range none to big
-- CHECK-NEXT: type 7: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: generic n : type 0 = 2 at
-- CHECK-NEXT: constant kind : type 1 = small at
-- CHECK-NEXT: block 1 down in 0: for generate, i : type 2 = 1 at
-- CHECK-NEXT: signal s : type 4, unresolved at
-- CHECK-NEXT: block 2 down in 0: for generate, i : type 2 = 0 at
-- CHECK-NEXT: signal s : type 5, unresolved at
-- CHECK-NEXT: block 3 named in 0: for generate, k : type 6 = small at
-- CHECK-NEXT: block 4 named in 0: for generate, k : type 6 = big at
-- CHECK-NEXT: block 5 pick in 0: alternative 0 two at
-- CHECK-NEXT: signal s : type 3, unresolved at
-- CHECK-NEXT: block 6 choose in 0: alternative 1 l at
-- CHECK-NEXT: signal s : type 7, unresolved at
-- CHECK-NEXT: block 7 inner in 6: alternative 1 at
-- CHECK-NEXT: constant c : type 7 = 3 at
-- CHECK-NEXT: instance u in block 1: unit 0 at
-- CHECK-NEXT: instance u in block 2: unit 1 at
-- FILE: t.vhd
entity leaf is
  generic (
    i : integer);
end entity;
architecture rtl of leaf is
begin
end architecture;
entity top is
  generic (
    n : natural := 2);
end entity;
architecture rtl of top is
  type kind_t is (none, small, big);
  constant kind : kind_t := small;
begin
  down : for i in n - 1 downto 0 generate
    signal s : bit_vector(i downto 0);
  begin
    u : entity work.leaf generic map (i);
  end generate;
  empty : for i in 1 to 0 generate
    u : entity work.leaf generic map (i);
  end generate;
  named : for k in small to big generate
  end generate;
  pick : if two : n = 2 generate
    signal s : bit;
  begin
  end two;
  elsif n = 3 generate
    signal s : bit;
  begin
  end;
  else other : generate
    signal s : bit_vector(1 to 2);
  begin
  end other;
  end generate;
  skip : if n = 7 generate
    signal t : bit;
  begin
  end generate;
  choose : case kind generate
    when none =>
      signal s : bit;
    begin
    when l : small | big =>
      signal s : integer;
    begin
      inner : if n > 5 generate
      else generate
        constant c : integer := n + 1;
      begin
      end;
      end generate;
    end l;
  end generate;
end architecture;
