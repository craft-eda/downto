-- An attribute that denotes no type or subtype is no type mark in the signature of an
-- alias or of a subprogram instantiation either (LRM 4.5.3, 6.3, 16.2.2, 16.2.3), each
-- mark for itself.
-- alias_and_instance_signature_with_attribute_marks.vhd is the twin.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:531..535: error[DT0313]: no visible subprogram or literal look matches the signature
-- CHECK-NEXT: t.vhd:575..584: error[DT0330]: the prefix of 'element must be an array, not enumeration type bit
-- CHECK-NEXT: t.vhd:613..621: error[DT0330]: attribute 'stable denotes no type or subtype, so it is no type mark (LRM 6.3)
-- CHECK-NEXT: t.vhd:652..660: error[DT0330]: attribute 'length denotes no type or subtype, so it is no type mark (LRM 6.3)
-- CHECK-NEXT: t.vhd:662..673: error[DT0330]: attribute 'ascending denotes no type or subtype, so it is no type mark (LRM 6.3)
-- CHECK-NEXT: t.vhd:700..708: error[DT0330]: attribute 'base is allowed only as the prefix of another attribute
-- CHECK-NEXT: t.vhd:735..751: error[DT0330]: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: t.vhd:778..784: error[DT0330]: attribute 'note denotes no type or subtype, so it is no type mark (LRM 6.3)
-- CHECK-NEXT: t.vhd:818..826: error[DT0330]: attribute 'length denotes no type or subtype, so it is no type mark (LRM 6.3)
-- CHECK-NEXT: t.vhd:882..890: error[DT0330]: attribute 'base is allowed only as the prefix of another attribute
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type words is array (natural range <>) of bit_vector(1 downto 0);
  signal a : bit;
  signal w : words(0 to 1);
  attribute note : string;
  attribute note of a : signal is "user-defined";
  procedure look(x : bit) is begin end procedure;
  procedure look(x : bit; y : integer) is begin end procedure;
  procedure g generic (type t) parameter (x : bit) is begin end procedure;
  procedure g generic (type t) parameter (x : integer) is begin end procedure;
  alias no_match is look [w'subtype];
  alias no_array is look [a'element];
  alias a_signal is look [a'stable];
  alias two_values is look [w'length, w'ascending];
  alias a_base is look [bit'base];
  alias a_part is look [words(2)'subtype];
  alias a_user is look [a'note];
  procedure of_value is new g [w'length] generic map (t => bit);
  procedure of_base is new g [bit'base] generic map (t => bit);
begin
end architecture;
