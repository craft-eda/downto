-- An attribute that denotes a subtype has no elements and slices (LRM 8.1, 8.3
-- to 8.5), so a part of one is no prefix of 'SUBTYPE and 'ELEMENT (LRM
-- 16.2.2, 16.2.3): the subtype of an object declared so is unknown because of
-- the error (DS-12), in a signal and in a subtype declaration, also with a
-- constraint after it. A part of the object itself is such a prefix.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the subtype of signal s1: error, DT0330 at t.vhd:259..279: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: unknown 1: the subtype of signal s2: error, DT0330 at t.vhd:295..320: the prefix of 'element must be an array, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.3)
-- CHECK-NEXT: unknown 2: the subtype of signal s3: error, DT0330 at t.vhd:336..346: attribute 'base is allowed only as the prefix of another attribute
-- CHECK-NEXT: unknown 3: the subtype of signal s4: error, DT0330 at t.vhd:373..392: the prefix of 'element must be an array
-- CHECK-NEXT: unknown 4: the subtype of signal s5: error, DT0330 at t.vhd:410..430: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: unknown 5: the subtype of signal s6: error, DT0330 at t.vhd:464..483: the prefix of 'subtype must be an object
-- CHECK: signal s0 : type 2
-- CHECK-NEXT: signal s1 : unknown 0
-- CHECK-NEXT: signal s2 : unknown 1
-- CHECK-NEXT: signal s3 : unknown 2
-- CHECK-NEXT: signal s4 : unknown 3
-- CHECK-NEXT: signal s5 : unknown 4
-- CHECK-NEXT: signal s6 : unknown 5
-- CHECK: t.vhd:259..279: error[DT0330]: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: t.vhd:295..320: error[DT0330]: the prefix of 'element must be an array, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.3)
-- CHECK-NEXT: t.vhd:336..346: error[DT0330]: attribute 'base is allowed only as the prefix of another attribute
-- CHECK-NEXT: t.vhd:373..392: error[DT0330]: the prefix of 'element must be an array
-- CHECK-NEXT: t.vhd:410..430: error[DT0330]: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: t.vhd:464..483: error[DT0330]: the prefix of 'subtype must be an object
-- CHECK-NOT: DT0601
-- FILE: t.vhd
entity top is
end entity;
architecture a of top is
  type words is array (natural range <>) of bit_vector(1 downto 0);
  type rec is record e : words(0 to 1); end record;
  signal o : words(0 to 1);
  signal r : rec;
  signal s0 : o(1)'subtype;
  signal s1 : o'subtype(1)'subtype;
  signal s2 : o'subtype(0 to 1)'element;
  signal s3 : words'base(1)'subtype;
  signal s4 : r'subtype.e'element;
  subtype st is o'element(0)'subtype;
  signal s5 : st;
  signal s6 : r'subtype.e'subtype(0 to 1);
begin
end architecture;
