-- A configuration specification in a block statement names the instances
-- and components of that block (LRM 7.3.1, 11.2).
-- RUN: downto bind --unit work.top e.vhd | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 117..120 top -> work.top@entity
-- CHECK-NEXT: 137..140 bit -> std.standard.bit@type
-- CHECK-NEXT: 203..206 bit -> std.standard.bit@type
-- CHECK-NEXT: 236..237 u -> work.top(rtl).blk.u@label
-- CHECK-NEXT: 240..244 comp -> work.top(rtl).blk.comp@component
-- CHECK-NEXT: 256..260 work -> work@library
-- CHECK-NEXT: 261..265 leaf -> work.leaf@entity
-- CHECK-NEXT: 266..267 a -> work.leaf(a)@architecture
-- CHECK-NEXT: 286..290 comp -> work.top(rtl).blk.comp@component
-- CHECK-NEXT: 301..302 s -> work.top(rtl).s@signal
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity leaf is
  port (i : in bit);
end;
architecture a of leaf is
begin
end;
entity top is
end;
architecture rtl of top is
  signal s : bit;
begin
  blk : block
    component comp is
      port (i : in bit);
    end component;
    for u : comp use entity work.leaf(a);
  begin
    u : comp port map (s);
  end block;
end;
