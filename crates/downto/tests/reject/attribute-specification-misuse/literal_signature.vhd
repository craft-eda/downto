package fsm_attrs is
  type link_state is (DOWN, TRAIN, UP);
  type power_state is (OFF, ON_STATE);
  attribute encoding : string;
  attribute encoding of UP [return power_state] : literal is "11";
end package fsm_attrs;

use work.fsm_attrs.all;

entity link_monitor is
  port (clk : in bit; ok : in bit; state : out link_state);
end entity link_monitor;

architecture rtl of link_monitor is
  signal s : link_state := DOWN;
begin
  step : process (clk) is
  begin
    if clk'event and clk = '1' then
      case s is
        when DOWN => s <= TRAIN;
        when TRAIN => if ok = '1' then s <= UP; end if;
        when UP => if ok = '0' then s <= DOWN; end if;
      end case;
    end if;
  end process step;
  state <= s;
end architecture rtl;
