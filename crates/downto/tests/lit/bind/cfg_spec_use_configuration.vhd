-- An entity aspect may name a configuration declaration (LRM 7.3.2.2).
-- RUN: downto bind --unit work.top e.vhd | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 175..178 top -> work.top@entity
-- CHECK-NEXT: 219..222 bit -> std.standard.bit@type
-- CHECK-NEXT: 248..249 u -> work.top(rtl).u@label
-- CHECK-NEXT: 252..256 leaf -> work.top(rtl).leaf@component
-- CHECK-NEXT: 275..279 work -> work@library
-- CHECK-NEXT: 280..288 leaf_cfg -> work.leaf_cfg@configuration
-- CHECK-NEXT: 303..306 bit -> std.standard.bit@type
-- CHECK-NEXT: 320..324 leaf -> work.top(rtl).leaf@component
-- CHECK-NEXT: 335..336 s -> work.top(rtl).s@signal
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity leaf is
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
end;
architecture rtl of top is
  component leaf is
    port (i : in bit);
  end component;
  for u : leaf use configuration work.leaf_cfg;
  signal s : bit;
begin
  u : leaf port map (s);
end;
