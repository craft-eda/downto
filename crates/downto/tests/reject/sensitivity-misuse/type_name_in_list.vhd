library ieee;
use ieee.std_logic_1164.all;

entity fsm_out is
  port (
    clk  : in  std_ulogic;
    go   : in  std_ulogic;
    busy : out std_ulogic
  );
end entity fsm_out;

architecture rtl of fsm_out is
  type state_t is (idle, run, done);
  signal state : state_t := idle;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      case state is
        when idle => if go = '1' then state <= run; end if;
        when run  => state <= done;
        when done => state <= idle;
      end case;
    end if;
  end process step;

  decode : process (state_t) is
  begin
    busy <= '1' when state = run else '0';
  end process decode;
end architecture rtl;
