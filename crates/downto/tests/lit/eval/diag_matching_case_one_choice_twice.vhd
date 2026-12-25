-- Values of one choice of a matching case statement that match the same
-- values are one choice, not two: a range that holds '0' and 'L' gives '0'
-- once (LRM 10.9). A choice that represents no value is an error, and a null
-- range is one, though it may stand in an ordinary case statement. A
-- subtype of one value, and one of metalogical values, need the choices for
-- their own values only.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   subtype work.e(a).binary = range '0' to '1'
-- CHECK-NEXT:   subtype work.e(a).zero = range '0' to '0'
-- CHECK-NEXT:   type work.e(a).zeros = array (<>)
-- CHECK-NEXT: t.vhd:635..636: error[DT0438]: some values of this expression are given by no choice of this matching case statement, without others (LRM 10.9)
-- CHECK-NEXT: t.vhd:747..750: error[DT0439]: this choice matches an earlier choice of this matching case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:835..845: error[DT0440]: this choice matches no value of the expression of this matching case statement without '-' (LRM 10.9)
-- CHECK-NEXT: t.vhd:961..971: error[DT0440]: this choice matches no value of the expression of this matching case statement without '-' (LRM 10.9)
-- CHECK-NEXT: t.vhd:1135..1138: error[DT0440]: this choice matches no value of the expression of this matching case statement without '-' (LRM 10.9)
-- CHECK-NEXT: t.vhd:1275..1279: error[DT0440]: this choice matches no value of the expression of this matching case statement without '-' (LRM 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
end entity;
architecture a of e is
  subtype binary is std_ulogic range '0' to '1';
  subtype zero is std_ulogic range '0' to '0';
  type zeros is array (natural range <>) of zero;
  signal z : binary;
  signal o : zero;
  signal w : zeros(1 to 2);
  signal s : std_ulogic;
  signal b : bit;
begin
  process (all)
    variable v : natural;
  begin
    case? z is
      when '0' to 'L' => v := 1;
    end case?;
    case? z is
      when '0' to 'H' => v := 1;
    end case?;
    case? z is
      when '0' to '0' => v := 1;
      when '1' to 'W' => v := 2;
    end case?;
    case? z is
      when '1' to 'W' => v := 1;
    end case?;
    case? z is
      when '0' to 'L' => v := 1;
      when 'H' => v := 2;
    end case?;
    case? z is
      when '0' | '1' => v := 1;
      when '1' to '0' => v := 2;
    end case?;
    case? s is
      when 'U' to '-' => v := 1;
    end case?;
    case? s is
      when 'U' to 'X' => v := 1;
      when others => v := 2;
    end case?;
    case? o is
      when '0' => v := 1;
    end case?;
    case? o is
      when '0' => v := 1;
      when '1' => v := 2;
    end case?;
    case? w is
      when "0L" => v := 1;
    end case?;
    case? w is
      when "0L" => v := 1;
      when "-1" => v := 2;
    end case?;
    case? b is
      when '0' | '1' => v := 1;
      when '1' to '0' => v := 2;
    end case?;
  end process;
end architecture;
