library ieee;
context ieee.std_logic_1164;
use ieee.std_logic_1164.all;

entity parity_gen is
  generic (WIDTH : positive := 9);
  port (
    clk    : in  std_ulogic;
    data   : in  std_ulogic_vector(WIDTH - 2 downto 0);
    odd    : in  std_ulogic;
    framed : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity parity_gen;

architecture rtl of parity_gen is
begin
  process (clk) is
    variable p : std_ulogic;
  begin
    if rising_edge(clk) then
      p := xor data;
      if odd = '1' then
        p := not p;
      end if;
      framed <= p & data;
    end if;
  end process;
end architecture rtl;
