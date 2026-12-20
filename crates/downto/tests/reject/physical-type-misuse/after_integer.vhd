library ieee;
use ieee.std_logic_1164.all;

entity delay_line is
  generic (
    TAPS      : positive := 4;
    TAP_DELAY : time := 250 ps
  );
  port (
    d   : in  std_ulogic;
    q   : out std_ulogic;
    all_taps : out std_ulogic_vector(1 to TAPS)
  );
end entity delay_line;

architecture behav of delay_line is
  signal taps_s : std_ulogic_vector(0 to TAPS) := (others => '0');
begin
  taps_s(0) <= d;
  chain : for i in 1 to TAPS generate
    taps_s(i) <= transport taps_s(i - 1) after TAP_DELAY;
  end generate chain;
  q <= transport d after 250;
  all_taps <= taps_s(1 to TAPS);
end architecture behav;
