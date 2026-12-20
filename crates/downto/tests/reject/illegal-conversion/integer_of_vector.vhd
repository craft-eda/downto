library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity gpio_dir is
  port (
    clk  : in  std_ulogic;
    code : in  std_ulogic_vector(3 downto 0);
    pin  : out natural range 0 to 15
  );
end entity gpio_dir;

architecture rtl of gpio_dir is
begin
  latch : process (clk) is
  begin
    if rising_edge(clk) then
      pin <= integer(code);
    end if;
  end process latch;
end architecture rtl;

-- The code selects one of sixteen pads; pad numbering follows the
-- package pinout, so the code is passed on as a plain index.
