-- An attribute with the value of a composite signal has its subtype (DS-9,
-- LRM 16.2.4).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 0 range 0 to 3) of type 1
-- CHECK-NEXT: type 4: std.standard.time physical (fs = 1, ps = 1000, ns = 1000000, us = 1000000000, ms = 1000000000000, sec = 1000000000000000, min = 60000000000000000, hr = 3600000000000000000) range -9223372036854775808 fs to 9223372036854775807 fs
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: signal w : type 3, unresolved at
-- CHECK-NEXT: signal x : type 3, unresolved at
-- CHECK-NEXT: signal q : type 1, unresolved at
-- CHECK-NEXT: process in block 0: assignment on v'delayed(1000000 fs) at
-- CHECK-NEXT: w <= v'delayed(1000000 fs) as type 3
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: x <= v'last_value as type 3
-- CHECK-NEXT: process in block 0: assignment on v'delayed(1000000 fs)(2) at
-- CHECK-NEXT: q <= v'delayed(1000000 fs)(2)
-- FILE: t.vhd
entity top is
  port (v : in bit_vector(3 downto 0));
end entity;
architecture rtl of top is
  signal w, x : bit_vector(0 to 3);
  signal q : bit;
begin
  w <= v'delayed(1 ns);
  x <= v'last_value;
  q <= v'delayed(1 ns)(2);
end architecture;
