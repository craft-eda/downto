library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library dsp;
use dsp.math_util.all;

entity moving_average is
  generic (
    SAMPLE_BITS : positive := 12;
    TAPS        : positive := 8
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    valid_in : in  std_ulogic;
    sample   : in  signed(SAMPLE_BITS - 1 downto 0);
    valid    : out std_ulogic;
    average  : out signed(SAMPLE_BITS - 1 downto 0)
  );
end entity moving_average;

architecture rtl of moving_average is
  constant ACC_BITS : positive := SAMPLE_BITS + clog2(TAPS);
  subtype sample_t is signed(SAMPLE_BITS - 1 downto 0);
  subtype acc_t is signed(ACC_BITS - 1 downto 0);

  function widen(s : sample_t) return acc_t is
  begin
    return resize(s, ACC_BITS);
  end function;

  package taps_ring is new dsp.ring_buffer_pkg
    generic map (element_t => sample_t, DEPTH => TAPS, ZERO => (sample_t'range => '0'));

  package taps_geom is new dsp.geometry_pkg generic map (DEPTH => TAPS);

  package win is new dsp.window_pkg generic map (geom => taps_geom);

  package acc is new dsp.accumulator_pkg
    generic map (sample_t => sample_t, acc_t => acc_t, widen => widen);

  signal window  : win.window_t := win.RESET_WINDOW;
  signal samples : taps_ring.ring_t := taps_ring.empty_ring;
  signal total  : acc_t := (others => '0');
begin
  filter : process (clk) is
    variable next_window : win.window_t;
    variable next_total  : acc_t;
  begin
    if rising_edge(clk) then
      valid <= '0';
      if rst = '1' then
        window  <= win.RESET_WINDOW;
        samples <= taps_ring.empty_ring;
        total  <= (others => '0');
      elsif valid_in = '1' then
        if taps_ring.is_full(samples) then
          next_total := acc.update(total, sample, taps_ring.oldest(samples));
        else
          next_total := acc.update(total, sample, taps_ring.ZERO);
        end if;
        next_window := window;
        if win."/="(window, win.FULL_WINDOW) then
          next_window.pushed := window.pushed + 1;
          next_window.primed := window.pushed + 1 = taps_geom.LENGTH;
        end if;
        samples <= taps_ring.push(samples, sample);
        window  <= next_window;
        total  <= next_total;
        if next_window.primed then
          valid <= '1';
          if taps_geom.EXACT_SHIFT then
            average <= resize(shift_right(next_total, taps_geom.SHIFT), SAMPLE_BITS);
          else
            average <= resize(next_total / TAPS, SAMPLE_BITS);
          end if;
        end if;
      end if;
    end if;
  end process filter;
end architecture rtl;
