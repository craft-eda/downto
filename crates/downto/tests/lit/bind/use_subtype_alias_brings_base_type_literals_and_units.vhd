-- An alias of a subtype implicitly aliases the literals, units and
-- predefined operations of its base type (LRM 6.6.3 c to e), so a use clause
-- of the alias's package makes them visible. GHDL agrees; NVC 1.23.1 does
-- not declare them for subtype aliases.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.as2(a) architecture e.vhd
-- CHECK-NEXT: 343..346 as2 -> work.as2@entity
-- CHECK-NEXT: 366..367 w -> work.r.w@alias
-- CHECK-NEXT: 371..374 red -> work.q.red@literal
-- CHECK-NEXT: 392..393 s -> work.r.s@alias
-- CHECK-NEXT: 399..401 cm -> work.q.cm@unit
-- CHECK-NEXT: 419..426 boolean -> std.standard.boolean@type
-- CHECK-NEXT: 430..432 c1 -> work.as2(a).c1@constant
-- CHECK-NEXT: 435..440 green -> work.q.green@literal
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package q is
  type color is (red, green);
  subtype warm is color range red to red;
  type len is range 0 to 100 units mm; cm = 10 mm; end units;
  subtype short is len range 0 mm to 10 mm;
end package;
package r is
  alias w is work.q.warm;
  alias s is work.q.short;
end package;
use work.r.all;
entity as2 is
end entity;
architecture a of as2 is
  constant c1 : w := red;
  constant c2 : s := 3 cm;
  constant c3 : boolean := c1 = green;
begin
end architecture;
