library ieee;
use ieee.std_logic_1164.all;

entity link_monitor is
  port (
    clk      : in  std_ulogic;
    crc_err  : in  std_ulogic;
    full     : in  std_ulogic;
    alarm    : out std_ulogic
  );
end entity link_monitor;

architecture rtl of link_monitor is
  type status_t is record
    crc      : std_ulogic;
    overflow : std_ulogic;
  end record;
  signal status : status_t := (others => '0');

  procedure note_overflow(signal st : inout status_t) is
  begin
    status.overflow <= '1';
  end procedure;
begin
  watch : process (clk) is
  begin
    if rising_edge(clk) then
      if crc_err = '1' then
        status.crc <= '1';
      end if;
      if full = '1' then
        note_overflow(status);
      end if;
    end if;
  end process watch;
  alarm <= status.crc or status.overflow;
end architecture rtl;
