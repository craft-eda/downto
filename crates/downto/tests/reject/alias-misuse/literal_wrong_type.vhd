package bus_states is
  type phase_t is (IDLE, ADDR, DATA, RESP);
  type mode_t is (READ, WRITE);
end package bus_states;

use work.bus_states.all;

entity bus_phase is
  port (clk : in bit; start : in bit; phase : out phase_t);
end entity bus_phase;

architecture rtl of bus_phase is
  alias ADDRESS is ADDR [return mode_t];
  signal p : phase_t := IDLE;
begin
  advance : process (clk) is
  begin
    if clk'event and clk = '1' then
      case p is
        when IDLE => if start = '1' then p <= ADDRESS; end if;
        when ADDR => p <= DATA;
        when DATA => p <= RESP;
        when RESP => p <= IDLE;
      end case;
    end if;
  end process advance;
  phase <= p;
end architecture rtl;
