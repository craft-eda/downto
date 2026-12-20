-- A block configuration for a for generate statement without an index
-- specification configures all of its block statements (LRM 3.4.2).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 368..371 top -> work.top@entity
-- CHECK-NEXT: 381..384 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 393..394 g -> work.top(rtl).g@label
-- CHECK-NEXT: 411..415 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 427..431 work -> work@library
-- CHECK-NEXT: 432..436 leaf -> work.leaf@entity
-- CHECK-NEXT: 437..438 a -> work.leaf(a)@architecture
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity leaf is
  generic (w : natural := 1);
  port (i : in bit);
end;
architecture a of leaf is
begin
end;
entity top is
end;
architecture rtl of top is
  component comp is
    generic (w : natural := 1);
    port (i : in bit);
  end component;
  signal s : bit;
begin
  g : for j in 0 to 3 generate
    u : comp port map (s);
  end generate;
end;
configuration c of top is
  for rtl
    for g
      for all : comp use entity work.leaf(a); end for;
    end for;
  end for;
end;
