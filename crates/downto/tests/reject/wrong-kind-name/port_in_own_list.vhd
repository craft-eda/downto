library ieee;
use ieee.std_logic_1164.all;

entity byte_swap is
  port (
    clk     : in  std_ulogic;
    enable  : in  std_ulogic;
    operand : in std_ulogic_vector(15 downto 0);
    result : out std_ulogic_vector(operand'range)
  );
end entity byte_swap;

architecture rtl of byte_swap is
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if enable = '1' then
        result <= operand(7 downto 0) & operand(15 downto 8);
      end if;
    end if;
  end process;
end architecture rtl;
