-- A component configuration may bind an instance to a configuration; its
-- formals are those of the configured entity (LRM 7.3.2.2).
-- RUN: downto bind --unit work.c e.vhd | FileCheck %s
-- CHECK: work.c configuration e.vhd
-- CHECK-NEXT: 407..410 top -> work.top@entity
-- CHECK-NEXT: 420..423 rtl -> work.top(rtl)@architecture
-- CHECK-NEXT: 432..433 u -> work.top(rtl).u@label
-- CHECK-NEXT: 436..440 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 465..469 work -> work@library
-- CHECK-NEXT: 470..478 leaf_cfg -> work.leaf_cfg@configuration
-- CHECK-NEXT: 492..493 w -> formal work.leaf.w@generic
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity leaf is
  generic (w : natural := 1);
  port (i : in bit);
end;
architecture a of leaf is
begin
end;
configuration leaf_cfg of leaf is
  for a
  end for;
end;
entity top is
  generic (k : natural := 1);
end;
architecture rtl of top is
  component comp is
    generic (w : natural := 1);
    port (i : in bit);
  end component;
  signal s : bit;
begin
  u : comp port map (s);
end;
configuration c of top is
  for rtl
    for u : comp
      use configuration work.leaf_cfg generic map (w => 2);
    end for;
  end for;
end;
