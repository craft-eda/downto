library ieee;
use ieee.std_logic_1164.all;

entity status_reg is
  port (
    clk    : in  std_ulogic;
    flags  : in  std_ulogic_vector(7 downto 0);
    status : out bit_vector(7 downto 0)
  );
end entity status_reg;

architecture rtl of status_reg is
  signal held : std_ulogic_vector(7 downto 0) := (others => '0');
  alias held_bits : bit_vector(7 downto 0) is held;
begin
  capture : process (clk) is
  begin
    if rising_edge(clk) then
      held <= held or flags;
    end if;
  end process capture;
  status <= to_bitvector(held_bits);
end architecture rtl;
