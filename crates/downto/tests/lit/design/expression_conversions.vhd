-- A type conversion, a qualified expression, the attributes of a signal and
-- the functions of a scalar type. A conversion to an unconstrained array type
-- keeps the index range of its operand, and the array assigned is converted to
-- the subtype of the target (DS-9, DS-11, LRM 9.3.5, 9.3.6, 16.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 1: std_ulogic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 2: ieee.std_logic_1164.std_ulogic_vector array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 3: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 5: bit_vector = std.standard.bit_vector array (type 0 range unknown 0) of type 3
-- CHECK-NEXT: type 6: state = work.top(rtl).state enumeration (idle, run, stop) range idle to stop
-- CHECK-NEXT: type 7: ieee.numeric_std.unresolved_unsigned array (type 0 range 0 to 3) of type 1
-- CHECK-NEXT: type 8: real = std.standard.real range -1.7976931348623157e308 to 1.7976931348623157e308
-- CHECK-NEXT: type 9: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 10: ieee.numeric_std.unresolved_unsigned array (type 0 range 3 downto 0) of type 1
-- CHECK-NEXT: type 11: std.standard.real range -1.7976931348623157e308 to 1.7976931348623157e308
-- CHECK-NEXT: type 12: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 13: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 14: std.standard.time physical (fs = 1, ps = 1000, ns = 1000000, us = 1000000000, ms = 1000000000000, sec = 1000000000000000, min = 60000000000000000, hr = 3600000000000000000) range -9223372036854775808 fs to 9223372036854775807 fs
-- CHECK-NEXT: type 15: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 16: work.top(rtl).state enumeration (idle, run, stop) range idle to stop
-- CHECK-NEXT: unknown 0: an index range of port open_v: unconstrained, DT0600 at t.vhd:{{[0-9.]+}}: an index range of port open_v is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the value assigned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value assigned is not evaluated (unsupported) (in work.top(rtl))
-- CHECK-NEXT: port v : in type 2, unresolved at
-- CHECK-NEXT: port clk : in type 3, unresolved at
-- CHECK-NEXT: port n : in type 4, unresolved at
-- CHECK-NEXT: port open_v : in type 5, unresolved at
-- CHECK-NEXT: signal s : type 6, unresolved at
-- CHECK-NEXT: signal s1 : type 6, unresolved at
-- CHECK-NEXT: signal s2 : type 6, unresolved at
-- CHECK-NEXT: signal u : type 7, unresolved at
-- CHECK-NEXT: signal r : type 8, unresolved at
-- CHECK-NEXT: signal m1 : type 4, unresolved at
-- CHECK-NEXT: signal m2 : type 4, unresolved at
-- CHECK-NEXT: signal m3 : type 4, unresolved at
-- CHECK-NEXT: signal m4 : type 4, unresolved at
-- CHECK-NEXT: signal t : type 9, unresolved at
-- CHECK-NEXT: signal d : type 3, unresolved at
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: u <= v as type 10 as type 7
-- CHECK-NEXT: process in block 0: assignment on n at
-- CHECK-NEXT: r <= (n as type 8 + 0.5) : type 11
-- CHECK-NEXT: process in block 0: assignment on n at
-- CHECK-NEXT: m1 <= type 0'(n) : type 0
-- CHECK-NEXT: process in block 0: assignment on clk at
-- CHECK-NEXT: t <= (clk'event and (clk'last_value = '0')) : type 12
-- CHECK-NEXT: process in block 0: assignment on clk'delayed(1000000 fs) at
-- CHECK-NEXT: d <= clk'delayed(1000000 fs) : type 13
-- CHECK-NEXT: process in block 0: assignment on s at
-- CHECK-NEXT: m2 <= (type 6'pos(s) + 1) : type 15
-- CHECK-NEXT: process in block 0: assignment on n at
-- CHECK-NEXT: s1 <= type 6'val(n) : type 16
-- CHECK-NEXT: process in block 0: assignment on s at
-- CHECK-NEXT: s2 <= type 6'rightof(s) : type 16
-- CHECK-NEXT: process in block 0: assignment on open_v at
-- CHECK-NEXT: m3 <= unknown 1
-- CHECK-NEXT: process in block 0: assignment on v at
-- CHECK-NEXT: m4 <= 4
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: an index range of port open_v is open, and no actual gives it (LRM 5.3.2.2, 14.2) (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value assigned is not evaluated (unsupported) (in work.top(rtl))
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity top is
  port (v : in std_ulogic_vector(3 downto 0); clk : in bit; n : in integer; open_v : in bit_vector);
end entity;
architecture rtl of top is
  type state is (idle, run, stop);
  signal s, s1, s2 : state;
  signal u : u_unsigned(0 to 3);
  signal r : real;
  signal m1, m2, m3, m4 : integer;
  signal t : boolean;
  signal d : bit;
begin
  u <= unsigned(v);
  r <= real(n) + 0.5;
  m1 <= natural'(n);
  t <= clk'event and clk'last_value = '0';
  d <= clk'delayed(1 ns);
  m2 <= state'pos(s) + 1;
  s1 <= state'val(n);
  s2 <= state'rightof(s);
  m3 <= open_v'length;
  m4 <= v'length;
end architecture;
