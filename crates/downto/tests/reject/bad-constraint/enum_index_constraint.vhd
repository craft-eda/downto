library ieee;
use ieee.std_logic_1164.all;

package ctrl_types is
  type state_t is (IDLE, LOAD, RUN, DONE);
  type reg_array is array (natural range <>) of std_ulogic_vector(7 downto 0);
end package ctrl_types;

library ieee;
use ieee.std_logic_1164.all;
use work.ctrl_types.all;

entity state_regs is
  port (
    clk   : in  std_ulogic;
    state : in  state_t;
    din   : in  std_ulogic_vector(7 downto 0)
  );
end entity state_regs;

architecture rtl of state_regs is
  signal per_state : reg_array(IDLE to DONE);
begin
  capture : process (clk) is
  begin
    if rising_edge(clk) then
      per_state(state_t'pos(state)) <= din;
    end if;
  end process capture;
end architecture rtl;
