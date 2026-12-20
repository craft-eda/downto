-- The instantiation lists others and all name no labels; only the component
-- name is resolved (LRM 7.3.1).
-- RUN: downto bind --unit work.top e.vhd | FileCheck %s
-- CHECK: work.top(rtl) architecture e.vhd
-- CHECK-NEXT: 117..120 top -> work.top@entity
-- CHECK-NEXT: 161..164 bit -> std.standard.bit@type
-- CHECK-NEXT: 222..225 bit -> std.standard.bit@type
-- CHECK-NEXT: 251..253 u1 -> work.top(rtl).u1@label
-- CHECK-NEXT: 256..260 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 272..276 work -> work@library
-- CHECK-NEXT: 277..281 leaf -> work.leaf@entity
-- CHECK-NEXT: 282..283 a -> work.leaf(a)@architecture
-- CHECK-NEXT: 301..305 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 328..333 other -> work.top(rtl).other@component
-- CHECK-NEXT: 345..349 work -> work@library
-- CHECK-NEXT: 350..354 leaf -> work.leaf@entity
-- CHECK-NEXT: 369..372 bit -> std.standard.bit@type
-- CHECK-NEXT: 387..391 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 402..403 s -> work.top(rtl).s@signal
-- CHECK-NEXT: 413..417 comp -> work.top(rtl).comp@component
-- CHECK-NEXT: 428..429 s -> work.top(rtl).s@signal
-- CHECK-NEXT: 439..444 other -> work.top(rtl).other@component
-- CHECK-NEXT: 455..456 s -> work.top(rtl).s@signal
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
  component comp is
    port (i : in bit);
  end component;
  component other is
    port (i : in bit);
  end component;
  for u1 : comp use entity work.leaf(a);
  for others : comp use open;
  for all : other use entity work.leaf;
  signal s : bit;
begin
  u1 : comp port map (s);
  u2 : comp port map (s);
  u3 : other port map (s);
end;
