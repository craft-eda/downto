-- A user-defined attribute name denotes the attribute declaration
-- (LRM 6.7, 8.6); the attribute specification names the attribute and its
-- entity designators (LRM 7.2).
-- RUN: downto bind --unit work.e attrs.vhd e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 4..8 work -> work@library
-- CHECK-NEXT: 9..14 attrs -> work.attrs@package
-- CHECK-NEXT: 44..49 speed -> work.attrs.speed@attribute
-- CHECK-NEXT: 53..54 e -> work.e@entity
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 100..101 e -> work.e@entity
-- CHECK-NEXT: 118..121 bit -> std.standard.bit@type
-- CHECK-NEXT: 135..140 speed -> work.attrs.speed@attribute
-- CHECK-NEXT: 144..145 s -> work.e(a).s@signal
-- CHECK-NEXT: 176..183 integer -> std.standard.integer@type
-- CHECK-NEXT: 187..188 e -> work.e@entity
-- CHECK-NEXT: 189..194 speed -> work.attrs.speed@attribute
-- CHECK-NEXT: 211..218 integer -> std.standard.integer@type
-- CHECK-NEXT: 222..223 s -> work.e(a).s@signal
-- CHECK-NEXT: 224..229 speed -> work.attrs.speed@attribute
-- FILE: attrs.vhd
package attrs is
  attribute speed : integer;
end package;
-- FILE: e.vhd
use work.attrs.all;
entity e is
  attribute speed of e : entity is 3;
end entity;
architecture a of e is
  signal s : bit;
  attribute speed of s : signal is 4;
  constant k : integer := e'speed;
  constant j : integer := s'speed;
begin
end architecture;
