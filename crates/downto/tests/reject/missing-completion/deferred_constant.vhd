library ieee;
use ieee.std_logic_1164.all;

package chip_id_pkg is
  constant VENDOR_ID : std_ulogic_vector(15 downto 0) := x"1D0F";
  constant DEVICE_ID : std_ulogic_vector(15 downto 0);
  function id_word return std_ulogic_vector;
end package chip_id_pkg;

package body chip_id_pkg is
  function id_word return std_ulogic_vector is
  begin
    return VENDOR_ID & DEVICE_ID;
  end function;
end package body chip_id_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.chip_id_pkg.all;

entity id_register is
  port (
    clk  : in  std_ulogic;
    rd   : in  std_ulogic;
    data : out std_ulogic_vector(31 downto 0)
  );
end entity id_register;

architecture rtl of id_register is
begin
  process (clk) is
  begin
    if rising_edge(clk) and rd = '1' then
      data <= id_word;
    end if;
  end process;
end architecture rtl;
