-- An entity aspect may select an entity from any library whose logical name
-- is visible (LRM 7.3.2.2, 13.2); formals denote that entity's ports.
-- RUN: downto bind --unit work.top util=leaf.vhd top.vhd | FileCheck %s
-- CHECK: work.top(rtl) architecture top.vhd
-- CHECK-NEXT: 53..56 top -> work.top@entity
-- CHECK-NEXT: 73..76 bit -> std.standard.bit@type
-- CHECK-NEXT: 97..101 util -> util@library
-- CHECK-NEXT: 102..106 leaf -> util.leaf@entity
-- CHECK-NEXT: 107..108 a -> util.leaf(a)@architecture
-- CHECK-NEXT: 120..121 i -> formal util.leaf.i@port
-- CHECK-NEXT: 125..126 s -> work.top(rtl).s@signal
-- CHECK-NOT: unresolved
-- FILE: leaf.vhd
entity leaf is
  port (i : in bit);
end;
architecture a of leaf is
begin
end;
-- FILE: top.vhd
library util;
entity top is
end;
architecture rtl of top is
  signal s : bit;
begin
  u : entity util.leaf(a) port map (i => s);
end;
