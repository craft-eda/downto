library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std_signed.all;

entity offset_sub is
  generic (WIDTH : positive := 16);
  port (
    clk    : in  std_ulogic;
    sample : in  std_ulogic_vector(WIDTH - 1 downto 0);
    offset : in  std_ulogic_vector(WIDTH - 1 downto 0);
    result : out std_ulogic_vector(WIDTH - 1 downto 0);
    neg    : out std_ulogic
  );
end entity offset_sub;

architecture rtl of offset_sub is
begin
  process (clk) is
    variable diff : std_ulogic_vector(WIDTH - 1 downto 0);
  begin
    if rising_edge(clk) then
      diff   := sample - offset;
      result <= diff;
      neg    <= diff(WIDTH - 1);
    end if;
  end process;
end architecture rtl;
