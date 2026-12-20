-- An attribute specification may name the architecture itself, or use
-- others or all instead of a list of designators (LRM 7.2); others and all
-- are not names.
-- RUN: downto bind --unit work.e attrs.vhd e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 4..8 work -> work@library
-- CHECK-NEXT: 9..14 attrs -> work.attrs@package
-- CHECK-NEXT: 15..18 tag -> work.attrs.tag@attribute
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 62..63 e -> work.e@entity
-- CHECK-NEXT: 83..86 bit -> std.standard.bit@type
-- CHECK-NEXT: 103..110 integer -> std.standard.integer@type
-- CHECK-NEXT: 129..132 tag -> work.attrs.tag@attribute
-- CHECK-NEXT: 136..137 s -> work.e(a).s@signal
-- CHECK-NEXT: 167..170 tag -> work.attrs.tag@attribute
-- CHECK-NEXT: 210..213 tag -> work.attrs.tag@attribute
-- CHECK-NEXT: 252..255 tag -> work.attrs.tag@attribute
-- CHECK-NEXT: 259..260 a -> work.e(a)@architecture
-- FILE: attrs.vhd
package attrs is
  attribute tag : string;
end package;
-- FILE: e.vhd
use work.attrs.tag;
entity e is
end entity;
architecture a of e is
  signal s, t : bit;
  constant c : integer := 1;
  attribute tag of s : signal is "s";
  attribute tag of others : signal is "x";
  attribute tag of all : constant is "y";
  attribute tag of a : architecture is "z";
begin
end architecture;
