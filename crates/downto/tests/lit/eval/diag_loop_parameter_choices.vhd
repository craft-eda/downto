-- Where the choices for the parameter of a loop are not those of its
-- locally static discrete range alone, LRM 10.9 and 10.10 apply: a value of
-- the range that no choice gives is reported, and a choice beyond the range
-- leaves the other values of the type to give. A range that is not locally
-- static, and an expression that is more than the parameter, stand for the
-- type.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   constant work.e(a).process#1.last = 3
-- CHECK-NEXT: t.vhd:342..343: error[DT0438]: values -2147483648 to -1 of the type integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:444..445: error[DT0438]: value 3 of the discrete range 0 to 3 of this expression is given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:507..508: error[DT0438]: values -2147483648 to -1 of the type integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:714..715: error[DT0439]: value 2 is given by more than one choice of this case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:754..759: error[DT0438]: values -2147483648 to -1 of the type integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:860..861: error[DT0438]: values -2147483648 to -1 of the type integer of this expression are given by no choice (LRM 10.9)
-- CHECK-NEXT: t.vhd:984..985: error[DT0438]: some values of this expression are given by no choice of this matching case statement, without others (LRM 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
  generic (n : natural := 3);
end entity;
architecture a of e is
begin
  process
    function same(i : natural) return natural is
    begin
      return i;
    end function;
    constant last : natural := same(3);
    variable v : natural;
  begin
    for k in 0 to last loop
      case k is
        when 0 to 3 => v := 1;
      end case;
    end loop;
    for k in 0 to 3 loop
      case k is
        when 0 to 2 => v := 1;
      end case;
      case k is
        when 0 to 4 => v := 1;
      end case;
      case k is
        when 0 to 4 => v := 1;
        when others => v := 2;
      end case;
      case k is
        when integer => v := 1;
        when 2 => v := 1;
      end case;
      case k + 0 is
        when 0 to 3 => v := 1;
      end case;
    end loop;
    for k in 0 to n loop
      case k is
        when 0 to 3 => v := 1;
      end case;
    end loop;
    for k in std_ulogic range '0' to '1' loop
      case? k is
        when '0' => v := 1;
      end case?;
    end loop;
    wait;
  end process;
end architecture;
