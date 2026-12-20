library ieee;
use ieee.std_logic_1164.all;

entity adc_front is
  port (
    clk    : in      std_ulogic;
    enable : in      std_ulogic;
    vref   : linkage std_ulogic;
    sample : out     std_ulogic_vector(11 downto 0)
  );
end entity adc_front;

architecture rtl of adc_front is
  signal ref_ok : std_ulogic;
  signal code   : std_ulogic_vector(11 downto 0) := (others => '0');
begin
  ref_ok <= vref;

  convert : process (clk) is
  begin
    if rising_edge(clk) then
      if enable = '1' and ref_ok = '1' then
        code <= code(10 downto 0) & not code(11);
      end if;
    end if;
  end process convert;
  sample <= code;
end architecture rtl;
