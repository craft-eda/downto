-- A subtype with an error that an array name has for its discrete range makes
-- the name a slice still, not an element (LRM 8.5): what SUBTYPE and ELEMENT
-- denote of it is unknown because of that error alone (DS-12, LRM 16.2.2,
-- 16.2.3), also through an alias of the subtype (LRM 6.6.3). An object with an
-- error for an index leaves the name an element (LRM 8.4).
-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 1: the subtype of signal by_name: error, DT0206 at t.vhd:{{[0-9.]+}}: integerrange is not declared
-- CHECK-NEXT: unknown 2: the subtype of signal by_alias: error, DT0206 at t.vhd:{{[0-9.]+}}: integerrange is not declared
-- CHECK-NEXT: unknown 3: the subtype of signal by_element: error, DT0206 at t.vhd:{{[0-9.]+}}: integerrange is not declared
-- CHECK: signal by_name : unknown 1, unresolved at
-- CHECK-NEXT: signal by_alias : unknown 2, unresolved at
-- CHECK-NEXT: signal by_element : unknown 3, unresolved at
-- CHECK-NEXT: signal by_object : type 3, unresolved at
-- CHECK-NEXT: signal after_it : type 2, unresolved at
-- CHECK-NOT: DT0
-- CHECK: error[DT0206]: integerrange is not declared
-- CHECK-NEXT: error[DT0101]: expected ';'
-- CHECK-NEXT: error[DT0206]: missing is not declared
-- CHECK-NOT: DT0
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type words is array (integer range <>) of bit_vector(1 downto 0);
  subtype index is integerrange 0 to 3;
  alias other is index;
  constant m : words(0 to 5) := (others => "00");
  constant i : missing := 2;
  signal by_name : m(index)'subtype;
  signal by_alias : m(other)'subtype;
  signal by_element : m(index)'element;
  signal by_object : m(i)'subtype;
  signal after_it : bit;
begin
end architecture;
