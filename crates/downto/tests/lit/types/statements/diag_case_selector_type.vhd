-- A case expression is of a discrete type or a one-dimensional character
-- array type, and a matching case expression of BIT, STD_ULOGIC or a
-- one-dimensional array of either (LRM 10.9), also in a selected
-- assignment (LRM 10.6.4). GHDL 6.1.0 accepts the two matching cases on
-- INTEGER.
-- RUN: not downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:230..231: error[DT0343]: the expression of a case is of type time: it must be discrete, or a one-dimensional array whose element type is a character type (LRM 10.9)
-- CHECK-NEXT: t.vhd:285..286: error[DT0343]: the expression of a case is of type real: it must be discrete, or a one-dimensional array whose element type is a character type (LRM 10.9)
-- CHECK-NEXT: t.vhd:340..342: error[DT0343]: the expression of a case is of type integer_vector: it must be discrete, or a one-dimensional array whose element type is a character type (LRM 10.9)
-- CHECK-NEXT: t.vhd:397..398: error[DT0343]: the expression of a matching case is of type integer: it must be BIT, STD_ULOGIC or a one-dimensional array of either (LRM 10.9)
-- CHECK-NEXT: t.vhd:454..456: error[DT0343]: the expression of a matching case is of type integer_vector: it must be BIT, STD_ULOGIC or a one-dimensional array of either (LRM 10.9)
-- CHECK-NEXT: t.vhd:511..512: error[DT0343]: the expression of a matching case is of type integer: it must be BIT, STD_ULOGIC or a one-dimensional array of either (LRM 10.9)
-- CHECK-NOT: error
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
end;
architecture a of e is
begin
  process
    variable t : time;
    variable r : real;
    variable n : integer;
    variable iv : integer_vector(0 to 1);
  begin
    case t is
      when others => null;
    end case;
    case r is
      when others => null;
    end case;
    case iv is
      when others => null;
    end case;
    case? n is
      when others => null;
    end case?;
    case? iv is
      when others => null;
    end case?;
    with n select? r := 1.0 when others;
    wait;
  end process;
end;
