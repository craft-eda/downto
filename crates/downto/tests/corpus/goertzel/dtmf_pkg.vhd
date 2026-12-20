-- DTMF tone plan, Goertzel coefficients and the keypad map.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;

package dtmf_pkg is
  constant SAMPLE_RATE : positive := 8000;
  constant COEF_FRAC   : positive := 14;

  type tone_group is (row, col);
  subtype tone_index is natural range 0 to 3;
  type tone_table is array (tone_group, tone_index) of positive;

  constant TONES : tone_table := (
    row => (697, 770, 852, 941),
    col => (1209, 1336, 1477, 1633));

  type keypad_t is array (tone_index, tone_index) of character;
  constant KEYPAD : keypad_t := ("123A", "456B", "789C", "*0#D");

  subtype power_t is signed(63 downto 0);
  type power_array is array (natural range <>) of power_t;

  -- Bin index of a tone for a block length, and the Q14 coefficient 2 cos(w).
  function bin_of(freq : positive; block_len : positive) return natural;
  function coefficient(freq : positive; block_len : positive) return integer;

  -- Row and column of a key, or (4, 4) when it is not on the keypad.
  procedure locate(constant key : in character; variable r, c : out natural);
end package dtmf_pkg;

package body dtmf_pkg is
  function bin_of(freq : positive; block_len : positive) return natural is
  begin
    return integer(round(real(block_len) * real(freq) / real(SAMPLE_RATE)));
  end function bin_of;

  function coefficient(freq : positive; block_len : positive) return integer is
    constant W : real := MATH_2_PI * real(bin_of(freq, block_len)) / real(block_len);
  begin
    return integer(round(2.0 * cos(W) * 2.0 ** COEF_FRAC));
  end function coefficient;

  procedure locate(constant key : in character; variable r, c : out natural) is
  begin
    r := 4;
    c := 4;
    rows : for i in KEYPAD'range(1) loop
      for j in KEYPAD'range(2) loop
        if KEYPAD(i, j) = key then
          r := i;
          c := j;
          exit rows;
        end if;
      end loop;
    end loop rows;
  end procedure locate;
end package body dtmf_pkg;
