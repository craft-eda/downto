-- The choices of an aggregate are evaluated and a record element is its
-- position. With `others` the aggregate has the index range of its context,
-- else that of its choices or, with positions alone, one of as many elements
-- (DS-9, LRM 9.3.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 1 range 1 downto 0) of type 0
-- CHECK-NEXT: type 3: std.standard.integer range 0 to 3
-- CHECK-NEXT: type 4: pair = work.top(rtl).pair record (first : type 0; second : type 2)
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 1 range 3 downto 0) of type 0
-- CHECK-NEXT: type 6: work.top(rtl).pair record (first : type 0; second : type 2)
-- CHECK-NEXT: type 7: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port b : in type 0, unresolved at
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: port i : in type 3, unresolved at
-- CHECK-NEXT: signal p1 : type 4, unresolved at
-- CHECK-NEXT: signal p2 : type 4, unresolved at
-- CHECK-NEXT: signal w1 : type 5, unresolved at
-- CHECK-NEXT: signal w2 : type 5, unresolved at
-- CHECK-NEXT: signal w3 : type 5, unresolved at
-- CHECK-NEXT: signal w4 : type 5, unresolved at
-- CHECK-NEXT: signal w5 : type 5, unresolved at
-- CHECK-NEXT: signal w6 : type 5, unresolved at
-- CHECK-NEXT: process in block 0: assignment on a, v at
-- CHECK-NEXT: p1 <= (.0 => a, .1 => v) : type 6
-- CHECK-NEXT: process in block 0: assignment on a, b at
-- CHECK-NEXT: p2 <= (a, (b, a)) : type 6
-- CHECK-NEXT: process in block 0: assignment on a, b at
-- CHECK-NEXT: w1 <= (a, b, a, b) : type 5
-- CHECK-NEXT: process in block 0: assignment on a, b at
-- CHECK-NEXT: w2 <= (3 => a, 2 downto 1 => b, others => '0') : type 5
-- CHECK-NEXT: process in block 0: assignment on a, b at
-- CHECK-NEXT: w3 <= (0 | 1 => a, 2 to 3 => b) : type 5
-- CHECK-NEXT: process in block 0: assignment on a, b at
-- CHECK-NEXT: w4 <= (a, b, others => a) : type 5
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: w5 <= (v, v) : type 5
-- CHECK-NEXT: process in block 0: assignment on nothing at
-- CHECK-NEXT: w6 <= "1111" (3 downto 0)
-- FILE: t.vhd
entity top is
  port (a, b : in bit; v : in bit_vector(1 downto 0); i : in natural range 0 to 3);
end entity;
architecture rtl of top is
  type pair is record
    first  : bit;
    second : bit_vector(1 downto 0);
  end record;
  signal p1, p2 : pair;
  signal w1, w2, w3, w4, w5, w6 : bit_vector(3 downto 0);
begin
  p1 <= (first => a, second => v);
  p2 <= (a, (b, a));
  w1 <= (a, b, a, b);
  w2 <= (3 => a, 2 downto 1 => b, others => '0');
  w3 <= (0 | 1 => a, 2 to 3 => b);
  w4 <= (a, b, others => a);
  w5 <= (v, v);
  w6 <= (others => '1');
end architecture;
