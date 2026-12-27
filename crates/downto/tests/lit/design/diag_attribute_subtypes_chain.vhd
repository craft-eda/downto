-- The prefix of 'SUBTYPE is an object (LRM 16.2.2), which an attribute that
-- denotes a subtype is not: the subtype is unknown because of that error.
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown {{[0-9]+}}: the subtype of signal of_subtype: error, DT0330
-- CHECK: unknown {{[0-9]+}}: the subtype of signal of_element: error, DT0330
-- CHECK: unknown {{[0-9]+}}: the subtype of signal of_both: error, DT0330
-- CHECK: unknown {{[0-9]+}}: the subtype of signal of_base: error, DT0330
-- CHECK: unknown {{[0-9]+}}: the subtype of signal base_of: error, DT0330
-- CHECK: signal right : type
-- CHECK-NOT: DT0601
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type words is array (natural range <>) of bit_vector(1 to 2);
  subtype sub is words(0 to 3);
  signal s : bit_vector(1 to 2);
  signal w : sub;
  signal of_subtype : s'subtype'subtype;
  signal of_element : w'element'subtype;
  signal of_both : w'subtype'element'subtype;
  signal of_base : sub'base'subtype;
  signal base_of : s'subtype'base;
  signal right : w'subtype'element;
begin
end architecture;
