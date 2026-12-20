library ieee;
use ieee.std_logic_1164.all;

package link_states is
  type tx_state_t is (TX_IDLE, TX_START, TX_DATA, TX_STOP);
  type rx_state_t is (RX_IDLE, RX_SYNC, RX_DATA, RX_CHECK);
end package link_states;

library ieee;
use ieee.std_logic_1164.all;
use work.link_states.all;

entity tx_fsm is
  port (clk, rst, go, last : in std_ulogic; busy : out std_ulogic);
end entity tx_fsm;

architecture rtl of tx_fsm is
  signal state : tx_state_t := TX_IDLE;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state <= RX_IDLE;
      else
        case state is
          when TX_IDLE  => if go = '1' then state <= TX_START; end if;
          when TX_START => state <= TX_DATA;
          when TX_DATA  => if last = '1' then state <= TX_STOP; end if;
          when TX_STOP  => state <= TX_IDLE;
        end case;
      end if;
    end if;
  end process step;
  busy <= '0' when state = TX_IDLE else '1';
end architecture rtl;
