-- The choices of a case statement over a one-dimensional array of
-- characters (LRM 10.9). For the name of an object of a locally static
-- subtype each has the length of the subtype (DT0440); for any other
-- expression all have one length (DT0441), which is that of the value, so
-- that executing the statement for a value of another known length is an
-- error, a warning here. Each value of the length is given once and only
-- once (DT0439, DT0438), whatever the number of values. A statement whose
-- only choice is others takes a value of any length.
-- RUN: not downto eval t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: work.p package t.vhd
-- CHECK-NEXT:   subtype work.p.pair = array (1 downto 0)
-- CHECK-NEXT:   subtype work.p.binary = range '0' to '1'
-- CHECK-NEXT:   type work.p.digits = array (<>)
-- CHECK-NEXT: t.vhd:806..810: error[DT0439]: this value is given by more than one choice of this case statement (LRM 10.9)
-- CHECK-NEXT: t.vhd:833..836: error[DT0440]: this choice has 1 elements, so it is no value of the subtype of the expression, which has 2 (LRM 10.9)
-- CHECK-NEXT: t.vhd:871..872: error[DT0438]: the choices give 3 of the 4 values of length 2 of this expression, without others (LRM 10.9)
-- CHECK-NEXT: t.vhd:1069..1073: error[DT0441]: this choice has 2 elements and the first choice 3; the choices of a case statement have one length (LRM 10.9)
-- CHECK-NEXT: t.vhd:1197..1198: error[DT0438]: the choices give 1 of the 2 values of length 1 of this expression, without others (LRM 10.9)
-- CHECK-NEXT: t.vhd:1342..1349: warning[DT0441]: the value of this expression has 3 elements and the choices 2: executing this case statement is an error (LRM 10.9)
-- CHECK-NEXT: t.vhd:1646..1651: error[DT0440]: this choice has 3 elements, so it is no value of the subtype of the expression, which has 2 (LRM 10.9)
-- CHECK-NEXT: t.vhd:1792..1796: error[DT0440]: this choice has 2 elements, so it is no value of the subtype of the expression, which has 1 (LRM 10.9)
-- CHECK-NEXT: t.vhd:1860..1861: error[DT0438]: the choices give 4 of the 81 values of length 2 of this expression, without others (LRM 10.9)
-- CHECK-NEXT: t.vhd:2012..2013: error[DT0438]: the choices give 1 of the 2**200 values of length 200 of this expression, without others (LRM 10.9)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package p is
  subtype pair is bit_vector(1 downto 0);
  subtype binary is character range '0' to '1';
  type digits is array (natural range <>) of binary;
  function code_of(n : natural) return pair;
end package;
use work.p.all;
library ieee;
use ieee.std_logic_1164.all;
entity e is
  generic (g : natural := 2);
  port (b : in pair; w : in bit_vector(g - 1 downto 0); u : in bit_vector;
        q : in std_ulogic_vector(0 to 1); d : in digits(0 to 1);
        x : in bit_vector(199 downto 0));
end entity;
architecture a of e is
begin
  process (all)
    variable v : natural;
  begin
    case b is
      when "00" | "01" => v := 1;
      when B"10" => v := 2;
      when ('1', '1') => v := 3;
    end case;
    case b is
      when "00" => v := 1;
      when "00" => v := 2;
      when "1" => v := 3;
    end case;
    case b is
      when "00" | "01" | "10" => v := 1;
    end case;
    case w is
      when "000" => v := 1;
      when others => v := 2;
    end case;
    case w is
      when "000" => v := 1;
      when "00" => v := 2;
      when others => v := 3;
    end case;
    case u is
      when "0" | "1" => v := 1;
    end case;
    case u is
      when "0" => v := 1;
    end case;
    case b & '1' is
      when "001" => v := 1;
      when others => v := 2;
    end case;
    case b & '1' is
      when "01" => v := 1;
      when others => v := 2;
    end case;
    case b & '1' is
      when others => v := 1;
    end case;
    case code_of(3) is
      when "00" | "01" | "10" | "11" => v := 1;
    end case;
    case code_of(3) is
      when "00" | "01" | "11" => v := 1;
      when "111" => v := 2;
    end case;
    case b(0 downto 0) is
      when "0" | "1" => v := 1;
    end case;
    case b(0 downto 0) is
      when "0" | "10" => v := 1;
      when others => v := 2;
    end case;
    case q is
      when "00" | "01" | "10" | "11" => v := 1;
    end case;
    case d is
      when "00" | "01" | "10" | "11" => v := 1;
    end case;
    case x is
      when X"00000000000000000000000000000000000000000000000000" => v := 1;
    end case;
  end process;
end architecture;
