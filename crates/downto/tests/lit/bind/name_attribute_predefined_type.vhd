-- Predefined attributes of a type or subtype prefix (LRM 16.2.2) need no
-- declaration; the prefix and the attribute parameter are ordinary names.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 42..43 e -> work.e@entity
-- CHECK-NEXT: 108..111 bit -> std.standard.bit@type
-- CHECK-NEXT: 128..135 integer -> std.standard.integer@type
-- CHECK-NEXT: 157..163 string -> std.standard.string@type
-- CHECK-NEXT: 167..174 integer -> std.standard.integer@type
-- CHECK-NEXT: 175..180 image -> predefined-attribute
-- CHECK-NEXT: 181..182 k -> work.e(a).k@constant
-- CHECK-NEXT: 200..205 state -> work.e(a).state@type
-- CHECK-NEXT: 209..214 state -> work.e(a).state@type
-- CHECK-NEXT: 215..219 succ -> predefined-attribute
-- CHECK-NEXT: 220..224 idle -> work.e(a).idle@literal
-- CHECK-NEXT: 242..247 state -> work.e(a).state@type
-- CHECK-NEXT: 251..256 state -> work.e(a).state@type
-- CHECK-NEXT: 257..262 value -> predefined-attribute
-- CHECK-NEXT: 286..293 integer -> std.standard.integer@type
-- CHECK-NEXT: 297..300 arr -> work.e(a).arr@type
-- CHECK-NEXT: 301..304 low -> predefined-attribute
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  type state is (idle, run);
  type arr is array (0 to 3) of bit;
  constant k : integer := 5;
  constant n : string := integer'image(k);
  constant m : state := state'succ(idle);
  constant v : state := state'value("run");
  constant l : integer := arr'low;
begin
end architecture;
