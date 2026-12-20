library ieee;
use ieee.std_logic_1164.all;

entity sync_word is
  port (
    clk   : in  std_ulogic;
    load  : in  std_ulogic;
    word  : out std_ulogic_vector(7 downto 0)
  );
end entity sync_word;

architecture rtl of sync_word is
  constant PREAMBLE : std_ulogic_vector(7 downto 0) := ('1', '0', '1', 3 => '0', others => '1');
  signal shreg      : std_ulogic_vector(7 downto 0) := (others => '0');
begin
  shift : process (clk) is
  begin
    if rising_edge(clk) then
      if load = '1' then
        shreg <= PREAMBLE;
      else
        shreg <= shreg(6 downto 0) & shreg(7);
      end if;
    end if;
  end process shift;
  word <= shreg;
end architecture rtl;
