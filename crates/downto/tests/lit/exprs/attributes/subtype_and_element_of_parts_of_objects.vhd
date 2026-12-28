-- An element or slice of an object is an object, so it is the prefix of 'SUBTYPE and, as
-- an array, of 'ELEMENT (LRM 8.4, 8.5, 16.2.2, 16.2.3); 'ELEMENT is of an array subtype
-- too. diag_subtype_and_element_of_parts_of_types.vhd is the twin.
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: 498..517 o(1)'subtype'length : std.standard.integer (from universal_integer) attribute length
-- CHECK-NOT: error
-- CHECK-NOT: DT0600
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type words is array (integer range <>) of bit_vector(1 downto 0);
  subtype two is words(0 to 1);
  type rec is record a : two; end record;
  signal o : two;
  signal r : rec;
  signal s1 : o(1)'subtype;
  signal s2 : o(0 to 1)'subtype;
  signal s3 : o(1)'element;
  signal s4 : o(0 to 1)'element;
  signal s5 : r.a(0)'subtype;
  signal s6 : two'element;
  signal s7 : words'element;
  signal s8 : o'subtype'element;
  constant c : integer := o(1)'subtype'length;
begin
end architecture;
