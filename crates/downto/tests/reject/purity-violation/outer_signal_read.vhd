library ieee;
use ieee.std_logic_1164.all;

entity gated_and is
  generic (WIDTH : positive := 8);
  port (
    enable : in  std_ulogic;
    a, b   : in  std_ulogic_vector(WIDTH - 1 downto 0);
    y      : out std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity gated_and;

architecture rtl of gated_and is
  signal gate : std_ulogic_vector(WIDTH - 1 downto 0);

  function masked(a, b : std_ulogic_vector) return std_ulogic_vector is
  begin
    return a and b and gate;
  end function;
begin
  gate <= (others => enable);
  y    <= masked(a, b) and gate;
end architecture rtl;
