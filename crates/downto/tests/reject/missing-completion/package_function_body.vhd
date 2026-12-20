library ieee;
use ieee.std_logic_1164.all;

package ecc_pkg is
  function syndrome(data : std_ulogic_vector(7 downto 0); check : std_ulogic_vector(3 downto 0))
    return std_ulogic_vector;
  function parity_bits(data : std_ulogic_vector(7 downto 0)) return std_ulogic_vector;
end package ecc_pkg;

package body ecc_pkg is
  function syndrome(data : std_ulogic_vector(7 downto 0); check : std_ulogic_vector(3 downto 0))
    return std_ulogic_vector is
    variable s : std_ulogic_vector(3 downto 0);
  begin
    s(0) := data(0) xor data(1) xor data(3) xor data(4) xor data(6) xor check(0);
    s(1) := data(0) xor data(2) xor data(3) xor data(5) xor data(6) xor check(1);
    s(2) := data(1) xor data(2) xor data(3) xor data(7) xor check(2);
    s(3) := data(4) xor data(5) xor data(6) xor data(7) xor check(3);
    return s;
  end function;
end package body ecc_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.ecc_pkg.all;

entity ecc_check is
  port (
    data  : in  std_ulogic_vector(7 downto 0);
    check : in  std_ulogic_vector(3 downto 0);
    error : out std_ulogic
  );
end entity ecc_check;

architecture rtl of ecc_check is
begin
  error <= or syndrome(data, check);
end architecture rtl;
