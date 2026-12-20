library ieee;
use ieee.std_logic_1164.all;

entity edge_detect is
  generic (KIND : natural range 0 to 3 := 0);
  port (clk : in std_ulogic; d : in std_ulogic; pulse : out std_ulogic);
end entity edge_detect;

architecture rtl of edge_detect is
  signal last : std_ulogic := '0';
begin
  last <= d when rising_edge(clk);

  sel : case KIND generate
    when rise : 0 =>
      pulse <= d and not last;
    when fall : 1 =>
      pulse <= last and not d;
    when both : 1 =>
      pulse <= d xor last;
    when none : others =>
      pulse <= '0';
  end generate sel;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity edge_top is
end entity edge_top;

architecture sim of edge_top is
  signal clk, d, p : std_ulogic := '0';
begin
  u : entity work.edge_detect generic map (KIND => 2) port map (clk => clk, d => d, pulse => p);
end architecture sim;
