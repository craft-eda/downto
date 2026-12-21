-- Synthesises a dialled number as DTMF blocks with pauses and noise, checks
-- the decoded keys, and compares the bin powers with a real-valued Goertzel.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use ieee.math_real.all;
library tone_lib;
use tone_lib.dtmf_pkg.all;
use std.env.finish;

entity dtmf_tb is
  generic (
    BLOCK_LEN : positive := 205;
    DIAL      : string := "5551234#*0D";
    AMPLITUDE : positive := 700
  );
end entity dtmf_tb;

architecture sim of dtmf_tb is
  constant PERIOD : time := 125 us / 1000;

  signal clk       : std_ulogic := '0';
  signal rst       : std_ulogic := '1';
  signal in_valid  : std_ulogic := '0';
  signal x         : signed(11 downto 0) := (others => '0');
  signal key_valid : std_ulogic;
  signal key       : character;
  signal detected  : boolean;
  signal powers    : power_array(0 to 7);
  signal finished  : boolean := false;

  -- Block contents: a key, or a pause when the character is a space.
  function block_plan return string is
    variable s : string(1 to 2 * DIAL'length);
  begin
    for i in DIAL'range loop
      s(2 * (i - DIAL'low) + 1) := DIAL(i);
      s(2 * (i - DIAL'low) + 2) := ' ';
    end loop;
    return s;
  end function block_plan;

  constant PLAN : string := block_plan;

  function sample(key : character; n : natural; blk : natural) return integer is
    variable r, c  : natural;
    variable v     : real := 0.0;
    variable noise : integer := ((n + 31 * blk) * 7919) mod 61 - 30;
  begin
    locate(key, r, c);
    if r < 4 then
      v := real(AMPLITUDE) * (sin(MATH_2_PI * real(TONES(row, r)) * real(n) / real(SAMPLE_RATE))
                              + 0.8 * sin(MATH_2_PI * real(TONES(col, c)) * real(n) / real(SAMPLE_RATE)));
    end if;
    return integer(v) + noise;
  end function sample;

  -- Floating-point Goertzel power of one tone over one block.
  function model_power(key : character; blk : natural; freq : positive) return real is
    constant C  : real := real(coefficient(freq, BLOCK_LEN)) / 2.0 ** COEF_FRAC;
    variable s0, s1, s2 : real := 0.0;
  begin
    for n in 0 to BLOCK_LEN - 1 loop
      s0 := real(sample(key, n, blk)) + C * s1 - s2;
      s2 := s1;
      s1 := s0;
    end loop;
    return s1 * s1 + s2 * s2 - C * s1 * s2;
  end function model_power;
begin
  clk <= not clk after PERIOD / 2 when not finished;

  dut : entity tone_lib.dtmf_detector
    generic map (BLOCK_LEN => BLOCK_LEN, DATA_BITS => 12, THRESHOLD => 100)
    port map (clk => clk, rst => rst, in_valid => in_valid, x => x, key_valid => key_valid,
              key => key, detected => detected, powers => powers);

  source : process is
  begin
    wait until falling_edge(clk);
    rst <= '0';
    for b in PLAN'range loop
      for n in 0 to BLOCK_LEN - 1 loop
        wait until falling_edge(clk);
        x        <= to_signed(sample(PLAN(b), n, b), 12);
        in_valid <= '1';
        wait until falling_edge(clk);
        in_valid <= '0';               -- one idle cycle between samples
      end loop;
    end loop;
    wait;
  end process source;

  sink : process is
    variable heard  : string(1 to DIAL'length);
    variable count  : natural := 0;
    variable model  : real;
    variable got    : real;
    variable r, c   : natural;
    variable slot   : natural;
  begin
    for b in PLAN'range loop
      wait until rising_edge(clk) and key_valid = '1';
      if PLAN(b) = ' ' then
        assert not detected report "tone detected in a pause, block " & integer'image(b)
          severity failure;
      else
        assert detected and key = PLAN(b)
          report "block " & integer'image(b) & ": sent " & PLAN(b) & ", heard "
                 & character'image(key) & " detected=" & boolean'image(detected)
          severity failure;
        count := count + 1;
        heard(count) := key;
        locate(PLAN(b), r, c);
        for g in tone_group loop
          model := model_power(PLAN(b), b, TONES(g, r)) when g = row
                   else model_power(PLAN(b), b, TONES(g, c));
          slot  := tone_group'pos(g) * 4;
          slot  := slot + r when g = row else slot + c;
          got   := real(to_integer(shift_right(powers(slot), 16))) * 65536.0;
          assert abs (got - model) <= 0.02 * model + 2.0 * 65536.0
            report "block " & integer'image(b) & " " & tone_group'image(g) & " power "
                   & real'image(got) & ", model " & real'image(model)
            severity failure;
        end loop;
      end if;
    end loop;
    assert heard = DIAL report "dialled " & DIAL & " heard " & heard severity failure;
    report "decoded " & heard & " (" & integer'image(count) & " keys)";
    report "goertzel: PASS";
    finished <= true;
    wait for PERIOD;
    finish;
  end process sink;
end architecture sim;
