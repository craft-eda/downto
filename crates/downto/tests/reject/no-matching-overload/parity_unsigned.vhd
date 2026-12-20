library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package ecc_util is
  function parity(v : std_ulogic_vector) return std_ulogic;
end package ecc_util;

package body ecc_util is
  function parity(v : std_ulogic_vector) return std_ulogic is
  begin
    return xor v;
  end function;
end package body ecc_util;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.ecc_util.all;

entity parity_gen is
  port (data : in unsigned(31 downto 0); par : out std_ulogic);
end entity parity_gen;

architecture rtl of parity_gen is
begin
  par <= parity(data);
end architecture rtl;
