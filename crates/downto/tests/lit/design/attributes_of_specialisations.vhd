-- The value of an attribute is that of each elaboration (DS-2, DS-5, LRM
-- 14.4.3.2): it depends on the generics of the instance, constants and types, and
-- on the generate parameter. Instances that agree share it.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.leaf(rtl)
-- CHECK: attribute work.leaf.size of port p : type 0 = 8 at
-- CHECK-NEXT: attribute work.leaf.first of port p : type 0 = 9 at
-- CHECK-NEXT: attribute work.leaf.size of signal s in block 1 : type 0 = 5 at
-- CHECK-NEXT: attribute work.leaf.size of signal s in block 2 : type 0 = 6 at
-- CHECK: unit 1: work.leaf(rtl)
-- CHECK: attribute work.leaf.size of port p : type 0 = 16 at
-- CHECK-NEXT: attribute work.leaf.first of port p : type 1 = '1' at
-- CHECK-NEXT: attribute work.leaf.size of signal s in block 1 : type 0 = 9 at
-- CHECK-NEXT: attribute work.leaf.size of signal s in block 2 : type 0 = 10 at
-- CHECK: unit 2: work.top(rtl)
-- CHECK-NOT: attribute work
-- FILE: t.vhd
entity leaf is
  generic (width : integer; type t; init : t);
  port (p : in bit);
  attribute size : integer;
  attribute first : t;
  attribute size of p : signal is width * 2;
  attribute first of p : signal is init;
end entity;
architecture rtl of leaf is
begin
  g : for i in 1 to 2 generate
    signal s : bit;
    attribute size of s : signal is width + i;
  begin
  end generate;
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal x : bit;
begin
  a : entity work.leaf generic map (4, integer, 9) port map (x);
  b : entity work.leaf generic map (8, bit, '1') port map (x);
  c : entity work.leaf generic map (8, bit, '1') port map (x);
end architecture;
