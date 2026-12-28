-- A type has no elements or slices (LRM 8.4, 8.5), and a conversion is neither a name
-- nor a function call (LRM 8.1), so none is the prefix of 'SUBTYPE, which is an object
-- (LRM 16.2.2), or of 'ELEMENT, which is an array object or an array subtype (LRM
-- 16.2.3). subtype_and_element_of_parts_of_objects.vhd is the twin.
-- RUN: not downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:257..273: error[DT0330]: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: t.vhd:289..310: error[DT0330]: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: t.vhd:326..342: error[DT0330]: the prefix of 'element must be an array, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.3)
-- CHECK-NEXT: t.vhd:358..379: error[DT0330]: the prefix of 'element must be an array, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.3)
-- CHECK-NEXT: t.vhd:395..411: error[DT0330]: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: t.vhd:427..443: error[DT0330]: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: t.vhd:459..475: error[DT0330]: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: t.vhd:491..510: error[DT0330]: the prefix of 'element must be an array, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.3)
-- CHECK-NEXT: t.vhd:526..546: error[DT0330]: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: t.vhd:563..587: error[DT0330]: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NEXT: t.vhd:615..638: error[DT0330]: the prefix of 'subtype must be an object, not an index, slice or conversion written with a type (LRM 8.1, 8.4, 8.5, 16.2.2)
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type words is array (integer range <>) of bit_vector(1 downto 0);
  type rec is record a : words(0 to 1); end record;
  alias other is words;
  signal o : words(0 to 1);
  signal r : rec;
  signal s1 : words(2)'subtype;
  signal s2 : words(0 to 1)'subtype;
  signal s3 : words(2)'element;
  signal s4 : words(0 to 1)'element;
  signal s5 : other(2)'subtype;
  signal s6 : words(o)'subtype;
  signal s7 : rec(r).a'subtype;
  signal s8 : words(o)(0)'element;
  signal s9 : o'subtype(1)'subtype;
  signal s10 : words(2)'subtype'element;
  constant c : integer := words(2)'subtype'length;
begin
end architecture;
