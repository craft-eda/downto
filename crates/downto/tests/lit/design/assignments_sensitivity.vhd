-- What resumes the process of an assignment is each longest static prefix it
-- reads, once: the expressions in the target count, those that give times do
-- not, and an assignment that reads no signal is never resumed. In a generate
-- statement each block has its own (DS-8, LRM 8.1, 10.2, 11.6, 11.8).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: std.standard.integer range 0 to 3
-- CHECK-NEXT: type 4: time = std.standard.time physical (fs = 1, ps = 1000, ns = 1000000, us = 1000000000, ms = 1000000000000, sec = 1000000000000000, min = 60000000000000000, hr = 3600000000000000000) range -9223372036854775808 fs to 9223372036854775807 fs
-- CHECK-NEXT: type 5: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 6: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 7: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: port i : in type 3, unresolved at
-- CHECK-NEXT: port j : in type 3, unresolved at
-- CHECK-NEXT: port t : in type 4, unresolved at
-- CHECK-NEXT: signal q : type 2, unresolved at
-- CHECK-NEXT: signal r : type 2, unresolved at
-- CHECK-NEXT: signal w : type 2, unresolved at
-- CHECK-NEXT: signal s : type 1, unresolved at
-- CHECK-NEXT: block 1 g in 0: for generate, k : type 7 = 0 at
-- CHECK-NEXT: block 2 c in 1: alternative 1 at
-- CHECK-NEXT: block 3 g in 0: for generate, k : type 7 = 1 at
-- CHECK-NEXT: block 4 c in 3: alternative 0 at
-- CHECK-NEXT: process in block 0: assignment on i, v, j, v(2) at
-- CHECK-NEXT: r(i) <= ((v(j) and v(2)) and v(2)) : type 5
-- CHECK-NEXT: process in block 0: assignment on nothing at
-- CHECK-NEXT: s <= '1' after t
-- CHECK-NEXT: process in block 0: assignment on v, v(3), q at
-- CHECK-NEXT: if ((v(3) = '1') and v'event) : type 6
-- CHECK-NEXT: w <= v
-- CHECK-NEXT: else
-- CHECK-NEXT: w <= q
-- CHECK-NEXT: process in block 1: assignment on v(1), v(3) at
-- CHECK-NEXT: q(0) <= (v(1) xor v(3)) : type 5
-- CHECK-NEXT: process in block 2: assignment on v(0) at
-- CHECK-NEXT: q(2) <= v(0)
-- CHECK-NEXT: process in block 3: assignment on v(2) at
-- CHECK-NEXT: q(1) <= (v(2) xor v(2)) : type 5
-- CHECK-NEXT: process in block 4: assignment on v(1) at
-- CHECK-NEXT: q(3) <= v(1)
-- FILE: t.vhd
entity top is
  port (v : in bit_vector(3 downto 0); i, j : in natural range 0 to 3; t : in time);
end entity;
architecture rtl of top is
  signal q, r, w : bit_vector(3 downto 0);
  signal s : bit;
begin
  r(i) <= v(j) and v(2) and v(1 + 1);
  s <= '1' after t;
  w <= v when v(3) = '1' and v'event else q;
  g : for k in 0 to 1 generate
    q(k) <= v(k + 1) xor v(3 - k);
    c : if k = 1 generate
      q(3) <= v(k);
    else generate
      q(2) <= v(k);
    end generate;
  end generate;
end architecture;
