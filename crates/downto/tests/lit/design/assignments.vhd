-- A concurrent signal assignment is its equivalent process: the label,
-- `postponed`, the signals that resume it and one assignment with its delay
-- mechanism and waveform. An array is converted to the index range of the
-- target. A target can be an aggregate (DS-8, DS-9, LRM 10.5.2, 11.6).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: std.standard.bit_vector array (type 1 range 3 downto 0) of type 0
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 0 to 5) of type 0
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 1 range 0 to 3) of type 0
-- CHECK-NEXT: type 5: std.standard.bit_vector array (type 1 range 2 downto 0) of type 0
-- CHECK-NEXT: type 6: std.standard.time physical (fs = 1, ps = 1000, ns = 1000000, us = 1000000000, ms = 1000000000000, sec = 1000000000000000, min = 60000000000000000, hr = 3600000000000000000) range -9223372036854775808 fs to 9223372036854775807 fs
-- CHECK-NEXT: type 7: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 8: std.standard.bit_vector array (type 1 range 0 to 0) of type 0
-- CHECK-NEXT: port a : in type 0, unresolved at
-- CHECK-NEXT: port b : in type 0, unresolved at
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: signal q : type 3, unresolved at
-- CHECK-NEXT: signal c : type 0, unresolved at
-- CHECK-NEXT: signal d : type 0, unresolved at
-- CHECK-NEXT: signal w : type 4, unresolved at
-- CHECK-NEXT: signal s : type 5, unresolved at
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: q(0) <= a
-- CHECK-NEXT: process named in block 0: postponed assignment on a, b at
-- CHECK-NEXT: q(1) <= a after 1000000 fs, b after 2000000 fs
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: q(2) <= transport a after 5000000 fs
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: q(3) <= reject 2000000 fs inertial a after 5000000 fs
-- CHECK-NEXT: process in block 0: assignment on nothing at
-- CHECK-NEXT: q(4) <= unaffected
-- CHECK-NEXT: process in block 0: assignment on nothing at
-- CHECK-NEXT: q(5) <= '1'
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: w <= v as type 4
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: (c, s) <= v as type 4
-- CHECK-NEXT: process in block 0: assignment on a at
-- CHECK-NEXT: (0 => d) <= type 8'((0 => a)) : type 8
-- FILE: t.vhd
entity top is
  port (a, b : in bit; v : in bit_vector(3 downto 0));
end entity;
architecture rtl of top is
  signal q : bit_vector(0 to 5);
  signal c, d : bit;
  signal w : bit_vector(0 to 3);
  signal s : bit_vector(2 downto 0);
begin
  q(0) <= a;
  named : postponed q(1) <= a after 1 ns, b after 2 ns;
  q(2) <= transport a after 5 ns;
  q(3) <= reject 2 ns inertial a after 5 ns;
  q(4) <= unaffected;
  q(5) <= '1';
  w <= v;
  (c, s) <= v;
  (0 => d) <= bit_vector'(0 => a);
end architecture;
