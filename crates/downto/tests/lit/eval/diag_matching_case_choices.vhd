-- The choices of a matching case statement (LRM 10.9). Over BIT and arrays
-- of it they are those of an ordinary one. Over STD_ULOGIC and arrays of it
-- a choice stands for the values it matches by `?=`: one that matches no
-- value without '-' is DT0440, one that matches another choice DT0439, and
-- each value without '-' is given by a choice, others or a choice of '-'
-- alone for those with metalogical elements (DT0438). A subtype whose
-- elements are '0' and '1' alone needs no others.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   subtype work.e(a).binary = range '0' to '1'
-- CHECK-NEXT:   type work.e(a).bits = array (<>)
-- CHECK-NEXT: t.vhd:531..532: error[DT0438]: the values other than '0', '1', 'L' and 'H' of this expression are given by no choice of this matching case statement, without others (LRM 10.9)
-- CHECK-NEXT: t.vhd:635..638: error[DT0439]: this choice matches an earlier choice of this matching case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:661..664: error[DT0440]: this choice matches no value of the expression of this matching case statement without '-' (LRM 10.9)
-- CHECK-NEXT: t.vhd:849..850: error[DT0438]: some values of this expression are given by no choice of this matching case statement, without others (LRM 10.9)
-- CHECK-NEXT: t.vhd:1092..1097: error[DT0439]: this choice matches an earlier choice of this matching case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:1120..1125: error[DT0440]: this choice matches no value of the expression of this matching case statement without '-' (LRM 10.9)
-- CHECK-NEXT: t.vhd:1148..1152: error[DT0440]: this choice has 2 elements, so it is no value of the subtype of the expression, which has 3 (LRM 10.9)
-- CHECK-NEXT: t.vhd:1218..1219: error[DT0438]: values with elements other than '0', '1', 'L' and 'H' of this expression are given by no choice of this matching case statement, without others (LRM 10.9)
-- CHECK-NEXT: t.vhd:1432..1433: error[DT0438]: some values of this expression are given by no choice of this matching case statement, without others (LRM 10.9)
-- CHECK-NEXT: t.vhd:1614..1618: error[DT0439]: this value is given by more than one choice of this case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:1684..1685: error[DT0438]: value '1' of the subtype bit of this expression is given by no choice (LRM 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
  port (s : in std_ulogic; v : in std_logic_vector(2 downto 0);
        b : in bit_vector(1 downto 0); t : in bit);
end entity;
architecture a of e is
  subtype binary is std_ulogic range '0' to '1';
  type bits is array (natural range <>) of binary;
  signal z : binary;
  signal m : bits(1 to 3);
begin
  process (all)
    variable n : natural;
  begin
    case? s is
      when '0' => n := 1;
      when 'H' => n := 2;
      when others => n := 3;
    end case?;
    case? s is
      when '0' | '1' => n := 1;
    end case?;
    case? s is
      when '0' => n := 1;
      when 'L' => n := 2;
      when 'X' => n := 3;
      when others => n := 4;
    end case?;
    case? s is
      when '-' => n := 1;
    end case?;
    case? z is
      when '0' to '1' => n := 1;
    end case?;
    case? z is
      when 'L' => n := 1;
    end case?;
    case? v is
      when "1--" => n := 1;
      when "01-" => n := 2;
      when "00-" => n := 3;
      when others => n := 4;
    end case?;
    case? v is
      when "1--" => n := 1;
      when "-1-" => n := 2;
      when "00Z" => n := 3;
      when "0-" => n := 4;
      when others => n := 5;
    end case?;
    case? v is
      when "1--" | "01-" | "00-" => n := 1;
    end case?;
    case? v is
      when "---" => n := 1;
    end case?;
    case? m is
      when "1--" | "01-" | "00L" | "00H" => n := 1;
    end case?;
    case? m is
      when "1--" | "01-" | "001" => n := 1;
    end case?;
    case? b is
      when "00" | "01" | "10" | "11" => n := 1;
    end case?;
    case? b is
      when "00" | "01" | "00" => n := 1;
      when others => n := 2;
    end case?;
    case? t is
      when '0' => n := 1;
    end case?;
  end process;
end architecture;
