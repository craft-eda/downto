library ieee;
use ieee.std_logic_1164.all;

entity edge_detect is
  port (
    clk  : in  std_ulogic;
    rst  : in  std_ulogic;
    sig  : in  std_ulogic;
    rise : out std_ulogic;
    fall : out std_ulogic
  );
end entity edge_detect;

architecture rtl of edge_detect is
  signal last : std_ulogic := '0';
begin
  track : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        last <= '0';
      else
        last <= sig;
      end if;
    end if;
  end process track;
  rise <= sig and not last;
  fall <= last and not sig;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity button_events is
  port (clk, rst, button : in std_ulogic; pressed, released : out std_ulogic);
end entity button_events;

architecture rtl of button_events is
begin
  edges : entity work.edge_detect
    port map (clk => clk, sig => button, rise => pressed, fall => released);
end architecture rtl;
