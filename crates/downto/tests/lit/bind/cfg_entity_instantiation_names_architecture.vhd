-- A direct entity instantiation names the entity and optionally its
-- architecture (LRM 7.3.2.2, 11.7.1); formals denote the entity's generics
-- and ports.
-- RUN: downto bind --unit work.top e.vhd | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 184..187 top -> work.top@entity
-- CHECK-NEXT: 204..207 bit -> std.standard.bit@type
-- CHECK-NEXT: 229..233 work -> work@library
-- CHECK-NEXT: 234..238 leaf -> work.leaf@entity
-- CHECK-NEXT: 239..240 b -> work.leaf(b)@architecture
-- CHECK-NEXT: 255..256 w -> formal work.leaf.w@generic
-- CHECK-NEXT: 273..274 i -> formal work.leaf.i@port
-- CHECK-NEXT: 278..279 s -> work.top(rtl).s@signal
-- CHECK-NEXT: 296..300 work -> work@library
-- CHECK-NEXT: 301..305 leaf -> work.leaf@entity
-- CHECK-NEXT: 316..317 s -> work.top(rtl).s@signal
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity leaf is
  generic (w : natural := 1);
  port (i : in bit);
end;
architecture a of leaf is
begin
end;
architecture b of leaf is
begin
end;
entity top is
end;
architecture rtl of top is
  signal s : bit;
begin
  u1 : entity work.leaf(b) generic map (w => 2) port map (i => s);
  u2 : entity work.leaf port map (s);
end;
