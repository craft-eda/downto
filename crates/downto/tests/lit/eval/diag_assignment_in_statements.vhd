-- A value assigned to a scalar target belongs to its subtype, and one
-- assigned to an array has an element for each element of the target:
-- anything else is an error of the execution of the assignment (LRM
-- 10.5.2.2, 10.6.2), a warning here, for signals and variables in every
-- form of assignment. What is known of a value is its own value where it
-- is static, or else the length its operands give it. Aggregates are not
-- compared.
-- RUN: downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   subtype work.e(a).small = range 0 to 7
-- CHECK-NEXT:   constant work.e(a).big = 9
-- CHECK-NEXT: t.vhd:573..574: warning[DT0400]: value 8 is outside the range 0 to 7 of small: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:586..588: warning[DT0400]: value -1 is outside the range 0 to 7 of small: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:622..633: warning[DT0401]: value of length 9 does not match the length 8 of the target: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:656..691: warning[DT0401]: value of length 4 does not match the length 8 of the target: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:744..750: warning[DT0401]: value of length 12 does not match the length 8 of std_ulogic_vector: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:799..802: warning[DT0400]: value 9 is outside the range 0 to 7 of small: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:813..818: warning[DT0401]: value of length 4 does not match the length 2 of the target: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:827..832: warning[DT0400]: value -1000000 fs is outside the range 0 fs to 9223372036854775807 fs of delay_length: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:867..880: warning[DT0401]: value of length 5 does not match the length 4 of the target: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:929..930: warning[DT0401]: value of length 8 does not match the length 4 of the target: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:1128..1133: warning[DT0401]: value of length 3 does not match the length 2 of bit_vector: executing this is an error (LRM 10.6.2)
-- CHECK-NEXT: t.vhd:1157..1159: warning[DT0400]: value -1 is outside the range 0 to 2147483647 of natural: executing this is an error (LRM 10.6.2)
-- CHECK-NEXT: t.vhd:1214..1221: warning[DT0400]: value 8 is outside the range 0 to 7 of small: executing this is an error (LRM 10.6.2)
-- CHECK-NEXT: t.vhd:1268..1286: warning[DT0401]: value of length 3 does not match the length 4 of the target: executing this is an error (LRM 10.6.2)
-- CHECK-NEXT: t.vhd:1315..1322: warning[DT0401]: value of length 8 does not match the length 4 of the target: executing this is an error (LRM 10.6.2)
-- CHECK-NEXT: t.vhd:1351..1358: warning[DT0401]: value of length 8 does not match the length 4 of the target: executing this is an error (LRM 10.6.2)
-- CHECK-NEXT: t.vhd:1383..1385: warning[DT0400]: value 12 is outside the range 0 to 7 of small: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:1410..1412: warning[DT0400]: value 12 is outside the range 0 to 7 of small: executing this is an error (LRM 10.6.2)
-- CHECK-NEXT: t.vhd:1451..1453: warning[DT0400]: value 88 is outside the range 0 to 7 of small: executing this is an error (LRM 10.6.2)
-- CHECK-NEXT: t.vhd:1479..1485: warning[DT0401]: value of length 4 does not match the length 8 of bit_vector: executing this is an error (LRM 10.5.2.2)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity e is
  generic (g : natural := 8);
  port (c : in boolean; sel : in bit; o : out std_logic_vector(7 downto 0));
end entity;
architecture a of e is
  subtype small is integer range 0 to 7;
  type rec is record
    f : small;
    v : bit_vector(1 downto 0);
  end record;
  constant big : integer := 9;
  signal n, i : small;
  signal r : rec;
  signal s : bit_vector(7 downto 0);
  signal h : bit_vector(3 downto 0);
  signal w : bit_vector(g - 1 downto 0);
  signal d : delay_length;
begin
  n <= 8;
  i <= 7, -1 after 1 ns;
  s <= h & h;
  s <= h & '0' & h;
  w <= h & h;
  o <= std_logic_vector(to_unsigned(1, 4));
  o <= std_logic_vector(to_unsigned(1, 8));
  o <= x"1FF";
  o <= x"FF";
  o <= (others => '0');
  r.f <= big;
  r.v <= not h;
  d <= -1 ns;
  h <= s(3 downto 0) when c else s(4 downto 0);
  with sel select h <= s(3 downto 0) when '0', s when '1';
  process
    variable v : small := 0;
    variable x : bit_vector(1 to 4);
    procedure clear(y : out bit_vector(0 to 1)) is
      variable natural_only : natural;
    begin
      y := "000";
      natural_only := -1;
      y := "00";
    end procedure;
  begin
    v := big - 1;
    v := big - 2;
    v := v + 100;
    x := bit_vector'("111");
    x := h and h;
    x := s and s;
    x := h sll 1;
    x := s ror 1;
    n <= 7 when c else 12;
    v := 7 when c else 12;
    with sel select v := 1 when '0', 88 when '1';
    s <= force "0101";
    wait;
  end process;
end architecture;
