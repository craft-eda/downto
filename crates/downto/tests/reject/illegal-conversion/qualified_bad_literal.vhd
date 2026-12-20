library ieee;
use ieee.std_logic_1164.all;

entity tri_buffer is
  generic (WIDTH : positive := 8);
  port (
    oe   : in    std_ulogic;
    dout : in    std_ulogic_vector(WIDTH - 1 downto 0);
    pad  : inout std_logic_vector(WIDTH - 1 downto 0);
    din  : out   std_ulogic_vector(WIDTH - 1 downto 0)
  );
end entity tri_buffer;

architecture rtl of tri_buffer is
  constant RELEASED : std_ulogic := std_ulogic'('2');
begin
  pads : for i in 0 to WIDTH - 1 generate
    pad(i) <= dout(i) when oe = '1' else RELEASED;
  end generate pads;
  din <= std_ulogic_vector(pad);
end architecture rtl;

-- Released pads float; the board provides weak pull-ups so the input
-- path reads '1' when nothing drives the line.
