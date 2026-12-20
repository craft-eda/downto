library ieee;
use ieee.std_logic_1164.all;

entity door_ctrl is
  port (
    clk, rst   : in  std_ulogic;
    open_req   : in  std_ulogic;
    close_req  : in  std_ulogic;
    at_limit   : in  std_ulogic;
    motor_on   : out std_ulogic;
    motor_dir  : out std_ulogic
  );
end entity door_ctrl;

architecture rtl of door_ctrl is
  type state_t is (CLOSED, OPENING, OPEN_WAIT, CLOSING);
  signal state : state_t := CLOSED;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        state <= CLOSED;
      else
        case state is
          when CLOSED =>
            if open_req = '1' then state <= OPENING; end if;
          when OPENING =>
            if at_limit = '1' then state <= OPEN_WAIT; end if;
          when OPEN_WAIT =>
            if close_req = '1' then state <= CLOSING; end if;
        end case;
      end if;
    end if;
  end process step;

  motor_on  <= '1' when state = OPENING or state = CLOSING else '0';
  motor_dir <= '1' when state = OPENING else '0';
end architecture rtl;
