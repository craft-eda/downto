-- A configuration instantiation names a configuration declaration
-- (LRM 11.7.1); formals denote the ports of the configured entity.
-- RUN: downto bind --unit work.top e.vhd | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 175..178 top -> work.top@entity
-- CHECK-NEXT: 195..198 bit -> std.standard.bit@type
-- CHECK-NEXT: 226..230 work -> work@library
-- CHECK-NEXT: 231..239 leaf_cfg -> work.leaf_cfg@configuration
-- CHECK-NEXT: 250..251 i -> formal work.leaf.i@port
-- CHECK-NEXT: 255..256 s -> work.top(rtl).s@signal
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
  signal s : bit;
begin
  u : configuration work.leaf_cfg port map (i => s);
end;
