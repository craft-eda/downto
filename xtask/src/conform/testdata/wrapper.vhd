library ieee;
use ieee.std_logic_1164.all;
use work.gen_pkg.all;
library other_lib;

entity conform_wrap is
end entity conform_wrap;

architecture probe of conform_wrap is
  constant width : positive := 4;
  constant kind : shifter_kind := logarithmic;
  constant pipeline : natural range 0 to 7 := 0;
  constant mask : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '0');
  constant fill : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '0');
  constant \Odd;name\ : string := "a;b""c";
  signal clk : std_ulogic;
  signal data : std_ulogic_vector(WIDTH - 1 downto 0) := (others => '1');
  signal result : std_ulogic_vector;
begin
  conform_dut : entity work.rotator(rtl)
    generic map (width => width, kind => kind, pipeline => pipeline, mask => mask, fill => fill, \Odd;name\ => \Odd;name\)
    port map (clk => clk, data => data, result => result);
  conform_p1 : entity work.conform_probe_1;
  conform_p2 : entity other_lib.conform_probe_2;
  conform_p3 : entity other_lib.conform_probe_3;
end architecture probe;
