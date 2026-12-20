library ieee;
use ieee.std_logic_1164.all;

entity bit_reverse is
  generic (WIDTH : positive := 8);
  port (
    clk : in  std_ulogic;
    d   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    q   : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity bit_reverse;

architecture rtl of bit_reverse is
begin
  lanes : for i in 0 to WIDTH - 1 generate
  begin
    flop : process (clk) is
      variable src : natural range 0 to WIDTH - 1;
    begin
      if rising_edge(clk) then
        src := WIDTH - 1;
        i := src - i;
        q(i) <= d(src);
      end if;
    end process flop;
  end generate lanes;
end architecture rtl;
