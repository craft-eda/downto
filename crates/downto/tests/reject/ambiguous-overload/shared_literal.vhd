package signal_types is
  type lamp_t is (RED, YELLOW, GREEN);
  type alarm_t is (GREEN, AMBER, RED);

  function severity_of(l : lamp_t) return natural;
  function severity_of(a : alarm_t) return natural;
end package signal_types;

package body signal_types is
  function severity_of(l : lamp_t) return natural is
  begin
    return lamp_t'pos(l);
  end function;

  function severity_of(a : alarm_t) return natural is
  begin
    return 10 * alarm_t'pos(a);
  end function;
end package body signal_types;

use work.signal_types.all;

entity panel is
  port (stop : out natural);
end entity panel;

architecture rtl of panel is
begin
  stop <= severity_of(RED);
end architecture rtl;
