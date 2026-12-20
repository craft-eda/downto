library ieee;
use ieee.std_logic_1164.all;

entity scl_line is
  port (
    master_drive : in  bit;
    slave_drive  : in  bit;
    scl          : out bit
  );
end entity scl_line;

architecture rtl of scl_line is
  subtype pulled_bit is resolved bit;
  signal line_level : pulled_bit;
begin
  line_level <= '0' when master_drive = '1' else 'Z';
  line_level <= '0' when slave_drive = '1' else 'Z';
  scl <= '0' when line_level = '0' else '1';

  check : process (line_level) is
  begin
    if line_level = 'X' then
      report "contention on scl" severity warning;
    end if;
  end process check;
end architecture rtl;
