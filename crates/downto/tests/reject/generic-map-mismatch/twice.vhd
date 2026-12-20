library ieee;
use ieee.std_logic_1164.all;

entity debouncer is
  generic (STABLE_CYCLES : positive := 16; ACTIVE_LOW : boolean := false);
  port (clk : in std_ulogic; raw : in std_ulogic; clean : out std_ulogic);
end entity debouncer;

architecture rtl of debouncer is
  signal count : natural range 0 to STABLE_CYCLES := 0;
  signal level : std_ulogic := '0';
begin
  filter : process (clk) is
    variable sample : std_ulogic;
  begin
    if rising_edge(clk) then
      sample := raw xor '1' when ACTIVE_LOW else raw;
      if sample = level then
        count <= 0;
      elsif count = STABLE_CYCLES then
        level <= sample;
        count <= 0;
      else
        count <= count + 1;
      end if;
    end if;
  end process filter;
  clean <= level;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity button_panel is
  port (clk : in std_ulogic; btn_n : in std_ulogic; pressed : out std_ulogic);
end entity button_panel;

architecture rtl of button_panel is
begin
  db : entity work.debouncer
    generic map (STABLE_CYCLES => 32, STABLE_CYCLES => 64)
    port map (clk => clk, raw => btn_n, clean => pressed);
end architecture rtl;
