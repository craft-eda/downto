-- The formal designators of a component instantiation's generic and port
-- maps denote the local generics and ports of the component (LRM 6.5.7.2,
-- 6.5.7.3, 11.7.2).
-- RUN: downto bind --unit work.top e.vhd | FileCheck %s
-- CHECK: work.top entity e.vhd
-- CHECK-NEXT: work.top(a) architecture e.vhd
-- CHECK-NEXT: 44..47 top -> work.top@entity
-- CHECK-NEXT: 87..94 natural -> std.standard.natural@subtype
-- CHECK-NEXT: 119..122 bit -> std.standard.bit@type
-- CHECK-NEXT: 132..135 bit -> std.standard.bit@type
-- CHECK-NEXT: 171..174 bit -> std.standard.bit@type
-- CHECK-NEXT: 189..192 sub -> work.top(a).sub@component
-- CHECK-NEXT: 206..207 w -> formal work.top(a).sub.w@generic
-- CHECK-NEXT: 224..225 a -> formal work.top(a).sub.a@port
-- CHECK-NEXT: 229..230 x -> work.top(a).x@signal
-- CHECK-NEXT: 232..233 y -> formal work.top(a).sub.y@port
-- CHECK-NEXT: 237..238 z -> work.top(a).z@signal
-- CHECK-NEXT: 258..261 sub -> work.top(a).sub@component
-- CHECK-NEXT: 272..273 y -> formal work.top(a).sub.y@port
-- CHECK-NEXT: 277..278 z -> work.top(a).z@signal
-- CHECK-NEXT: 280..281 a -> formal work.top(a).sub.a@port
-- CHECK-NEXT: 285..286 x -> work.top(a).x@signal
-- FILE: e.vhd
entity top is
end entity;
architecture a of top is
  component sub is
    generic (w : natural := 1);
    port (a : in bit; y : out bit);
  end component;
  signal x, z : bit;
begin
  u0 : sub generic map (w => 2) port map (a => x, y => z);
  u1 : component sub port map (y => z, a => x);
end architecture;
