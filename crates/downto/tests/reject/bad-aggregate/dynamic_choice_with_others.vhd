library ieee;
use ieee.std_logic_1164.all;

entity one_hot_decoder is
  generic (OUTPUTS : positive := 8);
  port (
    clk    : in  std_ulogic;
    sel    : in  natural range 0 to OUTPUTS - 1;
    enable : out std_ulogic_vector(OUTPUTS - 1 downto 0)
  );
end entity one_hot_decoder;

architecture rtl of one_hot_decoder is
begin
  decode : process (clk) is
    variable onehot : std_ulogic_vector(OUTPUTS - 1 downto 0);
  begin
    if rising_edge(clk) then
      onehot := (sel => '1', others => '0');
      enable <= onehot;
    end if;
  end process decode;
end architecture rtl;

-- One output is raised per cycle; the selector comes from a registered
-- address decoder upstream so no glitch filtering is needed here.
