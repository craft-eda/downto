library ieee;
use ieee.std_logic_1164.all;

entity dual_sync is
  generic (BITS : positive := 4);
  port (
    clk   : in  std_ulogic;
    a_in  : in  std_ulogic_vector(BITS - 1 downto 0);
    b_in  : in  std_ulogic_vector(BITS - 1 downto 0);
    a_out : out std_ulogic_vector(BITS - 1 downto 0);
    b_out : out std_ulogic_vector(BITS - 1 downto 0)
  );
end entity dual_sync;

architecture rtl of dual_sync is
begin
  lanes : for n in 0 to BITS - 1 generate
    flop : process (clk) is
    begin
      if rising_edge(clk) then
        a_out(n) <= a_in(n);
      end if;
    end process flop;
  end generate lanes;

  lanes : for n in 0 to BITS - 1 generate
    flop : process (clk) is
    begin
      if rising_edge(clk) then
        b_out(n) <= b_in(n);
      end if;
    end process flop;
  end generate;
end architecture rtl;
