package phase_pkg is
  type phase_t is (IDLE, DRIVE, SAMPLE, TURN);
  function phase_of (tick : natural) return phase_t;
end package;

package body phase_pkg is
  function phase_of (tick : natural) return phase_t is
  begin
    return phase_t'val(tick mod 4);
  end function;
end package body;

use work.phase_pkg.all;

entity phase_gen is
  port (
    tick   : in  natural;
    enable : out bit
  );
end entity;

architecture rtl of phase_gen is
begin
  gen : process (tick)
  begin
    case phase_of(tick) is
      when IDLE | TURN => enable <= '0';
      when DRIVE       => enable <= '1';
    end case;
  end process;
end architecture;
