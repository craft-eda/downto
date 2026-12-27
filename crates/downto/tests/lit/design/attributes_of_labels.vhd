-- An attribute of a label belongs to what the statement is in the unit: an
-- instance, a process, the block of a block statement, and every block of a
-- generate statement. One that generates no block has its label alone (DS-5,
-- LRM 7.2, 11.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: attribute work.top(rtl).n of instance u : type 2 = 1 at
-- CHECK-NEXT: attribute work.top(rtl).n of process p : type 2 = 2 at
-- CHECK-NEXT: attribute work.top(rtl).n of process a : type 2 = 2 at
-- CHECK-NEXT: attribute work.top(rtl).n of block 1 : type 2 = 3 at
-- CHECK-NEXT: attribute work.top(rtl).n of block 2 : type 2 = 4 at
-- CHECK-NEXT: attribute work.top(rtl).n of block 3 : type 2 = 4 at
-- CHECK-NEXT: attribute work.top(rtl).n of work.top(rtl).none : type 2 = 5 at
-- CHECK-NOT: attribute work
-- FILE: t.vhd
entity top is
begin
  passive : assert true;
end entity;
architecture rtl of top is
  attribute n : integer;
  component leaf is
  end component;
  attribute n of u : label is 1;
  attribute n of p, a : label is 2;
  attribute n of b : label is 3;
  attribute n of g : label is 4;
  attribute n of others : label is 5;
begin
  u : component leaf;
  p : process
  begin
    wait;
  end process;
  a : assert false;
  b : block is
  begin
  end block;
  g : for i in 0 to 1 generate
  begin
    u : component leaf;
  end generate;
  none : if false generate
  end generate;
end architecture;
