-- The subtype conversion of an assignment is written wherever an index range
-- differs, that of an element too, at any depth (DS-9, LRM 9.3.6, 10.5.2.1).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 7 downto 4) of type 1
-- CHECK-NEXT: type 3: work.top(rtl).rows array (type 0 range 0 to 2) of type 2
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 5: work.top(rtl).rows array (type 0 range 0 to 2) of type 4
-- CHECK-NEXT: type 6: work.top(rtl).named record (tag : type 1; data : type 2)
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 0 range 0 to 3) of type 1
-- CHECK-NEXT: type 8: work.top(rtl).named record (tag : type 1; data : type 7)
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 10: work.top(rtl).named record (tag : type 1; data : type 9)
-- CHECK-NEXT: type 11: work.top(rtl).deep array (type 0 range 0 to 1) of type 10
-- CHECK-NEXT: type 12: std.standard.bit_vector array (type 0 range 0 to 1) of type 1
-- CHECK-NEXT: type 13: work.top(rtl).named record (tag : type 1; data : type 12)
-- CHECK-NEXT: type 14: work.top(rtl).deep array (type 0 range 0 to 1) of type 13
-- CHECK-NEXT: signal a : type 3, unresolved at
-- CHECK-NEXT: signal c : type 3, unresolved at
-- CHECK-NEXT: signal b : type 5, unresolved at
-- CHECK-NEXT: signal r : type 6, unresolved at
-- CHECK-NEXT: signal s : type 8, unresolved at
-- CHECK-NEXT: signal x : type 11, unresolved at
-- CHECK-NEXT: signal y : type 14, unresolved at
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: b <= a as type 5
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: c <= a
-- CHECK-NEXT: process in block 0: assignment on r at
-- CHECK-NEXT: s <= r as type 8
-- CHECK-NEXT: process in block 0: assignment on x at
-- CHECK-NEXT: y <= x as type 14
-- FILE: t.vhd
entity top is
end entity;
architecture rtl of top is
  type rows is array (natural range <>) of bit_vector;
  type named is record
    tag  : bit;
    data : bit_vector;
  end record;
  type deep is array (natural range <>) of named;
  signal a, c : rows(0 to 2)(7 downto 4);
  signal b : rows(0 to 2)(3 downto 0);
  signal r : named(data(7 downto 4));
  signal s : named(data(0 to 3));
  signal x : deep(0 to 1)(data(1 downto 0));
  signal y : deep(0 to 1)(data(0 to 1));
begin
  b <= a;
  c <= a;
  s <= r;
  y <= x;
end architecture;
