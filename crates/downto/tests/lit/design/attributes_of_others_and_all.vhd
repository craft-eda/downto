-- `others` stands for what no specification before it names, by the name of an
-- alias too, and `all` for everything of the class in the declarative part (DS-5,
-- LRM 7.2). Neither reaches the port, an interface object, nor the signal of
-- the block; the signal GUARD is one of the block.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: attribute work.top(rtl).n of signal a : type 1 = 1 at
-- CHECK-NEXT: attribute work.top(rtl).n of signal b : type 1 = 1 at
-- CHECK-NEXT: attribute work.top(rtl).n of signal c : type 1 = 2 at
-- CHECK-NEXT: attribute work.top(rtl).n of signal d : type 1 = 2 at
-- CHECK-NEXT: attribute work.top(rtl).m of signal a : type 1 = 3 at
-- CHECK-NEXT: attribute work.top(rtl).m of signal b : type 1 = 3 at
-- CHECK-NEXT: attribute work.top(rtl).m of signal c : type 1 = 3 at
-- CHECK-NEXT: attribute work.top(rtl).m of signal d : type 1 = 3 at
-- CHECK-NEXT: attribute work.top(rtl).n of signal guard in block 1 : type 1 = 4 at
-- CHECK-NEXT: attribute work.top(rtl).n of signal e in block 1 : type 1 = 4 at
-- CHECK-NOT: attribute work
-- FILE: t.vhd
entity top is
  port (p : in bit);
end entity;
architecture rtl of top is
  attribute n : integer;
  attribute m : integer;
  signal a, b, c, d : bit;
  alias also_b is b;
  constant k : integer := 1;
  attribute n of a, also_b : signal is 1;
  attribute n of others : signal is 2;
  attribute m of all : signal is 3;
begin
  blk : block (p = '1') is
    signal e : bit;
    attribute n of all : signal is 4;
  begin
  end block;
end architecture;
