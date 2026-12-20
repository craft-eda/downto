library ieee;
use ieee.std_logic_1164.all;

entity mode_decode is
  port (
    mode_pins : in  bit_vector(1 downto 0);
    cfg_mode  : in  std_ulogic_vector(1 downto 0);
    agree     : out std_ulogic
  );
end entity mode_decode;

architecture rtl of mode_decode is
  signal straps : std_ulogic_vector(1 downto 0);
begin
  straps <= to_stdulogicvector(mode_pins);
  agree  <= mode_pins ?= cfg_mode;

  monitor : process (agree) is
  begin
    if agree = '0' then
      report "strap/config mismatch" severity note;
    end if;
  end process monitor;
end architecture rtl;
