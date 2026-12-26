-- Without a context an aggregate has the direction of a range among its
-- choices whose value is an array, else that of the index subtype. One null
-- choice is its range. The elements of an aggregate take their index range
-- from its context (DS-9, LRM 9.3.3.3).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 1 range 1 downto 0) of type 0
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 0 to 3) of type 0
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 3 downto 0) of type 0
-- CHECK-NEXT: type 5: work.top(rtl).rows array (type 1 range 0 to 1) of type 4
-- CHECK-NEXT: type 6: std.standard.bit_vector array (type 1 range 1 to 0) of type 0
-- CHECK-NEXT: type 7: std.standard.bit_vector array (type 1 range 5 downto 6) of type 0
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port b : in type 0, unresolved at
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: signal p : type 3, unresolved at
-- CHECK-NEXT: signal q : type 3, unresolved at
-- CHECK-NEXT: signal r : type 5, unresolved at
-- CHECK-NEXT: signal none : type 6, unresolved at
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: p <= type 4'((3 downto 2 => v, 1 downto 0 => v)) as type 3
-- CHECK-NEXT: process in block 0: assignment on a, b at
-- CHECK-NEXT: q <= type 3'((3 downto 2 => a, 1 downto 0 => b)) : type 3
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: none <= type 7'((5 downto 6 => a)) as type 6
-- CHECK-NEXT: process in block 0: assignment on a, b at
-- CHECK-NEXT: r <= ((others => a), (0 => a, others => b)) : type 5
-- FILE: t.vhd
entity top is
  port (a, b : in bit; v : in bit_vector(1 downto 0));
end entity;
architecture rtl of top is
  type rows is array (natural range <>) of bit_vector;
  signal p, q : bit_vector(0 to 3);
  signal r : rows(0 to 1)(3 downto 0);
  signal none : bit_vector(1 to 0);
begin
  p <= bit_vector'(3 downto 2 => v, 1 downto 0 => v);
  q <= bit_vector'(3 downto 2 => a, 1 downto 0 => b);
  none <= bit_vector'(5 downto 6 => a);
  r <= ((others => a), (0 => a, others => b));
end architecture;
