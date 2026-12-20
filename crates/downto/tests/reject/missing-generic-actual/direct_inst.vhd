library ieee;
use ieee.std_logic_1164.all;

entity debounce is
  generic (
    STABLE_CYCLES : positive;
    ACTIVE_LOW    : boolean := false
  );
  port (
    clk   : in  std_ulogic;
    raw   : in  std_ulogic;
    clean : out std_ulogic
  );
end entity debounce;

architecture rtl of debounce is
  signal last  : std_ulogic := '0';
  signal count : natural range 0 to STABLE_CYCLES := 0;
begin
  filter : process (clk) is
  begin
    if rising_edge(clk) then
      if raw /= last then
        last  <= raw;
        count <= 0;
      elsif count < STABLE_CYCLES then
        count <= count + 1;
      else
        clean <= raw xor '1' when ACTIVE_LOW else raw;
      end if;
    end if;
  end process filter;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

entity keypad is
  generic (KEY_COUNT : positive := 4);
  port (clk : in std_ulogic; rows : in std_ulogic_vector(KEY_COUNT - 1 downto 0); keys : out std_ulogic_vector(KEY_COUNT - 1 downto 0));
end entity keypad;

architecture rtl of keypad is
begin
  key : for i in rows'range generate
    db : entity work.debounce
      generic map (ACTIVE_LOW => true)
      port map (clk => clk, raw => rows(i), clean => keys(i));
  end generate key;
end architecture rtl;
