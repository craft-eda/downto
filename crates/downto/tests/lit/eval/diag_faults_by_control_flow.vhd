-- Faults of choices and of slice directions are errors also in a statement
-- that is never executed (LRM 8.5, 10.9), the length of an expression is
-- not (10.9). Never executed are what follows an if statement each way of
-- which leaves, the message of an assertion that holds, what follows an
-- exit or next statement with a condition that is TRUE, the later values of
-- a conditional assignment, the alternatives, also of a matching
-- statement, that a known expression does not choose, and a process at any
-- depth of a generate statement that represents no block. The statements at
-- index 9 may be executed. Each fault is reported once.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).yes = true
-- CHECK-NEXT:   constant work.e(a).size = 8
-- CHECK-NEXT:   constant work.e(a).level = 'H'
-- CHECK-NEXT:   constant work.e(a).pair = "L1" (1 downto 0)
-- CHECK-NEXT:   constant work.e(a).text = "abc" (1 to 3)
-- CHECK-NEXT:   constant work.e(a).tab = "011" (0 to 2)
-- CHECK-NEXT:   constant work.e(a).numbers = (4, 5) (0 to 1)
-- CHECK-NEXT:   type work.e(a).words = array (<>)
-- CHECK-NEXT:   subtype work.e(a).binary = range '0' to '1'
-- CHECK-NEXT:   type work.e(a).flags = array (0 to 1)
-- CHECK-NEXT: t.vhd:1175..1181: warning[DT0401]: value of length 2 does not match the length 4 of the target: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:1190..1193: warning[DT0400]: value 'X' is outside the range '0' to '1' of binary: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:1217..1220: warning[DT0400]: value 'X' is outside the range '0' to '1' of binary: executing this is an error (LRM 10.5.2.2)
-- CHECK-NEXT: t.vhd:1236..1237: warning[DT0406]: index 3 is outside the index range 0 to 2: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1255..1256: warning[DT0406]: index 2 is outside the index range 0 to 1: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1271..1272: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1448..1452: error[DT0438]: values 0 to 7 of the subtype natural of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:1610..1616: error[DT0406]: slice 0 to 1 is ascending, but its prefix has the index range 7 downto 0 (LRM 8.5)
-- CHECK-NEXT: t.vhd:1739..1740: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:1761..1780: warning[DT0441]: the value of this expression has 3 elements and the choices 2: executing this case statement is an error (LRM 10.9)
-- CHECK-NEXT: t.vhd:1956..1957: warning[DT0406]: index 9 is outside the index range 1 to 3: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:2135..2136: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:2230..2231: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:2326..2327: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:2433..2434: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NEXT: t.vhd:2566..2567: warning[DT0406]: index 9 is outside the index range 7 downto 0: executing this is an error (LRM 8.4)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
end entity;
architecture a of e is
  constant yes : boolean := true;
  constant size : natural := 8;
  constant level : std_ulogic := 'H';
  constant pair : std_logic_vector(1 downto 0) := "L1";
  constant text : string(1 to 3) := "abc";
  constant tab : bit_vector(0 to 2) := "011";
  constant numbers : integer_vector(0 to 1) := (4, 5);
  type words is array (natural range <>) of bit_vector;
  subtype binary is std_ulogic range '0' to '1';
  type flags is array (0 to 1) of binary;
  signal s : bit_vector(7 downto 0);
  signal none_a : words(1 to 0)(0 to 3);
  signal none_b : words(1 to 0)(0 to 1);
  signal some_a : words(1 to 1)(0 to 3);
  signal some_b : words(1 to 1)(0 to 1);
  signal n : natural;
  signal z : binary;
  signal f : flags;
begin
  dead : if not yes generate
    deeper : for i in 0 to 1 generate
      b : block is
      begin
        process
          procedure q is
          begin
            s(10) <= '1';
          end procedure;
        begin
          s(10) <= '1';
          wait;
        end process;
      end block;
    end generate;
  end generate;
  none_a <= none_b;
  some_a <= some_b;
  z <= 'X';
  z <= '1';
  f(1) <= 'X';
  s(0) <= tab(3);
  n <= numbers(2);
  s(1) <= s(9) when size = 8 else s(10);
  process
    procedure leaves is
    begin
      if yes then
        return;
      else
        null;
      end if;
      s(10) <= '1';
      case size is
        when 8 => null;
      end case;
      case s(1 downto 0) & '0' is
        when "00" => null;
        when others => null;
      end case;
      s(0 to 1) <= "00";
    end procedure;
    procedure stays is
    begin
      if not yes then
        return;
      end if;
      s(9) <= '1';
      case s(1 downto 0) & '0' is
        when "00" => null;
        when others => null;
      end case;
    end procedure;
  begin
    assert yes report "" & text(10);
    assert not yes report "" & text(9);
    loop
      exit when yes;
      s(10) <= '1';
    end loop;
    loop
      next when size = 8;
      s(10) <= '1';
    end loop;
    loop
      exit when not yes;
      s(9) <= '1';
    end loop;
    case size is
      when 3 => s(10) <= '1';
      when others => s(9) <= '1';
    end case;
    case? level is
      when '0' => s(10) <= '1';
      when '1' => s(9) <= '1';
      when others => s(10) <= '1';
    end case?;
    case? level is
      when '0' to 'Z' => s(9) <= '1';
      when others => s(10) <= '1';
    end case?;
    case? pair is
      when "1-" => s(10) <= '1';
      when "0-" => s(9) <= '1';
      when others => s(10) <= '1';
    end case?;
    wait;
  end process;
end architecture;
