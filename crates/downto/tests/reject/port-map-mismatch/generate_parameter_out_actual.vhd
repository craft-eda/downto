library ieee;
use ieee.std_logic_1164.all;

entity lane_tag is
  port (clk : in std_ulogic; tag : out natural);
end entity lane_tag;

architecture rtl of lane_tag is
begin
  tag <= 0;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity tag_array is
  generic (LANES : positive := 4);
  port (clk : in std_ulogic; total : out natural);
end entity tag_array;

architecture rtl of tag_array is
  type tag_vec is array (0 to LANES - 1) of natural;
  signal tags : tag_vec;
begin
  lanes_gen : for n in 0 to LANES - 1 generate
    u : entity work.lane_tag
      port map (clk => clk, tag => n);
  end generate lanes_gen;
  total <= tags(0) + tags(LANES - 1);
end architecture rtl;
