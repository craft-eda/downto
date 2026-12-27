-- Only an object has elements and slices (LRM 8.4, 8.5), so what SUBTYPE and
-- ELEMENT denote of a part of a type is not known (DS-12, LRM 16.2.2, 16.2.3).
-- The element subtype of the type itself is. The error is not reported yet
-- (#333).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unknown 0: the subtype of signal by_index: unsupported, DT0600 at
-- CHECK-NEXT: unknown 1: the subtype of signal by_slice: unsupported, DT0600 at
-- CHECK-NEXT: unknown 2: the subtype of signal of_index: unsupported, DT0600 at
-- CHECK-NEXT: unknown 3: the subtype of signal of_slice: unsupported, DT0600 at
-- CHECK: signal by_index : unknown 0,
-- CHECK-NEXT: signal by_slice : unknown 1,
-- CHECK-NEXT: signal of_index : unknown 2,
-- CHECK-NEXT: signal of_slice : unknown 3,
-- CHECK-NEXT: signal of_type : type
-- CHECK-NOT: DT0601
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type words is array (integer range <>) of bit_vector(1 downto 0);
  signal by_index : words(2)'subtype;
  signal by_slice : words(0 to 1)'subtype;
  signal of_index : words(2)'element;
  signal of_slice : words(0 to 1)'element;
  signal of_type : words'element;
begin
end architecture;
