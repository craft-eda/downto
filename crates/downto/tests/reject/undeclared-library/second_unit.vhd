library ieee;
use ieee.std_logic_1164.all;

package handshake_pkg is
  type hs_state is (IDLE, REQUESTED, GRANTED);
end package handshake_pkg;

use ieee.std_logic_1164.all;
use work.handshake_pkg.all;

entity req_ack is
  port (
    clk, req, ack : in  std_ulogic;
    busy          : out std_ulogic
  );
end entity req_ack;

architecture rtl of req_ack is
  signal state : hs_state := IDLE;
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      case state is
        when IDLE      => if req = '1' then state <= REQUESTED; end if;
        when REQUESTED => if ack = '1' then state <= GRANTED; end if;
        when GRANTED   => if req = '0' then state <= IDLE; end if;
      end case;
    end if;
  end process;
  busy <= '0' when state = IDLE else '1';
end architecture rtl;
