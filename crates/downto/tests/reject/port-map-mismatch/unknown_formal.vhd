library ieee;
use ieee.std_logic_1164.all;

entity edge_detect is
  port (
    clk    : in  std_ulogic;
    signal_in : in  std_ulogic;
    rise   : out std_ulogic;
    fall   : out std_ulogic
  );
end entity edge_detect;

architecture rtl of edge_detect is
  signal last : std_ulogic := '0';
begin
  sample : process (clk) is
  begin
    if rising_edge(clk) then
      last <= signal_in;
    end if;
  end process sample;
  rise <= signal_in and not last;
  fall <= last and not signal_in;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity key_scanner is
  port (clk : in std_ulogic; key : in std_ulogic; pressed, released : out std_ulogic);
end entity key_scanner;

architecture rtl of key_scanner is
begin
  edges : entity work.edge_detect
    port map (clk => clk, sig_in => key, rise => pressed, fall => released);
end architecture rtl;
