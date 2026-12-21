-- Case expressions of discrete types, a character array type and a
-- universal integer; matching case expressions of STD_ULOGIC, BIT and
-- one-dimensional arrays of them, also in a selected variable assignment
-- (LRM 10.9, 10.6.4).
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: work.e(a) architecture t.vhd
-- CHECK-NOT: error
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity e is
end;
architecture a of e is
  type state is (idle, run);
begin
  process
    variable st : state;
    variable n : integer range 0 to 3;
    variable str : string(1 to 2);
    variable u : std_ulogic;
    variable uv : std_ulogic_vector(1 downto 0);
    variable bt : bit;
    variable bv : bit_vector(1 downto 0);
    variable r : integer;
  begin
    case st is when others => null; end case;
    case n is when others => null; end case;
    case str is when others => null; end case;
    case 4 is when others => null; end case;
    case? u is when '-' => null; when others => null; end case?;
    case? uv is when "1-" => null; when others => null; end case?;
    case? bt is when others => null; end case?;
    case? bv is when others => null; end case?;
    with uv select? r := 1 when "1-", 0 when others;
    wait;
  end process;
end;
