library ieee;
use ieee.std_logic_1164.all;

package lfsr_pkg is
  function step(state : std_ulogic_vector(15 downto 0)) return std_ulogic_vector;
  function seed return std_ulogic_vector;
end package lfsr_pkg;

package body lfsr_pkg is
  shared variable last_state : std_ulogic_vector(15 downto 0);

  function step(state : std_ulogic_vector(15 downto 0)) return std_ulogic_vector is
    variable fb : std_ulogic;
  begin
    fb := state(15) xor state(13) xor state(12) xor state(10);
    return state(14 downto 0) & fb;
  end function;

  function seed return std_ulogic_vector is
  begin
    return x"ACE1";
  end function;
end package body lfsr_pkg;
