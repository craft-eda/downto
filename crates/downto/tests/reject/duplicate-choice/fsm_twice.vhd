library ieee;
use ieee.std_logic_1164.all;

entity spi_ctrl is
  port (
    clk, rst : in  std_ulogic;
    start    : in  std_ulogic;
    bit_done : in  std_ulogic;
    last_bit : in  std_ulogic;
    cs_n     : out std_ulogic;
    busy     : out std_ulogic
  );
end entity spi_ctrl;

architecture rtl of spi_ctrl is
  type state_t is (IDLE, SELECT_DEV, SHIFT, DESELECT);
  signal state : state_t := IDLE;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state <= IDLE;
      else
        case state is
          when IDLE       => if start = '1' then state <= SELECT_DEV; end if;
          when SELECT_DEV => state <= SHIFT;
          when SHIFT      => if bit_done = '1' and last_bit = '1' then state <= DESELECT; end if;
          when DESELECT   => state <= IDLE;
          when SHIFT      => null;
        end case;
      end if;
    end if;
  end process step;
  cs_n <= '1' when state = IDLE else '0';
  busy <= '0' when state = IDLE else '1';
end architecture rtl;
