-- A bank of lanes, each with its own polynomial and seed.
library ieee;
use ieee.std_logic_1164.all;
use work.scr_pkg.all;

entity scrambler_bank is
  generic (
    LANES      : positive := 4;
    WIDTH      : positive := 16;
    RX_MODE    : boolean  := false;
    SEED_BASE  : natural  := 1);
  port (
    clk, rst : in  std_ulogic;
    en       : in  std_ulogic;
    din      : in  std_ulogic_vector(LANES * WIDTH - 1 downto 0);
    dout     : out std_ulogic_vector(LANES * WIDTH - 1 downto 0));
end entity scrambler_bank;

architecture structural of scrambler_bank is
begin
  lanes_gen : for l in 0 to LANES - 1 generate
    subtype lane_range is natural range (l + 1) * WIDTH - 1 downto l * WIDTH;
  begin
    lane : entity work.scrambler_lane
      generic map (
        POLY_SEL   => l,
        WIDTH      => WIDTH,
        RX_MODE    => RX_MODE,
        SEED       => SEED_BASE + 37 * l)
      port map (
        clk  => clk,
        rst  => rst,
        en   => en,
        din  => din(lane_range),
        dout => dout(lane_range));
  end generate lanes_gen;
end architecture structural;
