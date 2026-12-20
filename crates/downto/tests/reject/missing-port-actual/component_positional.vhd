library ieee;
use ieee.std_logic_1164.all;

entity dff_en is
  port (
    clk : in  std_ulogic;
    en  : in  std_ulogic;
    d   : in  std_ulogic;
    q   : out std_ulogic
  );
end entity dff_en;

architecture rtl of dff_en is
begin
  q <= d when rising_edge(clk) and en = '1';
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity shift4 is
  port (clk, load, sin : in std_ulogic; taps : out std_ulogic_vector(3 downto 0));
end entity shift4;

architecture rtl of shift4 is
  component dff_en is
    port (clk, en, d : in std_ulogic; q : out std_ulogic);
  end component dff_en;
  signal chain : std_ulogic_vector(4 downto 0);
begin
  chain(4) <= sin;
  first : component dff_en port map (clk, open, chain(4), chain(3));
  rest : for i in 2 downto 0 generate
    ff : component dff_en port map (clk, load, chain(i + 1), chain(i));
  end generate rest;
  taps <= chain(3 downto 0);
end architecture rtl;
