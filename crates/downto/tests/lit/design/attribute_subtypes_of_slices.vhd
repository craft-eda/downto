-- The discrete range of a slice can be a subtype indication, which an attribute
-- can give (LRM 5.3.2.1, 8.5). The subtype of the slice is unknown (DS-12), that
-- of an element of it is not.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: type [[E:[0-9]+]]: std.standard.bit_vector array (type {{[0-9]+}} range 1 downto 0)
-- CHECK: constant of_subtype : unknown {{[0-9]+}} = unknown
-- CHECK-NEXT: signal by_subtype : unknown
-- CHECK-NEXT: signal by_element : unknown
-- CHECK-NEXT: signal by_range : unknown
-- CHECK-NEXT: signal by_dimension : unknown
-- CHECK-NEXT: signal by_reverse : unknown
-- CHECK-NEXT: signal by_name : unknown
-- CHECK-NEXT: signal by_indication : unknown
-- CHECK-NEXT: signal element_of : type [[E]],
-- CHECK-NEXT: signal one_of : type [[E]],
-- CHECK-NEXT: signal at_left : type [[E]],
-- CHECK-NOT: error
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type words is array (integer range <>) of bit_vector(1 downto 0);
  subtype index is integer range 0 to 3;
  type indexes is array (0 to 3) of index;
  signal k : index;
  signal ks : indexes;
  signal back : bit_vector(3 downto 0);
  constant m : words(0 to 5) := (others => "00");
  constant of_subtype : m(k'subtype)'subtype := ("00", "01", "10", "11");
  signal by_subtype : m(k'subtype)'subtype;
  signal by_element : m(ks'element)'subtype;
  signal by_range : m(ks'range)'subtype;
  signal by_dimension : m(ks'range(1))'subtype;
  signal by_reverse : m(back'reverse_range)'subtype;
  signal by_name : m(index)'subtype;
  signal by_indication : m(integer range 1 to 2)'subtype;
  signal element_of : m(k'subtype)'element;
  signal one_of : m(k'subtype)(1)'subtype;
  signal at_left : m(ks'left)'subtype;
begin
end architecture;
