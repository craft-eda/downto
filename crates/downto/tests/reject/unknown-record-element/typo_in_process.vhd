library ieee;
use ieee.std_logic_1164.all;

package frame_pkg is
  type frame_t is record
    length : natural range 0 to 2047;
    vlan   : boolean;
    crc_ok : boolean;
  end record;
end package frame_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.frame_pkg.all;

entity frame_filter is
  generic (MAX_LEN : positive := 1518);
  port (clk : in std_ulogic; frame : in frame_t; accept : out std_ulogic);
end entity frame_filter;

architecture rtl of frame_filter is
begin
  judge : process (clk) is
  begin
    if rising_edge(clk) then
      if frame.crc_ok and frame.lenght <= MAX_LEN then
        accept <= '1';
      else
        accept <= '0';
      end if;
    end if;
  end process judge;
end architecture rtl;
