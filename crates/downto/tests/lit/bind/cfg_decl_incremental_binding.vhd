-- A binding indication without an entity aspect is an incremental binding of
-- an instance bound by a configuration specification (LRM 7.3.2.1); its
-- formals are left for elaboration.
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 345..348 top -> work.top@entity
-- CHECK-NEXT: 358..361 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 370..371 u -> work.top(rtl).u@label
-- CHECK-NEXT: 374..378 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 398..399 w -> formal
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
    port (p : in bit);
  end component;
  for u : comp use entity work.leaf(a) port map (i => p);
  signal s : bit;
begin
  u : comp port map (s);
end;
configuration c of top is
  for rtl
    for u : comp
      generic map (w => 4);
    end for;
  end for;
end;
