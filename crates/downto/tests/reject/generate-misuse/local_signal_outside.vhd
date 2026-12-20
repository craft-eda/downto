library ieee;
use ieee.std_logic_1164.all;

entity debounce is
  generic (FILTER : boolean := true);
  port (
    clk    : in  std_ulogic;
    button : in  std_ulogic;
    press  : out std_ulogic;
    raw    : out std_ulogic
  );
end entity debounce;

architecture rtl of debounce is
begin
  filt : if FILTER generate
    signal shift : std_ulogic_vector(3 downto 0) := (others => '0');
  begin
    sample : process (clk) is
    begin
      if rising_edge(clk) then
        shift <= shift(2 downto 0) & button;
      end if;
    end process sample;
    press <= '1' when shift = "1111" else '0';
  end generate filt;
  raw <= shift(0);
end architecture rtl;
