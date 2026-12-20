library ieee;
use ieee.std_logic_1164.all;

entity fir_core is
  generic (TAPS : positive := 16);
  port (clk : in std_ulogic; x : in integer; y : out integer);
end entity fir_core;

architecture rtl of fir_core is
  type coef_t is array (0 to TAPS - 1) of integer;
  function coefficients(taps : positive) return coef_t is
    variable c : coef_t;
  begin
    assert taps <= 32 report "coefficient ROM holds at most 32 taps" severity failure;
    for i in c'range loop
      c(i) := 32 - abs (2 * i - taps);
    end loop;
    return c;
  end function;
  constant COEF : coef_t := coefficients(TAPS);
begin
  y <= x * COEF(0) when rising_edge(clk);
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity audio_path is
  port (clk : in std_ulogic; sample : in integer; filtered : out integer);
end entity audio_path;

architecture rtl of audio_path is
  component fir_core is
    generic (TAPS : positive := 16);
    port (clk : in std_ulogic; x : in integer; y : out integer);
  end component fir_core;
begin
  lowpass : component fir_core
    generic map (TAPS => 48)
    port map (clk => clk, x => sample, y => filtered);
end architecture rtl;
