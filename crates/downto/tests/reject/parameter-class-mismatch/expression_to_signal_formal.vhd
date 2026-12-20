library ieee;
use ieee.std_logic_1164.all;

entity frame_check is
  port (
    sync  : in std_ulogic;
    valid : in std_ulogic;
    data  : in std_ulogic_vector(7 downto 0)
  );
end entity frame_check;

architecture behav of frame_check is
  signal sync_ok : std_ulogic;

  procedure check_stable(signal s : in std_ulogic; constant window : in time) is
  begin
    if s'event then
      assert s'last_event >= window
        report "glitch shorter than window" severity warning;
    end if;
  end procedure;
begin
  sync_ok <= sync and valid;
  check_stable(sync and valid, 2 ns);
end architecture behav;
