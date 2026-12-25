-- An index value outside the index range of its prefix is an error of the
-- evaluation of the name (LRM 8.4), and bounds of a slice that is not null
-- outside it one of the evaluation of the slice (8.5), so a statement with
-- one is legal and gets a warning, in a target, a value, a condition or an
-- index expression, in a process, a subprogram or a concurrent statement. A
-- slice whose direction is not that of its prefix is an error, null or not,
-- also where the statement is never executed. A bound or index that depends
-- on a generic, a parameter or a signal is not known.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   type work.e(a).byte_array = array (0 to 3)
-- CHECK-NEXT:   constant work.e(a).top = 8
-- CHECK-NEXT:   constant work.e(a).tab = "011" (0 to 2)
-- CHECK-NEXT:   constant work.e(a).process#1.n = 4
-- CHECK-NEXT:   constant work.e(a).process#1.p.last : deferred (subprogram)
-- CHECK-NEXT: t.vhd:636..637: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:686..689: warning[DT0406]: index 8 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:703..704: warning[DT0406]: index 4 is outside the index range 3 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:721..722: warning[DT0406]: index 8 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1021..1025: warning[DT0406]: index 2 is outside the index range 1 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1032..1036: warning[DT0406]: index 2 is outside the index range 1 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1111..1112: warning[DT0406]: index 5 is outside the index range 1 to 4: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1146..1147: warning[DT0406]: index 4 is outside the index range 0 to 3: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1169..1170: warning[DT0406]: index 8 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1188..1189: warning[DT0406]: index 4 is outside the index range 3 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1227..1237: warning[DT0406]: slice 8 downto 5 is outside the index range 7 downto 0: executing this is an error (LRM 8.5)
-- CHECK-NEXT: t.vhd:1271..1272: warning[DT0406]: index 3 is outside the index range 0 to 2: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1293..1322: warning[DT0406]: index 8 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1338..1344: warning[DT0406]: slice 0 to 1 is outside the index range 1 to 4: executing this is an error (LRM 8.5)
-- CHECK-NEXT: t.vhd:1383..1393: error[DT0406]: slice 2 downto 1 is descending, but its prefix has the index range 1 to 4 (LRM 8.5)
-- CHECK-NEXT: t.vhd:1410..1417: error[DT0406]: slice 0 to -1 is ascending, but its prefix has the index range 7 downto 0 (LRM 8.5)
-- CHECK-NEXT: t.vhd:1439..1449: warning[DT0406]: slice 9 downto 8 is outside the index range 7 downto 0: executing this is an error (LRM 8.5)
-- CHECK-NEXT: t.vhd:1561..1571: error[DT0406]: slice 2 downto 1 is descending, but its prefix has the index range 1 to 4 (LRM 8.5)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity e is
  generic (g : natural := 8);
  port (clk : in bit; k : in natural; o : out bit);
end entity;
architecture a of e is
  type byte_array is array (0 to 3) of bit_vector(7 downto 0);
  type rec is record
    f : bit_vector(3 downto 0);
  end record;
  constant top : natural := 8;
  constant tab : bit_vector(0 to 2) := "011";
  signal s, t : bit_vector(7 downto 0);
  signal w : bit_vector(g - 1 downto 0);
  signal m : byte_array;
  signal r : rec;
  signal b : boolean;
  alias low : bit_vector(3 downto 0) is s(3 downto 0);
  alias whole is s;
begin
  s(9) <= '1';
  s(7) <= '1';
  w(9) <= '1';
  o <= s(top);
  b <= low(4) = '1' or whole(8) = '1' or whole(7) = '1';
  process (clk)
    constant n : natural := 4;
    variable v : bit_vector(1 to n);
    procedure p(q : in bit_vector(1 downto 0); signal z : out bit_vector) is
      constant last : natural := q'length;
      variable l : bit_vector(last - 1 downto 0);
    begin
      l(last) := q(last);
      l(1) := q(0);
      z(9) <= '1';
    end procedure;
  begin
    v(5) := '1';
    v(k) := v(n);
    m(4)(0) <= '1';
    m(3)(8) <= '1';
    r.f(4) <= '1';
    r.f(3) <= '1';
    if s(8 downto 5) = "0000" then
      v(1) := tab(3);
    end if;
    t(to_integer(unsigned'("1000"))) <= '1';
    v(0 to 1) := "00";
    v(0 to -1) := "";
    v(2 downto 1) := "00";
    s(0 to -1) <= "";
    p(q => s(9 downto 8), z => t);
    return_early : for i in v'range loop
      v(i) := s(i);
      next;
      v(6) := '1';
      v(2 downto 1) := "00";
    end loop;
  end process;
end architecture;
