library ieee;
use ieee.std_logic_1164.all;

entity alu_slice is
  generic (W : positive := 8);
  port (a, b : in std_ulogic_vector(W - 1 downto 0); op : in std_ulogic; y : out std_ulogic_vector(W - 1 downto 0));
end entity alu_slice;

architecture logic of alu_slice is
begin
  y <= a and b when op = '0' else a or b;
end architecture logic;

architecture xor_only of alu_slice is
begin
  y <= a xor b;
end architecture xor_only;

library ieee;
use ieee.std_logic_1164.all;

entity datapath is
  generic (LANES : positive := 4);
  port (a, b : in std_ulogic_vector(8 * LANES - 1 downto 0); op : in std_ulogic;
        y : out std_ulogic_vector(8 * LANES - 1 downto 0));
end entity datapath;

architecture structure of datapath is
  component slice_c is
    port (a, b : in std_ulogic_vector(7 downto 0); op : in std_ulogic; y : out std_ulogic_vector(7 downto 0));
  end component slice_c;
begin
  lane : for i in 0 to LANES - 1 generate
    u : component slice_c
      port map (a => a(8 * i + 7 downto 8 * i), b => b(8 * i + 7 downto 8 * i), op => op,
                y => y(8 * i + 7 downto 8 * i));
  end generate lane;
end architecture structure;

configuration datapath_cfg of datapath is
  for structure
    for lane(0 to 2)
      for u : slice_c use entity work.alu_slice(logic); end for;
    end for;
    for lane(4)
      for u : slice_c use entity work.alu_slice(xor_only); end for;
    end for;
  end for;
end configuration datapath_cfg;
