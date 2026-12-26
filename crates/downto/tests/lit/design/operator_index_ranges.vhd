-- A shift or rotation has the index range of its operand. A concatenation of
-- null arrays is the right one, and any other starts at the left bound of
-- the index subtype (DS-9, LRM 9.2.4, 9.2.5).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 3 downto 0) of type 2
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 0 to -1) of type 2
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 1 range 7 to 6) of type 2
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 1 range 0 to 3) of type 2
-- CHECK-NEXT: port n : in type 0, unresolved at
-- CHECK-NEXT: port v : in type 3, unresolved at
-- CHECK-NEXT: port none : in type 4, unresolved at
-- CHECK-NEXT: port right_none : in type 5, unresolved at
-- CHECK-NEXT: signal a : type 3, unresolved at
-- CHECK-NEXT: signal b : type 3, unresolved at
-- CHECK-NEXT: signal c : type 3, unresolved at
-- CHECK-NEXT: signal d : type 3, unresolved at
-- CHECK-NEXT: signal e : type 5, unresolved at
-- CHECK-NEXT: signal f : type 4, unresolved at
-- CHECK-NEXT: signal g : type 6, unresolved at
-- CHECK-NEXT: process in block 0: assignment on v, n at
-- CHECK-NEXT: a <= (v rol n) : type 3
-- CHECK-NEXT: process in block 0: assignment on v, n at
-- CHECK-NEXT: b <= (v ror n) : type 3
-- CHECK-NEXT: process in block 0: assignment on v, n at
-- CHECK-NEXT: c <= (v sll n) : type 3
-- CHECK-NEXT: process in block 0: assignment on v, n at
-- CHECK-NEXT: d <= (v sra n) : type 3
-- CHECK-NEXT: process in block 0: assignment on none, right_none at
-- CHECK-NEXT: e <= (none & right_none) : type 5
-- CHECK-NEXT: process in block 0: assignment on right_none, none at
-- CHECK-NEXT: f <= (right_none & none) : type 4
-- CHECK-NEXT: process in block 0: assignment on none, v at
-- CHECK-NEXT: g <= (none & v) : type 6
-- FILE: t.vhd
entity top is
  port (n : in integer; v : in bit_vector(3 downto 0); none : in bit_vector(0 to -1);
        right_none : in bit_vector(7 to 6));
end entity;
architecture rtl of top is
  signal a, b, c, d : bit_vector(3 downto 0);
  signal e : bit_vector(7 to 6);
  signal f : bit_vector(0 to -1);
  signal g : bit_vector(0 to 3);
begin
  a <= v rol n;
  b <= v ror n;
  c <= v sll n;
  d <= v sra n;
  e <= none & right_none;
  f <= right_none & none;
  g <= none & v;
end architecture;
