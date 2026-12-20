library ieee;
use ieee.std_logic_1164.all;

entity lane_mask is
  generic (LANES : positive := 8);
  port (
    data   : in  std_ulogic_vector(LANES - 1 downto 0);
    mask   : in  std_ulogic_vector(LANES - 1 downto 0);
    masked : out std_ulogic_vector(LANES - 1 downto 0);
    any    : out std_ulogic
  );
end entity lane_mask;

architecture rtl of lane_mask is
begin
  lane : for i in 0 to LANES - 1 generate
  begin
    even_lane : if i mod 2 = 0 generate
      masked(i) <= data(i) and mask(i);
    else odd_lane : generate
      data(i) <= masked(i) and mask(i);
    end generate even_lane;
  end generate lane;
  any <= or masked;
end architecture rtl;
