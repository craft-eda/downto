library ieee;
use ieee.std_logic_1164.all;

entity adc_sequencer is
  generic (
    CLK_PERIOD : time := 10 ns;
    CYCLES     : positive := 12
  );
  port (
    clk    : in  std_ulogic;
    start  : in  std_ulogic;
    sample : out std_ulogic;
    ready  : out std_ulogic
  );
end entity adc_sequencer;

architecture rtl of adc_sequencer is
  subtype settle_t is time range 0 ns to 100 ns;
  constant SETTLE : settle_t := CYCLES * CLK_PERIOD;
  constant WAIT_CYCLES : natural := SETTLE / CLK_PERIOD;
  signal count : natural range 0 to WAIT_CYCLES := 0;
begin
  seq : process (clk) is
  begin
    if rising_edge(clk) then
      sample <= '0';
      if start = '1' and count = 0 then
        count <= WAIT_CYCLES;
      elsif count > 1 then
        count <= count - 1;
      elsif count = 1 then
        count  <= 0;
        sample <= '1';
      end if;
    end if;
  end process seq;
  ready <= '1' when count = 0 else '0';
end architecture rtl;
