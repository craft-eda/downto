library ieee;
use ieee.std_logic_1164.all;

entity door_fsm is
  port (
    clk, open_cmd, closed_sensor : in std_ulogic;
    motor_on                     : out std_ulogic
  );
end entity door_fsm;

architecture rtl of door_fsm is
  type state_t is (SHUT, OPENING, OPENED, CLOSING);
  signal state : state_t := SHUT;
begin
  step : process (clk) is
  begin
    if rising_edge(clk) then
      case state is
        when SHUT    => if open_cmd = '1' then state <= OPENING; end if;
        when OPENING => state <= OPENED;
        when OPENED  => if open_cmd = '0' then state <= 'C'; end if;
        when CLOSING => if closed_sensor = '1' then state <= SHUT; end if;
      end case;
    end if;
  end process step;

  motor_on <= '1' when state = OPENING or state = CLOSING else '0';
end architecture rtl;
