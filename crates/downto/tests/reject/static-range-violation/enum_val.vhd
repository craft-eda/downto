library ieee;
use ieee.std_logic_1164.all;

package link_types is
  type link_state is (DOWN, TRAINING, UP, ERROR_STATE);
  constant RESET_STATE : link_state := link_state'val(4);
end package link_types;

library ieee;
use ieee.std_logic_1164.all;
use work.link_types.all;

entity link_fsm is
  port (
    clk, rst : in  std_ulogic;
    trained  : in  std_ulogic;
    link_up  : out std_ulogic
  );
end entity link_fsm;

architecture rtl of link_fsm is
  signal state : link_state := RESET_STATE;
begin
  state <= RESET_STATE when rst = '1' else UP when trained = '1' and rising_edge(clk);
  link_up <= '1' when state = UP else '0';
end architecture rtl;
