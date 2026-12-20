use work.board_signals.all;
use work.debug_signals.all;

entity blinker is
  generic (HALF_PERIOD : positive := 25_000_000);
  port (
    clk : in  bit;
    led : out bit
  );
end entity blinker;

architecture rtl of blinker is
  signal count : natural range 0 to HALF_PERIOD - 1 := 0;
  signal state : bit := '0';
begin
  toggle : process (clk) is
  begin
    if clk'event and clk = '1' then
      if sys_reset = '1' then
        count <= 0;
        state <= '0';
      elsif count = HALF_PERIOD - 1 then
        count <= 0;
        state <= not state;
      else
        count <= count + 1;
      end if;
    end if;
  end process toggle;
  led <= state;
end architecture rtl;
