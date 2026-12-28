-- A signature whose marks denote no subprogram's types selects none (LRM 4.5.3, 7.2),
-- and a mark that denotes no type or subtype is no type mark (LRM 6.3, 16.2): neither
-- specification is passed over. A generic type of an interface package is distinct from
-- every other type (LRM 6.5.3). signature_with_attribute_marks.vhd is the twin.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:275..279: error[DT0331]: no subprogram or enumeration literal look of this declarative part matches the signature
-- CHECK-NEXT: t.vhd:707..711: error[DT0331]: procedure look already has a value of attribute note
-- CHECK-NEXT: t.vhd:776..780: error[DT0331]: no subprogram or enumeration literal look of this declarative part matches the signature
-- CHECK-NEXT: t.vhd:853..862: error[DT0330]: the prefix of 'element must be an array, not enumeration type bit
-- CHECK-NEXT: t.vhd:917..929: error[DT0330]: attribute 'base is allowed only as the prefix of another attribute
-- CHECK-NEXT: t.vhd:980..988: error[DT0330]: attribute 'length denotes no type or subtype, so it is no type mark (LRM 6.3)
-- CHECK-NEXT: t.vhd:1040..1056: error[DT0330]: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: t.vhd:1116..1137: error[DT0330]: no visible subprogram or enumeration literal look matches the signature
-- CHECK-NOT: error
-- FILE: t.vhd
package holder is
  generic (type t);
end package;
package gp is
  generic (package h is new work.holder generic map (<>);
           package i is new work.holder generic map (<>));
  procedure look(x : h.t);
  procedure look(x : bit);
  attribute note : string;
  attribute note of look [i.t] : procedure is "another type";
end package;
entity top is
end entity;
architecture rtl of top is
  type words is array (natural range <>) of bit_vector(1 downto 0);
  signal a : bit;
  signal w : words(0 to 1);
  procedure look(x : bit) is begin end procedure;
  procedure look(x : integer) is begin end procedure;
  attribute note : string;
  attribute note of look [a'subtype] : procedure is "bit";
  attribute note of look [w'element'element] : procedure is "twice";
  attribute note of look [w'subtype] : procedure is "no such";
  attribute note of look [a'element] : procedure is "no array";
  attribute note of look [integer'base] : procedure is "base";
  attribute note of look [w'length] : procedure is "value";
  attribute note of look [words(2)'subtype] : procedure is "part of a type";
  constant c : string := look [w'element]'note;
begin
end architecture;
